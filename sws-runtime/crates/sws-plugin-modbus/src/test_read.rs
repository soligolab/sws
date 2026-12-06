//! The test read of a Modbus device (05-12-2026, plan
//! `docs/plans/2026-12-05-valori-live-dei-dispositivi.md`, phase 1).
//!
//! The IDE shows the value of each mapping row of a device **before** its tags
//! exist: the maintainer wants to see which register is which, and keep only
//! the right ones. The runtime reads the rows once and gives the values back;
//! no tag is written.
//!
//! Two ways to the device:
//! - **the bus is running** (the same serial port, or the same host and port):
//!   the request goes into its session ([`sessione`](crate::sessione)), between
//!   two rounds. A serial port, and a Solarman stick that takes one client
//!   only, are never opened twice;
//! - **the bus is not running** (a new bus, not yet sent to the panel): a
//!   temporary connection with the configuration the IDE sends, closed after
//!   the read.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex as StdMutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sws_core::{
    AreaModbus, ModbusRtuConfig, ModbusTcpConfig, OrdineModbus, TagValue, TestiRegistro,
    TipoScalare,
};
use tokio::sync::{mpsc, oneshot, Mutex};
use tokio_modbus::prelude::*;
use tokio_serial::SerialPortBuilderExt;

use crate::codec::Slot;
use crate::{decode_slot, e_trasporto, testo_di, trasporti, Dispositivo, Letti};

/// The most rows in one request: a device of the catalogue has about 150.
pub const MAX_ROWS: usize = 500;
/// The longest read of a block, in registers (the protocol allows 125).
const MAX_BLOCK_REGISTERS: u16 = 120;
/// The longest read of a block, in bits (the protocol allows 2000).
const MAX_BLOCK_BITS: u16 = 1000;
/// Two rows farther apart than this are two reads.
const MAX_GAP: u16 = 8;

/// One row to read: the fields of a mapping row that say where and how. The
/// IDE sends the wire format already resolved, also for a row «from type».
#[derive(Debug, Clone, Deserialize)]
pub struct TestRow {
    #[serde(default)]
    pub area: AreaModbus,
    pub address: u16,
    /// The type on the wire (`u16`, `f32`…). Absent = one register, u16.
    #[serde(default)]
    pub formato: Option<String>,
    #[serde(default)]
    pub bit: Option<u8>,
    #[serde(default = "one")]
    pub scale: f64,
    #[serde(default)]
    pub testi: Option<TestiRegistro>,
}

fn one() -> f64 {
    1.0
}

fn timeout_default() -> u64 {
    1000
}

/// The test read of one device of a bus.
#[derive(Debug, Clone, Deserialize)]
pub struct TestRead {
    pub unit_id: u8,
    #[serde(default)]
    pub ordine: OrdineModbus,
    #[serde(default = "timeout_default")]
    pub timeout_ms: u64,
    pub rows: Vec<TestRow>,
}

/// The result of one row: a value, or the reason there is none.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct RowResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<TagValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl RowResult {
    fn ok(v: TagValue) -> Self {
        Self {
            value: Some(v),
            error: None,
        }
    }
    fn err(e: impl Into<String>) -> Self {
        Self {
            value: None,
            error: Some(e.into()),
        }
    }
}

/// How one row sits on the wire: the slot to decode and the wire format.
fn row_slot(r: &TestRow) -> (Slot, Option<TipoScalare>) {
    if r.area.a_bit() {
        return (
            Slot {
                percorso: String::new(),
                tipo: Some(TipoScalare::Bool),
                offset: 0,
                n: 1,
            },
            None,
        );
    }
    let formato = if r.bit.is_some() {
        None
    } else {
        r.formato.as_deref().and_then(TipoScalare::parse)
    };
    let n = formato.as_ref().map(|f| f.registri()).unwrap_or(1);
    (
        Slot {
            percorso: String::new(),
            tipo: Some(TipoScalare::U16),
            offset: 0,
            n,
        },
        formato,
    )
}

/// The value of a row from what the device answered for it.
fn decode_row(r: &TestRow, letti: &Letti, ordine: OrdineModbus) -> RowResult {
    let (slot, formato) = row_slot(r);
    match decode_slot(letti, &slot, r.bit, formato.as_ref(), ordine, r.scale) {
        Ok(v) => RowResult::ok(match &r.testi {
            Some(t) => testo_di(t, &v),
            None => v,
        }),
        Err(e) => RowResult::err(e),
    }
}

/// A read that serves several rows: the area, the first address, the count,
/// and the indexes of the rows.
#[derive(Debug, PartialEq)]
struct Block {
    area: AreaModbus,
    from: u16,
    n: u16,
    rows: Vec<usize>,
}

/// The rows in reads: the rows of an area, by address, close together and
/// within the protocol limits, become one read.
fn blocks(rows: &[TestRow]) -> Vec<Block> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by_key(|&i| (rows[i].area as u8, rows[i].address));
    let mut out: Vec<Block> = Vec::new();
    for i in order {
        let r = &rows[i];
        let n = row_slot(r).0.n;
        let end = r.address as u32 + n as u32; // one past the last
        let max = if r.area.a_bit() {
            MAX_BLOCK_BITS
        } else {
            MAX_BLOCK_REGISTERS
        } as u32;
        if let Some(b) = out.last_mut() {
            let b_end = b.from as u32 + b.n as u32;
            if b.area == r.area
                && (r.address as u32) <= b_end + MAX_GAP as u32
                && end.max(b_end) - b.from as u32 <= max
            {
                b.n = (end.max(b_end) - b.from as u32) as u16;
                b.rows.push(i);
                continue;
            }
        }
        out.push(Block {
            area: r.area,
            from: r.address,
            n: n.max(1),
            rows: vec![i],
        });
    }
    out
}

/// Reads the rows of `req` on `dev`. `Err` only for a transport fault: the
/// connection is gone, and a running session must reconnect.
pub async fn read_rows<D: Dispositivo>(
    dev: &mut D,
    req: &TestRead,
) -> anyhow::Result<Vec<RowResult>> {
    let timeout = Duration::from_millis(req.timeout_ms.max(50));
    let mut out = vec![RowResult::err("non letta"); req.rows.len()];
    dev.imposta_unita(req.unit_id);
    for b in blocks(&req.rows) {
        match tokio::time::timeout(timeout, dev.leggi(b.area, b.from, b.n)).await {
            Ok(Ok(letti)) => {
                for &i in &b.rows {
                    let r = &req.rows[i];
                    let n = row_slot(r).0.n;
                    out[i] = match crate::ritaglia(&letti, b.from, r.address, n) {
                        Some(l) => decode_row(r, &l, req.ordine),
                        None => RowResult::err("risposta più corta del blocco"),
                    };
                }
            }
            Ok(Err(e)) if e_trasporto(&e) => {
                return Err(anyhow::anyhow!("lettura @{}: {e}", b.from))
            }
            // An exception for the block: one address inside may not exist.
            // Each row on its own says which.
            Ok(Err(_)) if b.rows.len() > 1 => {
                for &i in &b.rows {
                    let r = &req.rows[i];
                    let n = row_slot(r).0.n;
                    out[i] = match tokio::time::timeout(timeout, dev.leggi(r.area, r.address, n))
                        .await
                    {
                        Ok(Ok(l)) => decode_row(r, &l, req.ordine),
                        Ok(Err(e)) if e_trasporto(&e) => {
                            return Err(anyhow::anyhow!("lettura @{}: {e}", r.address))
                        }
                        Ok(Err(e)) => RowResult::err(e.to_string()),
                        Err(_) => RowResult::err(format!(
                            "nessuna risposta in {} ms",
                            timeout.as_millis()
                        )),
                    };
                }
            }
            Ok(Err(e)) => {
                for &i in &b.rows {
                    out[i] = RowResult::err(e.to_string());
                }
            }
            Err(_) => {
                for &i in &b.rows {
                    out[i] =
                        RowResult::err(format!("nessuna risposta in {} ms", timeout.as_millis()));
                }
            }
        }
    }
    Ok(out)
}

// ── The running sessions ────────────────────────────────────────────────────

/// A test read for a running session, with the place for the answer.
pub type Job = (TestRead, oneshot::Sender<anyhow::Result<Vec<RowResult>>>);

struct Running {
    generation: u64,
    endpoint: String,
    tx: mpsc::Sender<Job>,
}

static RUNNING: LazyLock<StdMutex<HashMap<String, Running>>> = LazyLock::new(Default::default);
static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The key of the line a bus talks on: two sources on the same key are the
/// same wire.
pub fn endpoint_rtu(cfg: &ModbusRtuConfig) -> String {
    format!("rtu:{}", cfg.device)
}

pub fn endpoint_tcp(cfg: &ModbusTcpConfig) -> String {
    format!("tcp:{}:{}:{:?}", cfg.host, cfg.port, cfg.trasporto)
}

/// The test reads of a running bus: what `run` and `run_rtu` hold while the
/// bus runs. Dropped, the bus is no longer in the registry.
pub struct Registration {
    source: String,
    generation: u64,
    pub rx: Mutex<mpsc::Receiver<Job>>,
}

impl Drop for Registration {
    fn drop(&mut self) {
        if let Ok(mut m) = RUNNING.lock() {
            // A restarted bus may have registered again meanwhile: only ours goes.
            if m.get(&self.source)
                .is_some_and(|r| r.generation == self.generation)
            {
                m.remove(&self.source);
            }
        }
    }
}

/// Registers a running bus.
pub fn register(source: &str, endpoint: String) -> Registration {
    let (tx, rx) = mpsc::channel::<Job>(4);
    let generation = GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if let Ok(mut m) = RUNNING.lock() {
        m.insert(
            source.to_string(),
            Running {
                generation,
                endpoint,
                tx,
            },
        );
    }
    Registration {
        source: source.to_string(),
        generation,
        rx: Mutex::new(rx),
    }
}

/// The sender of the running bus with id `source`, or of the one that talks on
/// `endpoint`.
fn running(source: &str, endpoint: &str) -> Option<mpsc::Sender<Job>> {
    let m = RUNNING.lock().ok()?;
    m.get(source)
        .filter(|r| r.endpoint == endpoint)
        .or_else(|| m.values().find(|r| r.endpoint == endpoint))
        .map(|r| r.tx.clone())
}

/// The test read through a running bus on the same line. `None` = no bus runs
/// there. The wait includes the round in progress.
async fn through_running(
    tx: mpsc::Sender<Job>,
    req: TestRead,
    wait: Duration,
) -> anyhow::Result<Vec<RowResult>> {
    let (reply, answer) = oneshot::channel();
    tx.send((req, reply))
        .await
        .map_err(|_| anyhow::anyhow!("il bus si è appena fermato"))?;
    match tokio::time::timeout(wait, answer).await {
        Ok(Ok(r)) => r,
        Ok(Err(_)) => Err(anyhow::anyhow!("il bus si è fermato durante la lettura")),
        Err(_) => Err(anyhow::anyhow!(
            "il bus non ha risposto in {} s",
            wait.as_secs()
        )),
    }
}

/// How long a test read may take: the reads of the rows, plus a round of the
/// bus in progress.
fn wait_for(req: &TestRead) -> Duration {
    let reads = blocks(&req.rows).len().max(1) as u64;
    Duration::from_millis((req.timeout_ms.max(50) * (reads + 2)).clamp(3_000, 60_000))
}

// ── The two kinds of bus ────────────────────────────────────────────────────

/// The test read of a device of a Modbus RTU bus.
pub async fn read_rtu(cfg: &ModbusRtuConfig, req: TestRead) -> anyhow::Result<Vec<RowResult>> {
    check(&req)?;
    let wait = wait_for(&req);
    if let Some(tx) = running(&cfg.id, &endpoint_rtu(cfg)) {
        return through_running(tx, req, wait).await;
    }
    let (parity, data_bits, stop_bits) = crate::serial_settings(cfg);
    let stream = tokio_serial::new(&cfg.device, cfg.baud_rate)
        .parity(parity)
        .data_bits(data_bits)
        .stop_bits(stop_bits)
        .open_native_async()
        .map_err(|e| anyhow::anyhow!("apertura di {}: {e}", cfg.device))?;
    let mut ctx = rtu::connect_slave(stream, Slave(req.unit_id))
        .await
        .map_err(|e| anyhow::anyhow!("connessione RTU {}: {e}", cfg.device))?;
    tokio::time::timeout(wait, read_rows(&mut ctx, &req))
        .await
        .map_err(|_| anyhow::anyhow!("lettura oltre {} s", wait.as_secs()))?
}

/// The test read of a device of a Modbus TCP bus (MBAP, RTU over TCP,
/// Solarman V5).
pub async fn read_tcp(cfg: &ModbusTcpConfig, req: TestRead) -> anyhow::Result<Vec<RowResult>> {
    check(&req)?;
    let wait = wait_for(&req);
    if let Some(tx) = running(&cfg.id, &endpoint_tcp(cfg)) {
        return through_running(tx, req, wait).await;
    }
    let indirizzo = format!("{}:{}", cfg.host, cfg.port);
    let addr = tokio::net::lookup_host(&indirizzo)
        .await
        .map_err(|e| anyhow::anyhow!("indirizzo «{indirizzo}»: {e}"))?
        .next()
        .ok_or_else(|| anyhow::anyhow!("indirizzo «{indirizzo}»: nessun risultato"))?;
    let connect = Duration::from_secs(5);
    let fut = async {
        match cfg.trasporto {
            sws_core::TrasportoTcp::Mbap => {
                let ctx =
                    tokio::time::timeout(connect, tcp::connect_slave(addr, Slave(req.unit_id)))
                        .await
                        .map_err(|_| anyhow::anyhow!("connessione a {addr}: nessuna risposta"))?
                        .map_err(|e| anyhow::anyhow!("connessione a {addr}: {e}"))?;
                read_rows(
                    &mut trasporti::Ritmato::nuovo(ctx, cfg.pausa_ms, cfg.tentativi),
                    &req,
                )
                .await
            }
            sws_core::TrasportoTcp::RtuSuTcp => {
                let s = tokio::time::timeout(connect, tokio::net::TcpStream::connect(addr))
                    .await
                    .map_err(|_| anyhow::anyhow!("connessione a {addr}: nessuna risposta"))?
                    .map_err(|e| anyhow::anyhow!("connessione a {addr}: {e}"))?;
                let ctx = rtu::connect_slave(s, Slave(req.unit_id))
                    .await
                    .map_err(|e| anyhow::anyhow!("RTU su TCP {addr}: {e}"))?;
                read_rows(
                    &mut trasporti::Ritmato::nuovo(ctx, cfg.pausa_ms, cfg.tentativi),
                    &req,
                )
                .await
            }
            sws_core::TrasportoTcp::SolarmanV5 => {
                let serial = cfg.seriale_logger.ok_or_else(|| {
                    anyhow::anyhow!("manca il numero di serie della chiavetta Solarman")
                })?;
                let s = tokio::time::timeout(connect, tokio::net::TcpStream::connect(addr))
                    .await
                    .map_err(|_| anyhow::anyhow!("connessione a {addr}: nessuna risposta"))?
                    .map_err(|e| anyhow::anyhow!("connessione a {addr}: {e}"))?;
                let client = trasporti::ClientSolarman::nuovo(s, serial, req.unit_id);
                read_rows(
                    &mut trasporti::Ritmato::nuovo(client, cfg.pausa_ms, cfg.tentativi),
                    &req,
                )
                .await
            }
        }
    };
    tokio::time::timeout(wait + connect, fut)
        .await
        .map_err(|_| anyhow::anyhow!("lettura oltre {} s", (wait + connect).as_secs()))?
}

fn check(req: &TestRead) -> anyhow::Result<()> {
    if req.rows.len() > MAX_ROWS {
        anyhow::bail!(
            "troppe righe in una lettura: {} (al più {MAX_ROWS})",
            req.rows.len()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(area: AreaModbus, address: u16, formato: Option<&str>, bit: Option<u8>) -> TestRow {
        TestRow {
            area,
            address,
            formato: formato.map(str::to_string),
            bit,
            scale: 1.0,
            testi: None,
        }
    }

    #[test]
    fn close_rows_of_an_area_are_one_read() {
        let rows = vec![
            row(AreaModbus::Holding, 6, None, Some(0)),
            row(AreaModbus::Holding, 0, Some("u16"), None),
            row(AreaModbus::Holding, 2, Some("f32"), None),
            row(AreaModbus::Holding, 6, None, Some(3)),
            row(AreaModbus::Input, 0, None, None),
            row(AreaModbus::Holding, 300, None, None),
        ];
        let b = blocks(&rows);
        assert_eq!(b.len(), 3);
        assert_eq!((b[0].area, b[0].from, b[0].n), (AreaModbus::Holding, 0, 7));
        assert_eq!(b[0].rows.len(), 4);
        assert_eq!((b[1].from, b[1].n), (300, 1));
        assert_eq!((b[2].area, b[2].from), (AreaModbus::Input, 0));
    }

    #[test]
    fn a_block_stays_within_the_protocol_limit() {
        let rows: Vec<TestRow> = (0..200)
            .map(|a| row(AreaModbus::Holding, a, None, None))
            .collect();
        let b = blocks(&rows);
        assert!(b.iter().all(|b| b.n <= MAX_BLOCK_REGISTERS));
        assert_eq!(b.iter().map(|b| b.rows.len()).sum::<usize>(), 200);
    }

    /// A Modbus TCP server that answers «read holding registers» with
    /// register n = 100 + n, and an exception from address 500.
    async fn fake_server() -> std::net::SocketAddr {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut c, _) = l.accept().await.unwrap();
            let mut h = [0u8; 12];
            while c.read_exact(&mut h).await.is_ok() {
                let (unit, fc) = (h[6], h[7]);
                let start = u16::from_be_bytes([h[8], h[9]]);
                let qty = u16::from_be_bytes([h[10], h[11]]);
                let mut out = vec![h[0], h[1], 0, 0];
                if start >= 500 {
                    out.extend_from_slice(&3u16.to_be_bytes());
                    out.extend_from_slice(&[unit, fc | 0x80, 2]);
                } else {
                    out.extend_from_slice(&(3 + 2 * qty).to_be_bytes());
                    out.extend_from_slice(&[unit, fc, (2 * qty) as u8]);
                    for n in start..start + qty {
                        out.extend_from_slice(&(100 + n).to_be_bytes());
                    }
                }
                c.write_all(&out).await.unwrap();
            }
        });
        addr
    }

    #[tokio::test]
    async fn a_bus_not_running_is_read_with_a_temporary_connection() {
        let addr = fake_server().await;
        let cfg: ModbusTcpConfig = serde_json::from_value(serde_json::json!({
            "id": "new_bus", "host": addr.ip().to_string(), "port": addr.port(),
        }))
        .unwrap();
        let req = TestRead {
            unit_id: 1,
            ordine: OrdineModbus::Abcd,
            timeout_ms: 500,
            rows: vec![
                row(AreaModbus::Holding, 2, Some("u16"), None),
                row(AreaModbus::Holding, 600, Some("u16"), None),
            ],
        };
        let out = read_tcp(&cfg, req).await.unwrap();
        assert_eq!(out[0].value, Some(TagValue::Int(102)));
        assert!(out[1].error.is_some(), "{:?}", out[1]);
    }

    #[test]
    fn a_row_decodes_as_in_the_round() {
        let l = Letti::Registri(vec![0b1000_0000_0000_1000, 2350]);
        assert_eq!(
            decode_row(
                &row(AreaModbus::Holding, 0, None, Some(3)),
                &l,
                OrdineModbus::Abcd
            )
            .value,
            Some(TagValue::Bool(true))
        );
        let mut scaled = row(AreaModbus::Holding, 0, Some("u16"), None);
        scaled.scale = 0.01;
        let l = Letti::Registri(vec![2350]);
        assert_eq!(
            decode_row(&scaled, &l, OrdineModbus::Abcd).value,
            Some(TagValue::Float(23.5))
        );
    }
}
