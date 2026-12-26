//! Cadangan papan dan arsip zip semua data.

use std::collections::HashMap;
use std::io::{Cursor, Read, Write};
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::Json;
use serde_json::{json, Value};

use super::papan::ganti_papan;
use crate::data::models::{baca_deck_teks, Deck};
use crate::data::store::{daftar_cadangan, tulis_aman};
use crate::server::balas::{ambil, galat, json_ok, latar, unduhan};
use crate::server::state::App;

const MAKS_ENTRI: u64 = 64 * 1024 * 1024;

pub async fn daftar(State(app): State<Arc<App>>) -> Response {
    let daftar: Vec<Value> = daftar_cadangan(&app.paths)
        .into_iter()
        .map(|(nama, waktu)| {
            let ms = waktu
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            let isi = std::fs::read_to_string(app.paths.cadangan().join(&nama))
                .ok()
                .and_then(|t| baca_deck_teks(&t).ok());
            json!({
                "nama": nama,
                "waktu": ms,
                "halaman": isi.as_ref().map(|d| d.pages.len()),
                "tombol": isi.as_ref().map(|d| {
                    d.pages.iter().map(|p| p.keys.iter().flatten().count()).sum::<usize>()
                }),
            })
        })
        .collect();
    json_ok(json!({ "ok": true, "cadangan": daftar }))
}

/// Cadangkan sekarang, tanpa menunggu jeda rutin.
pub async fn buat(State(app): State<Arc<App>>) -> Response {
    match app.store.ubah_besar(|_| ()) {
        Ok(()) => {
            app.siar_state();
            json_ok(json!({ "ok": true }))
        }
        Err(e) => galat(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

pub async fn pulihkan(State(app): State<Arc<App>>, Json(body): Json<Value>) -> Response {
    let nama = ambil(&body, "nama");
    if !daftar_cadangan(&app.paths).iter().any(|(n, _)| n == nama) {
        return galat(StatusCode::NOT_FOUND, "Cadangan itu sudah tidak ada.");
    }
    let teks = std::fs::read_to_string(app.paths.cadangan().join(nama)).unwrap_or_default();
    match baca_deck_teks(&teks) {
        Ok(d) => ganti_papan(&app, d),
        Err(e) => galat(StatusCode::UNPROCESSABLE_ENTITY, e),
    }
}

/* ------------------------------------------------------------------- arsip --- */

fn ekstensi_sah(folder: &str, nama: &str) -> bool {
    let ext = nama.rsplit('.').next().unwrap_or("").to_lowercase();
    match folder {
        "ikon" => matches!(ext.as_str(), "svg" | "png" | "webp"),
        _ => crate::soundboard::EKSTENSI.contains(&ext.as_str()),
    }
}

/// `ikon/kst_1.png` menjadi (`ikon`, `kst_1.png`). Jalur lain diabaikan.
fn urai_nama(nama: &str) -> Option<(&'static str, String)> {
    let (folder, sisa) = nama.trim_start_matches('/').split_once('/')?;
    let folder = match folder {
        "ikon" => "ikon",
        "suara" => "suara",
        _ => return None,
    };
    let aman = !sisa.is_empty()
        && !sisa.starts_with('.')
        && !sisa.contains(['/', '\\', ':'])
        && !sisa.contains("..");
    (aman && ekstensi_sah(folder, sisa)).then(|| (folder, sisa.to_string()))
}

fn susun_arsip(app: &App, mau: impl Fn(&str) -> bool) -> Option<Vec<u8>> {
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opsi = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    if mau("papan") {
        z.start_file("deck.json", opsi).ok()?;
        z.write_all(&serde_json::to_vec_pretty(&*app.store.deck()).ok()?)
            .ok()?;
    }
    for (folder, jalur) in [("ikon", app.paths.ikon()), ("suara", app.paths.suara())] {
        if !mau(folder) {
            continue;
        }
        for e in std::fs::read_dir(jalur).ok()?.flatten() {
            let nama = e.file_name().to_string_lossy().to_string();
            if !e.path().is_file() || !ekstensi_sah(folder, &nama) {
                continue;
            }
            z.start_file(format!("{folder}/{nama}"), opsi).ok()?;
            z.write_all(&std::fs::read(e.path()).ok()?).ok()?;
        }
    }
    Some(z.finish().ok()?.into_inner())
}

/// `GET /api/cadangan/arsip?isi=papan,ikon,suara`
pub async fn arsip(
    State(app): State<Arc<App>>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let isi = q.get("isi").cloned().unwrap_or_default();
    let hasil = latar(move || {
        susun_arsip(&app, |k| {
            isi.is_empty() || isi.split(',').any(|x| x.trim() == k)
        })
    })
    .await;
    match hasil {
        Ok(Some(b)) => unduhan(
            "application/zip",
            &format!("kumideck-{}.zip", crate::core::waktu::cap()),
            b,
        ),
        Ok(None) => galat(StatusCode::INTERNAL_SERVER_ERROR, "Arsip gagal disusun."),
        Err(r) => r,
    }
}

struct Isi {
    deck: Deck,
    berkas: Vec<(&'static str, String, Vec<u8>)>,
}

/// Baca dan periksa seluruh arsip sebelum satu berkas pun ditulis.
fn baca_arsip(badan: &[u8]) -> Result<Isi, String> {
    let mut z = zip::ZipArchive::new(Cursor::new(badan))
        .map_err(|_| "Berkas ini bukan arsip zip KumiDeck.".to_string())?;
    let mut deck = None;
    let mut berkas = Vec::new();
    for i in 0..z.len() {
        let mut e = z
            .by_index(i)
            .map_err(|_| "Arsip rusak, tidak ada yang diubah.".to_string())?;
        if e.is_dir() {
            continue;
        }
        let nama = e.name().to_string();
        let tujuan = urai_nama(&nama);
        if nama != "deck.json" && tujuan.is_none() {
            continue;
        }
        let mut isi = Vec::new();
        e.by_ref()
            .take(MAKS_ENTRI + 1)
            .read_to_end(&mut isi)
            .map_err(|_| "Arsip rusak, tidak ada yang diubah.".to_string())?;
        if isi.len() as u64 > MAKS_ENTRI {
            return Err(format!("{nama} di dalam arsip terlalu besar."));
        }
        match tujuan {
            Some((folder, n)) => berkas.push((folder, n, isi)),
            None => deck = Some(baca_deck_teks(&String::from_utf8_lossy(&isi))?),
        }
    }
    Ok(Isi {
        deck: deck.ok_or("Arsip ini tidak berisi papan (deck.json).")?,
        berkas,
    })
}

pub async fn pulihkan_arsip(State(app): State<Arc<App>>, badan: Bytes) -> Response {
    let isi = match latar(move || baca_arsip(&badan)).await {
        Ok(Ok(i)) => i,
        Ok(Err(e)) => return galat(StatusCode::UNPROCESSABLE_ENTITY, e),
        Err(r) => return r,
    };
    let Isi { mut deck, berkas } = isi;
    deck.cabut_izin_skrip();
    /* Sumber suara berupa jalur penuh di komputer asal; arahkan ke sini. */
    for s in &mut deck.soundboard {
        let nama = s
            .sumber
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or("")
            .to_string();
        if berkas.iter().any(|(f, n, _)| *f == "suara" && *n == nama) {
            s.sumber = app.paths.suara().join(nama).to_string_lossy().to_string();
        }
    }
    for (folder, nama, isi) in berkas {
        let tujuan = app.paths.data.join(folder).join(nama);
        if let Err(e) = tulis_aman(&tujuan, &isi) {
            return galat(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Papan tidak diubah, berkas gagal ditulis: {e}"),
            );
        }
    }
    ganti_papan(&app, deck)
}

#[cfg(test)]
mod uji {
    use super::urai_nama;

    #[test]
    fn nama_arsip() {
        assert_eq!(
            urai_nama("ikon/kst_1.png"),
            Some(("ikon", "kst_1.png".to_string()))
        );
        for n in [
            "ikon/../deck.json",
            "suara/x.exe",
            "suara/a/b.mp3",
            "ikon/..\\x.png",
            "tls/kunci.png",
            "ikon/",
        ] {
            assert_eq!(urai_nama(n), None, "{n}");
        }
    }
}
