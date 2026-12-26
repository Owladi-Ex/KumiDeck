//! Keadaan, peristiwa, papan, dan ikon.

use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{header, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use serde_json::{json, Value};
use tokio_stream::wrappers::errors::BroadcastStreamRecvError;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

use crate::data::models::{baca_deck, Deck};
use crate::server::balas::{ambil, galat, galat_kode, json_ok, latar, unduhan};
use crate::server::keamanan::Asal;
use crate::server::state::{App, VERSI};

pub async fn state(State(app): State<Arc<App>>, Extension(asal): Extension<Asal>) -> Response {
    json_ok(app.state(asal.lan))
}

pub async fn hello(State(app): State<Arc<App>>) -> Response {
    json_ok(json!({ "ok": true, "versi": VERSI, "port": app.port }))
}

/// Menghitung sambungan hidup per ponsel; berkurang sendiri saat putus.
struct Sambungan(Arc<App>, String);

impl Sambungan {
    fn baru(app: Arc<App>, id: String) -> Self {
        if !id.is_empty() {
            app.store.pasangan.sambung(&id);
            app.siar_perangkat();
        }
        Self(app, id)
    }
}

impl Drop for Sambungan {
    fn drop(&mut self) {
        if !self.1.is_empty() {
            self.0.store.pasangan.putus(&self.1);
            self.0.siar_perangkat();
        }
    }
}

pub async fn events(State(app): State<Arc<App>>, Extension(asal): Extension<Asal>) -> Response {
    let rx = app.hub.langgan();
    let lan = asal.lan;
    let sambungan = Sambungan::baru(app.clone(), asal.perangkat);
    /* Keadaan penuh dikirim lebih dulu supaya layar yang baru tersambung (atau
    tersambung lagi sesudah ponsel tidur) tidak menampilkan papan lama. */
    let awal = Event::default()
        .event("sync")
        .data(app.state(lan).to_string());
    let lanjut = BroadcastStream::new(rx)
        .take_while(move |_| {
            sambungan.1.is_empty() || sambungan.0.store.pasangan.masih_sah(&sambungan.1)
        })
        .map(move |hasil| match hasil {
            Ok(p) => {
                let data = if lan { p.lan.unwrap_or(p.data) } else { p.data };
                Event::default().event(p.nama).data(&*data)
            }
            /* Ada peristiwa yang terlewat: kirim ulang keadaan penuh. */
            Err(BroadcastStreamRecvError::Lagged(_)) => Event::default()
                .event("sync")
                .data(app.state(lan).to_string()),
        });
    let aliran = tokio_stream::once(awal)
        .chain(lanjut)
        .map(Ok::<Event, Infallible>);
    Sse::new(aliran)
        .keep_alive(KeepAlive::default())
        .into_response()
}

pub async fn tutup_pemberitahuan(State(app): State<Arc<App>>) -> Response {
    app.store.tutup_pemberitahuan();
    json_ok(json!({ "ok": true }))
}

/* --------------------------------------------------------------------- deck --- */

fn jawab_deck(app: &App) -> Response {
    json_ok(json!({ "ok": true, "deck": *app.store.deck() }))
}

pub async fn deck_get(State(app): State<Arc<App>>) -> Response {
    jawab_deck(&app)
}

/// Bagian papan yang dibekukan oleh kunci tata letak.
fn tata_letak(d: &Deck) -> Value {
    json!([d.pages, d.profile, d.otomatis])
}

pub async fn deck_post(State(app): State<Arc<App>>, Json(mut body): Json<Value>) -> Response {
    let Some(nilai) = body.get_mut("deck").map(Value::take) else {
        return galat(StatusCode::BAD_REQUEST, "Papan tidak ikut terkirim.");
    };
    let baru = match baca_deck(nilai) {
        Ok(d) => d,
        Err(e) => return galat(StatusCode::BAD_REQUEST, e),
    };
    let lama = app.store.deck();
    if lama.settings.terkunci && tata_letak(&lama) != tata_letak(&baru) {
        return galat_kode(
            StatusCode::LOCKED,
            "terkunci",
            "Papan terkunci. Buka kuncinya dulu untuk mengubah.",
            json!({ "deck": *lama }),
        );
    }
    let rev = body.get("rev").and_then(Value::as_i64);
    let hasil = app.store.ubah(|d| {
        /* Diperiksa di dalam kunci supaya dua layar tidak saling menimpa. */
        if rev.is_some_and(|r| r != d.rev) {
            return false;
        }
        *d = baru;
        true
    });
    match hasil {
        Ok(true) => {}
        Ok(false) => {
            return galat_kode(
                StatusCode::CONFLICT,
                "basi",
                "Papan sudah berubah di tempat lain.",
                json!({ "deck": *app.store.deck() }),
            )
        }
        Err(e) => return galat(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
    if app.sistem {
        crate::app::autostart::selaraskan(app.store.deck().settings.mulai_otomatis);
    }
    app.siar_state();
    jawab_deck(&app)
}

pub async fn ekspor(State(app): State<Arc<App>>) -> Response {
    unduhan(
        "application/json; charset=utf-8",
        "kumideck-papan.json",
        serde_json::to_string_pretty(&*app.store.deck()).unwrap_or_default(),
    )
}

pub async fn impor(State(app): State<Arc<App>>, Json(mut body): Json<Value>) -> Response {
    let nilai = match body.get_mut("deck") {
        Some(d) => d.take(),
        None => body,
    };
    let mut baru = match baca_deck(nilai) {
        Ok(d) => d,
        Err(e) => return galat(StatusCode::BAD_REQUEST, e),
    };
    baru.cabut_izin_skrip();
    ganti_papan(&app, baru)
}

/// Ganti seluruh papan; isi lama selalu masuk cadangan lebih dulu.
pub fn ganti_papan(app: &App, baru: Deck) -> Response {
    if let Err(e) = app.store.ubah_besar(|d| *d = baru) {
        return galat(StatusCode::INTERNAL_SERVER_ERROR, e);
    }
    app.siar_state();
    jawab_deck(app)
}

/* -------------------------------------------------------------------- ikon --- */

fn daftar_ikon(app: &App) -> Vec<Value> {
    let mut daftar: Vec<Value> = std::fs::read_dir(app.paths.ikon())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let nama = e.file_name().to_string_lossy().to_string();
            let (id, ext) = nama.rsplit_once('.')?;
            let sah = id.starts_with("kst_") && matches!(ext, "svg" | "png" | "webp");
            sah.then(|| {
                json!({
                    "id": id,
                    "url": format!("/ikon/{id}"),
                    "ukuran": e.metadata().map(|m| m.len()).unwrap_or(0),
                })
            })
        })
        .collect();
    daftar.sort_by_key(|v| ambil(v, "id").to_string());
    daftar
}

pub async fn ikon(State(app): State<Arc<App>>) -> Response {
    json_ok(json!({ "ok": true, "ikon": daftar_ikon(&app) }))
}

/// Isi badan adalah berkas gambarnya langsung.
pub async fn ikon_unggah(State(app): State<Arc<App>>, isi: Bytes) -> Response {
    let awal = String::from_utf8_lossy(&isi[..isi.len().min(512)]).to_lowercase();
    let ext = if isi.starts_with(b"\x89PNG\r\n\x1a\n") {
        "png"
    } else if isi.len() > 12 && &isi[..4] == b"RIFF" && &isi[8..12] == b"WEBP" {
        "webp"
    } else if awal.contains("<svg") {
        "svg"
    } else {
        return galat(StatusCode::BAD_REQUEST, "Pilih gambar SVG, PNG, atau WebP.");
    };
    if isi.len() > 512 * 1024 {
        return galat(StatusCode::PAYLOAD_TOO_LARGE, "Ikon maksimal 512 KB.");
    }
    simpan_ikon(&app, &crate::data::sah::id_baru("kst"), ext, &isi)
}

fn simpan_ikon(app: &App, id: &str, ext: &str, isi: &[u8]) -> Response {
    let tujuan = app.paths.ikon().join(format!("{id}.{ext}"));
    match crate::data::store::tulis_aman(&tujuan, isi) {
        Ok(()) => json_ok(json!({ "ok": true, "id": id, "ikon": daftar_ikon(app) })),
        Err(e) => galat(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Ikon gagal disimpan: {e}"),
        ),
    }
}

pub async fn ikon_hapus(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Response {
    let id = ambil(&body, "id");
    if !id.starts_with("kst_") || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return galat(StatusCode::BAD_REQUEST, "Ikon tidak dikenal.");
    }
    if serde_json::to_string(&*app.store.deck())
        .unwrap_or_default()
        .contains(&format!("\"{id}\""))
    {
        return galat(
            StatusCode::CONFLICT,
            "Ikon ini masih dipakai sebuah tombol.",
        );
    }
    for ext in ["svg", "png", "webp"] {
        let _ = std::fs::remove_file(app.paths.ikon().join(format!("{id}.{ext}")));
    }
    json_ok(json!({ "ok": true, "ikon": daftar_ikon(&app) }))
}

pub async fn ikon_aplikasi(Query(q): Query<HashMap<String, String>>) -> Response {
    let target = q.get("target").cloned().unwrap_or_default();
    match latar(move || crate::apps::ikon::png(&target)).await {
        Ok(Some(isi)) => (
            [
                (header::CONTENT_TYPE, "image/png"),
                (header::CACHE_CONTROL, "private, max-age=86400"),
            ],
            isi,
        )
            .into_response(),
        Ok(None) => galat(StatusCode::NOT_FOUND, "Aplikasi ini tidak punya ikon."),
        Err(r) => r,
    }
}

/// Simpan ikon aplikasi sebagai ikon tombol. Target yang sama memakai berkas
/// yang sama supaya folder ikon tidak menumpuk.
pub async fn ikon_aplikasi_simpan(
    State(app): State<Arc<App>>,
    Json(body): Json<Value>,
) -> Response {
    let target = ambil(&body, "target").to_string();
    let id = format!("kst_{}", crate::apps::scanner::sidik8(&target));
    match latar(move || crate::apps::ikon::png(&target)).await {
        Ok(Some(isi)) => simpan_ikon(&app, &id, "png", &isi),
        Ok(None) => galat(StatusCode::NOT_FOUND, "Aplikasi ini tidak punya ikon."),
        Err(r) => r,
    }
}
