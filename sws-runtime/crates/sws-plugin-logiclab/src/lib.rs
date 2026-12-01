//! Source `logiclab`: the variables of a LogicLab PLC on the same device, read
//! from the memory of LLExec through the plugin `LLXPlugin_SwsBridge`
//! (plan docs/plans/2026-11-23-logiclab-memoria-diretta.md, phase 1, read only).
//!
//! Quality: Good while the PLC runs; Uncertain while it is stopped (the values
//! stay readable but do not move); Bad without the channel. A hot download
//! restarts LLExec without a notice (measured on 30-11-2026): the channel
//! closes, the tags go Bad, and the source connects again every 500 ms.

pub mod sym;
pub mod transport;

use std::{collections::HashMap, sync::Arc, time::Duration};

use sws_core::{LogicLabConfig, TagDb, TagQuality, TagValue};
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

use sym::{IecType, SymTable};
use transport::{Conn, PlcState, Status, MAX_RANGES, MAX_READ};

/// The value of a scalar in the bytes of the PLC (little endian).
pub fn decode(ty: IecType, b: &[u8]) -> Option<TagValue> {
    let arr = |n: usize| -> Option<[u8; 8]> {
        let mut a = [0u8; 8];
        a[..n].copy_from_slice(b.get(..n)?);
        Some(a)
    };
    Some(match ty {
        IecType::Bool => TagValue::Bool(*b.first()? != 0),
        IecType::Sint => TagValue::Int(*b.first()? as i8 as i64),
        IecType::Usint | IecType::Byte => TagValue::Int(*b.first()? as i64),
        IecType::Int => TagValue::Int(i16::from_le_bytes([b[0], *b.get(1)?]) as i64),
        IecType::Uint | IecType::Word => {
            TagValue::Int(u16::from_le_bytes([b[0], *b.get(1)?]) as i64)
        }
        IecType::Dint => TagValue::Int(i32::from_le_bytes(arr(4)?[..4].try_into().ok()?) as i64),
        IecType::Udint | IecType::Dword | IecType::Time => {
            TagValue::Int(u32::from_le_bytes(arr(4)?[..4].try_into().ok()?) as i64)
        }
        IecType::Lint | IecType::Ulint | IecType::Lword => {
            TagValue::Int(i64::from_le_bytes(arr(8)?))
        }
        IecType::Real => TagValue::Float(f32::from_le_bytes(arr(4)?[..4].try_into().ok()?) as f64),
        IecType::Lreal => TagValue::Float(f64::from_le_bytes(arr(8)?)),
        IecType::Str(_) => {
            let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
            TagValue::Str(String::from_utf8_lossy(&b[..end]).into_owned())
        }
    })
}

/// A point of the project, resolved against the symbol table.
#[derive(Debug, Clone)]
struct Resolved {
    tag: String,
    addr: u64,
    ty: IecType,
}

/// The READ requests for the points: at most `MAX_RANGES` ranges and
/// `MAX_READ` bytes each.
fn batches(points: &[Resolved]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = vec![];
    let (mut cur, mut bytes) = (vec![], 0usize);
    for (i, p) in points.iter().enumerate() {
        let n = p.ty.size() as usize;
        if !cur.is_empty() && (cur.len() == MAX_RANGES || bytes + n > MAX_READ) {
            out.push(std::mem::take(&mut cur));
            bytes = 0;
        }
        cur.push(i);
        bytes += n;
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn quality(plc: PlcState) -> TagQuality {
    if plc == PlcState::Running {
        TagQuality::Good
    } else {
        TagQuality::Uncertain
    }
}

/// The source loop. The channel is blocking, so the loop runs on a blocking
/// thread and hands the values to the tag database through the runtime.
pub async fn run(cfg: LogicLabConfig, db: Arc<TagDb>, cancel: CancellationToken) {
    let handle = tokio::runtime::Handle::current();
    let task = tokio::task::spawn_blocking(move || blocking_loop(cfg, db, cancel, handle));
    if let Err(e) = task.await {
        warn!("logiclab: the source loop stopped: {e}");
    }
}

fn blocking_loop(
    cfg: LogicLabConfig,
    db: Arc<TagDb>,
    cancel: CancellationToken,
    rt: tokio::runtime::Handle,
) {
    let poll = Duration::from_millis(cfg.poll_interval_ms.max(20));
    let all_tags: Vec<String> = cfg.points.iter().map(|p| p.tag.clone()).collect();
    let mark_all = |q: TagQuality, why: &str| {
        for t in &all_tags {
            rt.block_on(db.marca_qualita(t, q.clone()));
        }
        if matches!(q, TagQuality::Bad) {
            info!(source = %cfg.id, "logiclab: tags Bad ({why})");
        }
    };
    let mut announced_down = false;
    while !cancel.is_cancelled() {
        let mut conn = match Conn::connect(&cfg.socket, Duration::from_secs(1)) {
            Ok(c) => c,
            Err(e) => {
                if !announced_down {
                    warn!(source = %cfg.id, "logiclab: no plugin on @{}: {e} — trying again every 500 ms", cfg.socket);
                    mark_all(TagQuality::Bad, "no channel");
                    announced_down = true;
                }
                std::thread::sleep(Duration::from_millis(500));
                continue;
            }
        };
        announced_down = false;
        if let Err(e) = session(&cfg, &db, &cancel, &rt, &mut conn, poll) {
            warn!(source = %cfg.id, "logiclab: channel lost: {e}");
        }
        mark_all(TagQuality::Bad, "channel lost");
        if !cancel.is_cancelled() {
            std::thread::sleep(Duration::from_millis(500));
        }
    }
}

fn session(
    cfg: &LogicLabConfig,
    db: &Arc<TagDb>,
    cancel: &CancellationToken,
    rt: &tokio::runtime::Handle,
    conn: &mut Conn,
    poll: Duration,
) -> std::io::Result<()> {
    let mut ev = |_s: Status, _e: u32| {};
    let (proto, s) = conn.hello(&mut ev)?;
    let mut status_now = s;
    info!(source = %cfg.id, protocol = proto, generation = s.generation, "logiclab: connected to the plugin");
    let mut last: HashMap<String, (TagValue, TagQuality)> = HashMap::new();
    'symbols: loop {
        let xml = conn.symbols(&mut ev)?;
        let table = match SymTable::parse(&xml) {
            Ok(t) => t,
            Err(e) => return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, e)),
        };
        let sym_generation = status_now.generation;
        let mut points = vec![];
        for p in &cfg.points {
            match table.resolve(&p.symbol) {
                Some((addr, ty)) => points.push(Resolved {
                    tag: p.tag.clone(),
                    addr,
                    ty,
                }),
                None if table.moving.contains(&p.symbol.trim().to_ascii_uppercase()) => {
                    warn!(source = %cfg.id, symbol = %p.symbol, "logiclab: the symbol is on a data block that moves at each start of LLExec: not read");
                    rt.block_on(db.marca_qualita(&p.tag, TagQuality::Bad));
                }
                None => {
                    warn!(source = %cfg.id, symbol = %p.symbol, "logiclab: the symbol is not in PLC.sym.xml, or its type is not readable");
                    rt.block_on(db.marca_qualita(&p.tag, TagQuality::Bad));
                }
            }
        }
        info!(source = %cfg.id, code_id = %table.code_id, points = points.len(), "logiclab: symbols resolved");
        let mut groups = batches(&points);
        loop {
            if cancel.is_cancelled() {
                return Ok(());
            }
            let mut latest = status_now;
            let mut unreadable: Option<usize> = None;
            for g in &groups {
                let ranges: Vec<(u64, u32)> = g
                    .iter()
                    .map(|&i| (points[i].addr, points[i].ty.size()))
                    .collect();
                let data = conn.read(&ranges, &mut |s, _| latest = s)?;
                latest = data.status;
                if data.error != 0 {
                    // One bad address must not stop the other points of the
                    // request: the point goes Bad and leaves the read list
                    // until the symbols are read again.
                    let i = g[data.bad_index as usize % g.len()];
                    let bad = &points[i];
                    warn!(source = %cfg.id, tag = %bad.tag, symbol_addr = format!("{:#x}", bad.addr), errno = data.error, "logiclab: the address cannot be read; the point is Bad until the next download");
                    rt.block_on(db.marca_qualita(&bad.tag, TagQuality::Bad));
                    unreadable = Some(i);
                    break;
                }
                let q = quality(data.status.plc);
                let mut off = 0usize;
                for &i in g {
                    let p = &points[i];
                    let n = p.ty.size() as usize;
                    let v = decode(p.ty, &data.bytes[off..off + n]);
                    off += n;
                    let Some(v) = v else { continue };
                    if last.get(&p.tag) != Some(&(v.clone(), q.clone())) {
                        rt.block_on(db.ingest(p.tag.clone(), v.clone(), q.clone()));
                        last.insert(p.tag.clone(), (v, q.clone()));
                    }
                }
            }
            if let Some(i) = unreadable {
                let tag = points.remove(i).tag;
                last.remove(&tag);
                groups = batches(&points);
                continue;
            }
            conn.drain_events(&mut |s, _| latest = s)?;
            status_now = latest;
            if status_now.generation != sym_generation {
                info!(source = %cfg.id, generation = status_now.generation, "logiclab: new PLC code, reading the symbols again");
                last.clear();
                continue 'symbols;
            }
            std::thread::sleep(poll);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_measured_layouts() {
        assert_eq!(
            decode(IecType::Int, &(-18012i16).to_le_bytes()),
            Some(TagValue::Int(-18012))
        );
        assert_eq!(decode(IecType::Bool, &[1]), Some(TagValue::Bool(true)));
        assert_eq!(
            decode(IecType::Real, &301.5f32.to_le_bytes()),
            Some(TagValue::Float(301.5))
        );
        assert_eq!(
            decode(IecType::Time, &3015u32.to_le_bytes()),
            Some(TagValue::Int(3015))
        );
        assert_eq!(
            decode(IecType::Dword, &0x25b0u32.to_le_bytes()),
            Some(TagValue::Int(0x25b0))
        );
        assert_eq!(
            decode(IecType::Lreal, &0.603f64.to_le_bytes()),
            Some(TagValue::Float(0.603))
        );
        let mut s = b"SWS".to_vec();
        s.resize(21, 0);
        assert_eq!(
            decode(IecType::Str(20), &s),
            Some(TagValue::Str("SWS".into()))
        );
        assert_eq!(decode(IecType::Int, &[1]), None, "too few bytes");
    }

    #[test]
    fn splits_large_reads() {
        let p = |n: u32| Resolved {
            tag: String::new(),
            addr: 0,
            ty: IecType::Str(n),
        };
        let points = vec![p(40000), p(40000), p(10)];
        assert_eq!(batches(&points), vec![vec![0], vec![1, 2]]);
        let many: Vec<Resolved> = (0..MAX_RANGES + 1)
            .map(|_| Resolved {
                tag: String::new(),
                addr: 0,
                ty: IecType::Bool,
            })
            .collect();
        assert_eq!(batches(&many).len(), 2);
    }
}
