//! `POST /api/sources/modbus/read`: the test read of a Modbus device (05-12-2026,
//! plan `docs/plans/2026-12-05-valori-live-dei-dispositivi.md`, phase 1).
//!
//! The IDE sends the bus as it is in the draft (a `SourceDef`, saved or not),
//! the device (unit, order, timeout) and its mapping rows; the runtime reads
//! them once and answers with a value or an error per row. No tag is written.
//! The work is in `sws_plugin_modbus::test_read`: through the running bus on
//! the same line, or a temporary connection.
//!
//! In the cloud the gateway does not see the field: the IDE calls
//! `/api/remote/sources/modbus/read`, and the panel does the read.

use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::json;
use sws_core::SourceDef;
use sws_plugin_modbus::test_read::{self, TestRead};

use crate::router::AppState;

#[derive(Deserialize)]
pub struct TestReadBody {
    /// The bus, as in the draft of the IDE.
    pub source: serde_json::Value,
    #[serde(flatten)]
    pub read: TestRead,
}

/// `{ rows: [{value?, error?}] }`, or `{ error }` when the bus cannot be read
/// at all (port, connection). Both with 200: the IDE shows the reason.
pub async fn handler(State(s): State<AppState>, Json(b): Json<TestReadBody>) -> Response {
    if s.supervisor.e_nel_cloud() {
        return (
            StatusCode::CONFLICT,
            "nel cloud la lettura di prova la fa il pannello collegato",
        )
            .into_response();
    }
    let source: SourceDef = match serde_json::from_value(b.source) {
        Ok(v) => v,
        Err(e) => return (StatusCode::BAD_REQUEST, format!("bus non valido: {e}")).into_response(),
    };
    let esito = match source {
        SourceDef::ModbusRtu(c) => test_read::read_rtu(&c, b.read).await,
        SourceDef::ModbusTcp(c) => test_read::read_tcp(&c, b.read).await,
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                "la lettura di prova vale per i bus Modbus",
            )
                .into_response();
        }
    };
    match esito {
        Ok(rows) => Json(json!({ "rows": rows })).into_response(),
        Err(e) => Json(json!({ "error": e.to_string() })).into_response(),
    }
}
