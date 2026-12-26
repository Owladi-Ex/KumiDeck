//! Menekan tombol dan menjalankan aksi.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::{Extension, Json};
use serde_json::{json, Value};

use crate::actions::{self, kondisi, Hasil, Konteks};
use crate::data::models::{baca_aksi, Aksi, Halaman, Tombol};
use crate::server::balas::{ambil, galat, galat_kode, json_ok, latar, ya};
use crate::server::keamanan::Asal;
use crate::server::state::{now_ms, App};

pub async fn tekan(
    State(app): State<Arc<App>>,
    Extension(asal): Extension<Asal>,
    Json(body): Json<Value>,
) -> Response {
    let deck = app.store.deck();
    let Some(h) = deck.pages.iter().find(|h| h.id == ambil(&body, "pageId")) else {
        return galat(StatusCode::NOT_FOUND, "Halaman ini sudah tidak ada.");
    };
    let Some(k) = h.tombol(ambil(&body, "keyId")) else {
        return galat(StatusCode::NOT_FOUND, "Tombol ini sudah tidak ada.");
    };
    kerjakan(app, asal, h.clone(), k.clone(), ya(&body, "kedua")).await
}

/// Untuk skrip luar: tekan berdasarkan nomor petak, mulai dari 0.
pub async fn tekan_slot(
    State(app): State<Arc<App>>,
    Extension(asal): Extension<Asal>,
    Path((halaman, slot)): Path<(String, usize)>,
) -> Response {
    let deck = app.store.deck();
    let Some(h) = deck.pages.iter().find(|h| h.id == halaman) else {
        return galat(StatusCode::NOT_FOUND, "Halaman tidak ditemukan.");
    };
    let Some(Some(k)) = h.keys.get(slot) else {
        return galat(StatusCode::NOT_FOUND, "Petak itu kosong.");
    };
    kerjakan(app, asal, h.clone(), k.clone(), false).await
}

fn nama_berkas(target: &str) -> &str {
    target.rsplit(['\\', '/']).next().unwrap_or(target)
}

async fn kerjakan(
    app: Arc<App>,
    asal: Asal,
    halaman: Halaman,
    tombol: Tombol,
    kedua: bool,
) -> Response {
    let aksi = if kedua {
        match &tombol.action_kedua {
            Some(a) => a.clone(),
            None => {
                return galat(
                    StatusCode::NOT_FOUND,
                    "Tombol ini belum punya aksi tekan lama.",
                )
            }
        }
    } else {
        tombol.action.clone()
    };

    /* Seluruh isi aksi diperiksa sebelum langkah pertama jalan, termasuk skrip
    yang tersembunyi di dalam urutan. */
    let belum = aksi.skrip_belum_diizinkan();
    if !belum.is_empty() {
        let skrip: Vec<Value> = belum
            .iter()
            .map(|a| {
                let t = a.target.as_deref().unwrap_or("");
                if asal.lan {
                    json!({ "nama": nama_berkas(t) })
                } else {
                    json!({ "nama": nama_berkas(t), "target": t, "args": a.args })
                }
            })
            .collect();
        if asal.lan {
            app.hub.siar_dua(
                "izin",
                &json!({
                    "pageId": halaman.id, "keyId": tombol.id, "kedua": kedua,
                    "dari": app.store.pasangan.nama(&asal.perangkat),
                }),
                Some(&json!({})),
            );
        }
        return galat_kode(
            StatusCode::CONFLICT,
            "butuh-izin",
            if asal.lan {
                "Tombol ini menjalankan skrip. Setujui dulu di layar komputer."
            } else {
                "Tombol ini menjalankan skrip yang belum kamu setujui."
            },
            json!({ "skrip": skrip }),
        );
    }

    jalankan(app, asal, halaman, tombol, aksi).await
}

async fn jalankan(
    app: Arc<App>,
    asal: Asal,
    halaman: Halaman,
    tombol: Tombol,
    aksi: Aksi,
) -> Response {
    let mulai = now_ms();
    let ctx = Konteks::baru(&app);
    let syarat = tombol.kondisi.clone();
    let id_halaman = halaman.id.clone();
    let hasil = latar(move || {
        if let Some(Err(alasan)) = syarat.map(|s| kondisi::terpenuhi(&s, &halaman)) {
            return Hasil {
                pesan: alasan,
                ..Hasil::default()
            };
        }
        actions::jalankan(&aksi, &ctx)
    })
    .await;
    let hasil = match hasil {
        Ok(h) => h,
        Err(r) => return r,
    };
    let perangkat = if asal.lan {
        app.store.pasangan.nama(&asal.perangkat)
    } else {
        String::new()
    };
    app.catat_tekan(&id_halaman, &tombol, perangkat, &hasil, now_ms() - mulai);
    jawab(&hasil)
}

fn jawab(h: &Hasil) -> Response {
    json_ok(json!({
        "ok": h.ok,
        "message": h.pesan,
        "navigate": h.navigate,
        "volume": h.volume,
    }))
}

/// Setujui semua skrip di balik satu tombol, simpan izinnya, lalu jalankan.
/// Penjaga sudah memastikan ini hanya bisa dipanggil dari komputer.
pub async fn izinkan(
    State(app): State<Arc<App>>,
    Extension(asal): Extension<Asal>,
    Json(body): Json<Value>,
) -> Response {
    let (hid, kid) = (ambil(&body, "pageId"), ambil(&body, "keyId"));
    let kedua = ya(&body, "kedua");
    let hasil = app.store.ubah(|deck| {
        let k = deck
            .pages
            .iter_mut()
            .find(|h| h.id == hid)?
            .tombol_ubah(kid)?;
        let aksi = if kedua {
            k.action_kedua.as_mut()?
        } else {
            &mut k.action
        };
        aksi.telusuri_ubah(&mut |a| {
            if a.tipe == "skrip" {
                a.izin = true;
            }
        });
        Some(())
    });
    match hasil {
        Ok(Some(())) => {}
        Ok(None) => return galat(StatusCode::NOT_FOUND, "Tombol ini sudah tidak ada."),
        Err(e) => return galat(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
    app.siar_state();
    if body.get("jalankan") == Some(&Value::Bool(false)) {
        return json_ok(json!({ "ok": true, "message": "Skrip diizinkan." }));
    }
    let deck = app.store.deck();
    let Some(h) = deck.pages.iter().find(|h| h.id == hid) else {
        return galat(StatusCode::NOT_FOUND, "Halaman ini sudah tidak ada.");
    };
    let Some(k) = h.tombol(kid) else {
        return galat(StatusCode::NOT_FOUND, "Tombol ini sudah tidak ada.");
    };
    kerjakan(app.clone(), asal, h.clone(), k.clone(), kedua).await
}

/// Jalankan aksi tanpa tombol: "Coba" di editor, dan penggeser volume. Dari
/// ponsel hanya kontrol suara yang diterima.
pub async fn aksi(
    State(app): State<Arc<App>>,
    Extension(asal): Extension<Asal>,
    Json(body): Json<Value>,
) -> Response {
    let aksi = match baca_aksi(body) {
        Ok(a) => a,
        Err(e) => return galat(StatusCode::BAD_REQUEST, e),
    };
    if asal.lan && !matches!(aksi.tipe.as_str(), "volume" | "media" | "mic") {
        return galat_kode(
            StatusCode::FORBIDDEN,
            "hanya-desktop",
            "Aksi ini hanya bisa dijalankan lewat tombol.",
            json!({}),
        );
    }
    let ctx = Konteks::baru(&app);
    match latar(move || actions::jalankan(&aksi, &ctx)).await {
        Ok(h) => jawab(&h),
        Err(r) => r,
    }
}

pub async fn hentikan() -> Response {
    let ada = actions::hentikan_urutan();
    json_ok(json!({
        "ok": true,
        "message": if ada { "Urutan dihentikan." } else { "Tidak ada urutan yang berjalan." },
    }))
}
