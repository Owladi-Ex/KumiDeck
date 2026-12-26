//! Daftar rute HTTP. Isinya ada di `rute/`.

use std::sync::Arc;

use axum::extract::DefaultBodyLimit;
use axum::routing::{get, post};
use axum::Router;

use super::rute::{cadangan, papan, pasangan, sistem, suara, tekan};
use super::state::App;
use super::{assets, keamanan};

const MB: usize = 1024 * 1024;

pub fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/api/state", get(papan::state))
        .route("/api/events", get(papan::events))
        .route("/api/hello", get(papan::hello).post(papan::hello))
        .route("/api/deck", get(papan::deck_get).post(papan::deck_post))
        .route("/api/deck/export", get(papan::ekspor))
        .route("/api/deck/import", post(papan::impor))
        .route("/api/pemberitahuan/tutup", post(papan::tutup_pemberitahuan))
        .route("/api/icons", get(papan::ikon).post(papan::ikon_unggah))
        .route("/api/icons/hapus", post(papan::ikon_hapus))
        .route(
            "/api/appicon",
            get(papan::ikon_aplikasi).post(papan::ikon_aplikasi_simpan),
        )
        .route("/api/pair", post(pasangan::pasangkan))
        .route("/api/pair-info", get(pasangan::info))
        .route("/api/pair/ganti", post(pasangan::ganti_kode))
        .route("/api/devices/revoke", post(pasangan::cabut))
        .route("/api/qr.svg", get(pasangan::qr))
        .route("/api/sertifikat", get(pasangan::sertifikat))
        .route("/sertifikat.cer", get(pasangan::sertifikat))
        .route("/api/press", post(tekan::tekan))
        .route("/api/press/izinkan", post(tekan::izinkan))
        .route("/api/tekan/{halaman}/{slot}", post(tekan::tekan_slot))
        .route("/api/aksi", post(tekan::aksi))
        .route("/api/aksi/hentikan", post(tekan::hentikan))
        .route("/api/cadangan", get(cadangan::daftar).post(cadangan::buat))
        .route("/api/cadangan/pulihkan", post(cadangan::pulihkan))
        .route(
            "/api/cadangan/arsip",
            get(cadangan::arsip)
                .post(cadangan::pulihkan_arsip)
                .layer(DefaultBodyLimit::max(600 * MB)),
        )
        .route("/api/audio/status", get(suara::status))
        .route("/api/audio/perangkat", get(suara::perangkat))
        .route("/api/audio/unduhan", get(suara::unduhan))
        .route("/api/audio/mainkan", post(suara::mainkan))
        .route("/api/audio/hentikan", post(suara::hentikan))
        .route(
            "/api/suara/unggah",
            post(suara::unggah).layer(DefaultBodyLimit::max(26 * MB)),
        )
        .route("/api/soundboard/simpan", post(suara::simpan))
        .route("/api/soundboard/hapus", post(suara::hapus))
        .route("/api/apps", get(sistem::aplikasi))
        .route("/api/pilih", post(sistem::pilih))
        .route("/api/sinyal", get(sistem::sinyal))
        .route("/api/monitor", get(sistem::monitor))
        .route("/api/ports", get(sistem::ports))
        .route("/api/proc/end", post(sistem::akhiri_proses))
        .route(
            "/api/otomatis",
            get(sistem::otomatis).post(sistem::otomatis_ubah),
        )
        .route("/api/log/unduh", get(sistem::log))
        .fallback(assets::fallback)
        .layer(DefaultBodyLimit::max(8 * MB))
        .layer(axum::middleware::from_fn_with_state(
            app.clone(),
            keamanan::gerbang,
        ))
        .with_state(app)
}
