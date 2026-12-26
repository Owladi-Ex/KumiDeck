//! Soundboard.

use std::collections::HashMap;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::{Extension, Json};
use serde_json::{json, Value};

use crate::actions::perangkat;
use crate::server::balas::{ambil, galat, galat_kode, json_ok, latar};
use crate::server::keamanan::Asal;
use crate::server::state::App;
use crate::soundboard;

pub async fn status() -> Response {
    match latar(soundboard::status).await {
        Ok(v) => json_ok(v),
        Err(r) => r,
    }
}

/// Perangkat keluaran untuk Setelan, plus nama yang dipakai mode otomatis.
pub async fn perangkat() -> Response {
    match latar(|| (perangkat::daftar(), perangkat::nama_otomatis())).await {
        Ok((daftar, (volume, suara))) => json_ok(json!({
            "ok": true,
            "daftar": daftar
                .iter()
                .map(|k| json!({ "id": k.id, "nama": k.nama }))
                .collect::<Vec<_>>(),
            "volume": volume,
            "suara": suara,
        })),
        Err(r) => r,
    }
}

pub async fn unduhan(State(app): State<Arc<App>>) -> Response {
    json_ok(soundboard::status_unduhan(
        &app.paths,
        &app.store.deck().soundboard,
    ))
}

pub async fn mainkan(
    State(app): State<Arc<App>>,
    Extension(asal): Extension<Asal>,
    Json(body): Json<Value>,
) -> Response {
    let persen = |v: Option<&Value>| v.and_then(Value::as_i64).unwrap_or(100).clamp(0, 100);
    let deck = app.store.deck();
    let id = ambil(&body, "id");
    let (sumber, volume) = match deck.soundboard.iter().find(|s| s.id == id) {
        /* Penggeser utama mengecilkan volume per suara, tidak pernah melebihinya. */
        Some(s) => (
            s.sumber.clone(),
            (s.volume * persen(body.get("volume")) + 50) / 100,
        ),
        None if asal.lan => {
            return galat(StatusCode::NOT_FOUND, "Suara ini sudah tidak ada.");
        }
        None => (
            ambil(&body, "sumber").to_string(),
            persen(body.get("volume")),
        ),
    };
    let keluaran = &deck.settings.perangkat_suara;
    match soundboard::mainkan(app.paths.clone(), &sumber, volume, keluaran).await {
        Ok(()) => json_ok(json!({ "ok": true })),
        Err(e) => galat(StatusCode::BAD_GATEWAY, e),
    }
}

pub async fn hentikan() -> Response {
    match latar(soundboard::hentikan).await {
        Ok(v) => json_ok(v),
        Err(r) => r,
    }
}

/// Isi badan adalah berkas suaranya langsung; `?nama=` menentukan jenisnya.
pub async fn unggah(
    State(app): State<Arc<App>>,
    Query(q): Query<HashMap<String, String>>,
    isi: Bytes,
) -> Response {
    let nama = q.get("nama").map(String::as_str).unwrap_or("");
    match soundboard::unggah(&app.paths, nama, &isi) {
        Ok(sumber) => json_ok(json!({ "ok": true, "sumber": sumber })),
        Err(pesan) => galat(StatusCode::BAD_REQUEST, pesan),
    }
}

fn terkunci() -> Response {
    galat_kode(
        StatusCode::LOCKED,
        "terkunci",
        "Papan terkunci. Buka kuncinya dulu untuk mengubah soundboard.",
        json!({}),
    )
}

pub async fn simpan(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Response {
    let deck = app.store.deck();
    if deck.settings.terkunci {
        return terkunci();
    }
    let Some(item) = body.get("item").and_then(soundboard::normal_item) else {
        return galat(
            StatusCode::BAD_REQUEST,
            "Berkas suara tidak ditemukan. Pilih berkas di komputer ini atau isi tautan http(s).",
        );
    };
    let baru = !deck.soundboard.iter().any(|s| s.id == item.id);
    if baru && deck.soundboard.len() >= soundboard::MAKS_SUARA {
        return galat(
            StatusCode::BAD_REQUEST,
            format!("Soundboard maksimal {} suara.", soundboard::MAKS_SUARA),
        );
    }
    let hasil = app.store.ubah(
        |d| match d.soundboard.iter_mut().find(|s| s.id == item.id) {
            Some(s) => *s = item.clone(),
            None => d.soundboard.push(item.clone()),
        },
    );
    if let Err(e) = hasil {
        return galat(StatusCode::INTERNAL_SERVER_ERROR, e);
    }
    soundboard::unduh_latar(app.paths.clone(), item.sumber.clone());
    app.siar_state();
    json_ok(json!({ "ok": true, "item": item }))
}

pub async fn hapus(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Response {
    let deck = app.store.deck();
    if deck.settings.terkunci {
        return terkunci();
    }
    let id = ambil(&body, "id");
    let Some(item) = deck.soundboard.iter().find(|s| s.id == id) else {
        return galat(StatusCode::NOT_FOUND, "Suara ini sudah tidak ada.");
    };
    if let Err(e) = app.store.ubah(|d| d.soundboard.retain(|s| s.id != id)) {
        return galat(StatusCode::INTERNAL_SERVER_ERROR, e);
    }
    soundboard::lupakan(&app.paths, &item.sumber);
    app.siar_state();
    json_ok(json!({ "ok": true }))
}
