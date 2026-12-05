//! The routes of the energy (05-12-2026): what the object «Energy» of a page and
//! the configuration of the IDE read. Read-only; they answer 409 where no
//! engine runs (an IDE instance: the IDE in the cloud asks the linked panel,
//! through `/api/remote/energy/...`).
//!
//! - `GET /api/energy/series?node&from&to&grain&children`: the energy of a node
//!   per bucket (minute, hour, day, month, year in the local time); with
//!   `children=true` also each child, and the part not attributed;
//! - `GET /api/energy/breakdown?node&from&to`: the node, its children, and the
//!   part not attributed;
//! - `GET /api/energy/status`: the elements, how each is measured, and the
//!   coverage of the last 7 days.

use axum::{
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use rusqlite::{Connection, OpenFlags};
use serde::Deserialize;
use serde_json::{json, Value};

use super::calendar::{self, Grain};
use super::store::{self, Row};
use super::{current, node_children, node_elements, Current, HOUSE};

/// The most buckets in one answer.
const MAX_BUCKETS: usize = 2000;

fn read_only(cur: &Current) -> Result<Connection, String> {
    Connection::open_with_flags(cur.dir.join(store::FILE), OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("energy database: {e}"))
}

fn no_energy() -> Response {
    (
        StatusCode::CONFLICT,
        "no energy here: the project has no energy section, or this is an IDE instance",
    )
        .into_response()
}

fn ids_of(cur: &Current, node: &str) -> Vec<String> {
    node_elements(&cur.cfg, &cur.measured, node)
}

fn sum_ids(c: &Connection, ids: &[String], from: i64, to: i64) -> Row {
    let mut r = Row::default();
    for id in ids {
        r.add(store::sum(c, id, from, to));
    }
    r
}

fn bucket_json(start: i64, r: Row) -> Value {
    json!({ "start_ms": start, "kwh_in": r.kwh_in, "kwh_out": r.kwh_out, "covered_s": r.covered_s })
}

/// The buckets of a set of elements.
fn series_of(c: &Connection, ids: &[String], grain: Grain, from: i64, to: i64) -> Vec<(i64, Row)> {
    if grain == Grain::Minute {
        let mut by: std::collections::BTreeMap<i64, Row> = Default::default();
        for id in ids {
            for (t, r) in store::minutes(c, id, from, to) {
                by.entry(t).or_default().add(r);
            }
        }
        return by.into_iter().collect();
    }
    calendar::buckets(grain, from, to)
        .into_iter()
        .map(|(s, e)| (s, sum_ids(c, ids, s.max(from), e.min(to))))
        .collect()
}

#[derive(Deserialize)]
pub struct SeriesQuery {
    pub node: String,
    pub from: i64,
    pub to: i64,
    pub grain: String,
    #[serde(default)]
    pub children: bool,
}

pub async fn series(Query(q): Query<SeriesQuery>) -> Response {
    let Some(cur) = current() else {
        return no_energy();
    };
    let Some(grain) = Grain::parse(&q.grain) else {
        return (
            StatusCode::BAD_REQUEST,
            "grain: minute, hour, day, month or year",
        )
            .into_response();
    };
    if q.to <= q.from {
        return (StatusCode::BAD_REQUEST, "to must be after from").into_response();
    }
    let span_minutes = ((q.to - q.from) / 60_000) as usize;
    if grain == Grain::Minute && span_minutes > MAX_BUCKETS
        || calendar::buckets(grain, q.from, q.to).len() > MAX_BUCKETS
    {
        return (
            StatusCode::BAD_REQUEST,
            format!("too many buckets: at most {MAX_BUCKETS}"),
        )
            .into_response();
    }
    let out = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        let c = read_only(&cur)?;
        let ids = ids_of(&cur, &q.node);
        let own = series_of(&c, &ids, grain, q.from, q.to);
        let mut body = json!({
            "node": q.node, "grain": q.grain,
            "buckets": own.iter().map(|(s, r)| bucket_json(*s, *r)).collect::<Vec<_>>(),
        });
        if q.children {
            let mut kids = Vec::new();
            let mut sum_children: std::collections::BTreeMap<i64, f64> = Default::default();
            for (id, name) in node_children(&cur.cfg, &q.node) {
                let s = series_of(&c, &ids_of(&cur, &id), grain, q.from, q.to);
                for (t, r) in &s {
                    *sum_children.entry(*t).or_default() += r.kwh_in;
                }
                kids.push(json!({ "id": id, "name": name,
                    "buckets": s.iter().map(|(t, r)| bucket_json(*t, *r)).collect::<Vec<_>>() }));
            }
            body["children"] = Value::Array(kids);
            // Not attributed: what the node measures and no child explains.
            if cur.measured.iter().any(|m| m == &q.node) || q.node == HOUSE {
                body["unattributed"] = own
                    .iter()
                    .map(|(t, r)| json!({ "start_ms": t,
                        "kwh_in": (r.kwh_in - sum_children.get(t).copied().unwrap_or(0.0)).max(0.0) }))
                    .collect();
            }
        }
        Ok(body)
    })
    .await;
    match out {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err(e)) => (StatusCode::SERVICE_UNAVAILABLE, e).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[derive(Deserialize)]
pub struct BreakdownQuery {
    pub node: String,
    pub from: i64,
    pub to: i64,
}

pub async fn breakdown(Query(q): Query<BreakdownQuery>) -> Response {
    let Some(cur) = current() else {
        return no_energy();
    };
    let out = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        let c = read_only(&cur)?;
        let total = sum_ids(&c, &ids_of(&cur, &q.node), q.from, q.to);
        let mut kids = Vec::new();
        let mut sum = 0.0;
        for (id, name) in node_children(&cur.cfg, &q.node) {
            let r = sum_ids(&c, &ids_of(&cur, &id), q.from, q.to);
            sum += r.kwh_in;
            kids.push(json!({ "id": id, "name": name, "kwh": r.kwh_in }));
        }
        let unattributed = (cur.measured.iter().any(|m| m == &q.node) || q.node == HOUSE)
            .then(|| (total.kwh_in - sum).max(0.0));
        Ok(
            json!({ "node": q.node, "kwh_in": total.kwh_in, "kwh_out": total.kwh_out,
            "covered_s": total.covered_s, "children": kids, "unattributed": unattributed }),
        )
    })
    .await;
    match out {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err(e)) => (StatusCode::SERVICE_UNAVAILABLE, e).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

pub async fn status() -> Response {
    let Some(cur) = current() else {
        return no_energy();
    };
    let out = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        let c = read_only(&cur)?;
        let now = chrono::Utc::now().timestamp_millis();
        let week = 7.0 * 86_400.0;
        let elements: Vec<Value> = cur
            .measured
            .iter()
            .map(|id| {
                let r = store::sum(&c, id, now - 7 * 86_400_000, now);
                json!({ "id": id, "coverage_7d_pct": (r.covered_s / week * 100.0).min(100.0) })
            })
            .collect();
        Ok(json!({ "elements": elements, "minute_days": cur.cfg.minute_days() }))
    })
    .await;
    match out {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err(e)) => (StatusCode::SERVICE_UNAVAILABLE, e).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}
