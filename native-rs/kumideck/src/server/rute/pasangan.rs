//! Pemasangan ponsel, kode QR, dan sertifikat HTTPS.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{ConnectInfo, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

use crate::server::balas::{ambil, galat, json_ok, unduhan};
use crate::server::keamanan::terlalu_sering;
use crate::server::state::App;

pub async fn info(State(app): State<Arc<App>>) -> Response {
    let s = app.server_json();
    let kode = app.store.pasangan.kode();
    let (url, url_https) = (ambil(&s, "lanUrl"), ambil(&s, "lanUrlHttps"));
    /* QR membawa kode, jadi ponsel langsung terpasang begitu memindai. */
    let qr = |u: &str| match u {
        "" => String::new(),
        u => format!("/api/qr.svg?data={}", kode_url(&format!("{u}?kode={kode}"))),
    };
    json_ok(json!({
        "ok": true,
        "url": url,
        "urlHttps": url_https,
        "qrUrl": qr(url),
        "qrUrlHttps": qr(url_https),
        "tautan": format!("{url}?kode={kode}"),
        "kode": app.store.pasangan.kode_tampil(),
    }))
}

pub async fn ganti_kode(State(app): State<Arc<App>>) -> Response {
    app.store.pasangan.ganti_kode();
    json_ok(json!({ "ok": true, "kode": app.store.pasangan.kode_tampil() }))
}

pub async fn qr(Query(q): Query<HashMap<String, String>>) -> Response {
    use qrcode::render::svg::Color;
    let data = q.get("data").map(String::as_str).unwrap_or("");
    let data: String = data.chars().take(300).collect();
    match qrcode::QrCode::new(data.as_bytes()) {
        Ok(kode) => {
            let svg = kode
                .render::<Color>()
                .min_dimensions(320, 320)
                .quiet_zone(true)
                .dark_color(Color("#111111"))
                .light_color(Color("#ffffff"))
                .build();
            ([(header::CONTENT_TYPE, "image/svg+xml")], svg).into_response()
        }
        Err(_) => galat(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Data terlalu panjang untuk kode QR.",
        ),
    }
}

fn kode_url(teks: &str) -> String {
    teks.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

pub async fn pasangkan(
    State(app): State<Arc<App>>,
    ConnectInfo(alamat): ConnectInfo<SocketAddr>,
    Json(body): Json<Value>,
) -> Response {
    let ip = alamat.ip().to_canonical().to_string();
    if app.terlalu_sering(&ip) {
        return terlalu_sering();
    }
    let atau = |k: &str, lain: &'static str| match ambil(&body, k) {
        "" => lain.to_string(),
        v => v.to_string(),
    };
    let token = app.store.pasangan.pasangkan(
        ambil(&body, "kode"),
        ambil(&body, "deviceId"),
        &atau("platform", "android"),
        &atau("name", "Ponsel"),
    );
    let Some(token) = token else {
        app.catat_gagal(&ip);
        return galat(
            StatusCode::UNAUTHORIZED,
            "Kode salah. Lihat kode terbaru di layar Perangkat pada KumiDeck.",
        );
    };
    app.lupakan_gagal(&ip);
    app.siar_perangkat();
    json_ok(json!({ "ok": true, "token": token, "state": app.state(true) }))
}

pub async fn cabut(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Response {
    if !app.store.pasangan.cabut(ambil(&body, "deviceId")) {
        return galat(
            StatusCode::NOT_FOUND,
            "Perangkat itu sudah tidak terpasang.",
        );
    }
    /* Siaran ini juga memutus aliran peristiwa ponsel yang dicabut. */
    app.siar_perangkat();
    json_ok(json!({ "ok": true, "devices": app.store.pasangan.json() }))
}

pub async fn sertifikat(State(app): State<Arc<App>>) -> Response {
    match std::fs::read(app.paths.tls().join("kumideck.cer")) {
        Ok(isi) => unduhan("application/x-x509-ca-cert", "kumideck.cer", isi),
        Err(_) => galat(StatusCode::NOT_FOUND, "Sertifikat belum dibuat."),
    }
}
