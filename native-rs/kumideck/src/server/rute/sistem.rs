//! Aplikasi terpasang, monitor, port, mulai otomatis, dan log.

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::Json;
use serde_json::{json, Value};

use crate::actions::depan;
use crate::server::balas::{ambil, galat, json_ok, latar, unduhan, ya};
use crate::server::state::App;

pub async fn aplikasi(Query(q): Query<HashMap<String, String>>) -> Response {
    let ulang = q.get("ulang").is_some_and(|v| v == "1");
    match latar(move || crate::apps::scanner::daftar(ulang)).await {
        Ok((daftar, diambil, galat)) => json_ok(json!({
            "ok": true, "aplikasi": daftar, "diambil": diambil, "galat": galat,
        })),
        Err(r) => r,
    }
}

/// Buka kotak pilih berkas Windows: browser tidak pernah memberi jalur asli.
pub async fn pilih(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Response {
    if !app.sistem {
        return galat(
            StatusCode::NOT_IMPLEMENTED,
            "Pemilih berkas tidak tersedia.",
        );
    }
    let jenis = ambil(&body, "jenis").to_string();
    match latar(move || crate::app::pemilih::pilih(&jenis)).await {
        Ok(Ok(jalur)) => json_ok(json!({ "ok": true, "jalur": jalur })),
        Ok(Err(e)) => galat(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(r) => r,
    }
}

/// Sinyal terakhir beserta judul jendela, dipakai tombol "ambil dari jendela
/// yang sedang dibuka" di editor.
pub async fn sinyal(State(app): State<Arc<App>>) -> Response {
    let mut v = app.sinyal.lock().unwrap().clone();
    if let Some(j) = depan::info() {
        v["jendela"] = json!({ "proses": j.proses, "judul": j.judul });
    }
    json_ok(v)
}

pub async fn monitor(State(app): State<Arc<App>>) -> Response {
    json_ok(json!({ "ok": true, "monitor": *app.monitor.lock().unwrap() }))
}

pub async fn ports() -> Response {
    match latar(crate::monitor::ports::daftar).await {
        Ok(d) => json_ok(json!({ "ok": true, "daftar": d })),
        Err(r) => r,
    }
}

pub async fn akhiri_proses(Json(body): Json<Value>) -> Response {
    let pid = body.get("pid").and_then(Value::as_u64).unwrap_or(0) as u32;
    match latar(move || crate::monitor::ports::akhiri(pid)).await {
        Ok(Ok(())) => json_ok(json!({ "ok": true, "message": "Proses diakhiri." })),
        Ok(Err(e)) => galat(StatusCode::CONFLICT, e),
        Err(r) => r,
    }
}

pub async fn otomatis(State(app): State<Arc<App>>) -> Response {
    json_ok(json!({
        "ok": true,
        "aktif": app.sistem && crate::app::autostart::aktif(),
    }))
}

pub async fn otomatis_ubah(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Response {
    let ingin = ya(&body, "aktif");
    let nyala = if app.sistem {
        match crate::app::autostart::terapkan(ingin) {
            Ok(n) => n,
            Err(e) => return galat(StatusCode::INTERNAL_SERVER_ERROR, e),
        }
    } else {
        ingin
    };
    if let Err(e) = app.store.ubah(|d| d.settings.mulai_otomatis = nyala) {
        return galat(StatusCode::INTERNAL_SERVER_ERROR, e);
    }
    app.siar_state();
    json_ok(json!({ "ok": true, "aktif": nyala }))
}

pub async fn log(State(app): State<Arc<App>>) -> Response {
    unduhan(
        "text/plain; charset=utf-8",
        "kumideck.log",
        std::fs::read(app.paths.log_berkas()).unwrap_or_default(),
    )
}
