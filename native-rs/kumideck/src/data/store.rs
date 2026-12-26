//! Baca/tulis `data/deck.json` dan `data/secret.json`.
//!
//! Tulis atomik (`.tmp` lalu ganti nama), dan papan di memori hanya berganti
//! kalau berkasnya benar-benar tersimpan. Cadangan dijarangkan supaya sepuluh
//! ketukan simpan tidak menghapus riwayat seminggu.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use serde_json::json;

use super::models::{baca_deck_teks, Deck};
use super::perangkat::Pasangan;
use super::sah::normalisasi;
use crate::core::paths::Paths;

/// Jarak minimal antar cadangan rutin.
const JEDA_CADANGAN: Duration = Duration::from_secs(10 * 60);
/// Cadangan terbaru yang selalu disimpan, lalu satu per hari sesudahnya.
const CADANGAN_TERBARU: usize = 20;
const CADANGAN_HARIAN: usize = 30;

pub struct Store {
    pub paths: Paths,
    pub pasangan: Pasangan,
    deck: Mutex<Arc<Deck>>,
    /// Pesan sekali tampil, mis. papan dipulihkan dari cadangan.
    pemberitahuan: Mutex<Option<String>>,
}

impl Store {
    pub fn open(paths: Paths) -> Arc<Self> {
        let (deck, pesan) = muat(&paths);
        let pasangan = Pasangan::muat(&paths);
        Arc::new(Self {
            paths,
            pasangan,
            deck: Mutex::new(Arc::new(deck)),
            pemberitahuan: Mutex::new(pesan),
        })
    }

    pub fn deck(&self) -> Arc<Deck> {
        self.deck.lock().unwrap().clone()
    }

    pub fn pemberitahuan(&self) -> Option<String> {
        self.pemberitahuan.lock().unwrap().clone()
    }

    pub fn tutup_pemberitahuan(&self) {
        *self.pemberitahuan.lock().unwrap() = None;
    }

    /// Ubah papan lalu simpan. `Err` berarti berkas gagal ditulis dan papan
    /// tidak berubah.
    pub fn ubah<T>(&self, kerja: impl FnOnce(&mut Deck) -> T) -> Result<T, String> {
        self.simpan(false, kerja)
    }

    /// Seperti `ubah`, tetapi isi lama selalu dicadangkan (impor, pulihkan).
    pub fn ubah_besar<T>(&self, kerja: impl FnOnce(&mut Deck) -> T) -> Result<T, String> {
        self.simpan(true, kerja)
    }

    fn simpan<T>(&self, paksa: bool, kerja: impl FnOnce(&mut Deck) -> T) -> Result<T, String> {
        let mut kunci = self.deck.lock().unwrap();
        let mut baru = (**kunci).clone();
        let rev = baru.rev;
        let hasil = kerja(&mut baru);
        normalisasi(&mut baru);
        baru.rev = rev + 1;
        tulis(&self.paths, &baru, paksa).map_err(|e| {
            crate::core::log::warn(&format!("papan gagal disimpan: {e}"));
            format!("Papan gagal disimpan ke disk: {e}")
        })?;
        *kunci = Arc::new(baru);
        Ok(hasil)
    }
}

fn muat(paths: &Paths) -> (Deck, Option<String>) {
    let berkas = paths.deck_berkas();
    let sebab = match fs::read_to_string(&berkas) {
        Ok(teks) => match baca_deck_teks(&teks) {
            Ok(d) => return (d, None),
            Err(e) => e,
        },
        Err(e) if e.kind() == ErrorKind::NotFound => {
            let sisa = cadangan_terbaca(paths);
            if let Some((nama, d)) = sisa {
                return (
                    d,
                    Some(format!(
                        "deck.json tidak ada, jadi papan dipulihkan dari cadangan {nama}."
                    )),
                );
            }
            let mut d = super::contoh::contoh();
            normalisasi(&mut d);
            if let Err(e) = tulis(paths, &d, false) {
                crate::core::log::warn(&format!("gagal menulis papan contoh: {e}"));
            }
            return (d, None);
        }
        Err(e) => e.to_string(),
    };

    /* Berkas lama disisihkan, tidak pernah ditimpa. */
    crate::core::log::warn(&format!("deck.json rusak: {sebab}"));
    let nama_rusak = format!("deck-rusak-{}.json", crate::core::waktu::cap());
    let disisihkan = fs::rename(&berkas, paths.data.join(&nama_rusak)).is_ok();
    let ekor = if disisihkan {
        format!(" Berkas aslinya disimpan sebagai {nama_rusak}.")
    } else {
        String::new()
    };
    match cadangan_terbaca(paths) {
        Some((nama, d)) => {
            let _ = tulis(paths, &d, false);
            (
                d,
                Some(format!(
                    "deck.json rusak, jadi papan dipulihkan dari cadangan {nama}.{ekor}"
                )),
            )
        }
        None => {
            let mut d = super::contoh::contoh();
            normalisasi(&mut d);
            let _ = tulis(paths, &d, false);
            (
                d,
                Some(format!(
                    "deck.json rusak dan belum ada cadangan, jadi papan contoh dibuka.{ekor}"
                )),
            )
        }
    }
}

fn cadangan_terbaca(paths: &Paths) -> Option<(String, Deck)> {
    daftar_cadangan(paths).into_iter().find_map(|(nama, _)| {
        let teks = fs::read_to_string(paths.cadangan().join(&nama)).ok()?;
        Some((nama, baca_deck_teks(&teks).ok()?))
    })
}

/// Nama cadangan, terbaru lebih dulu, beserta waktu ubahnya.
pub fn daftar_cadangan(paths: &Paths) -> Vec<(String, SystemTime)> {
    let mut isi: Vec<_> = fs::read_dir(paths.cadangan())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let nama = e.file_name().to_string_lossy().to_string();
            if !nama.starts_with("deck-") || !nama.ends_with(".json") {
                return None;
            }
            let waktu = e.metadata().ok()?.modified().ok()?;
            Some((nama, waktu))
        })
        .collect();
    isi.sort_by(|a, b| b.0.cmp(&a.0));
    isi
}

/// Tulis berkas lewat nama sementara supaya mati listrik tidak meninggalkan
/// berkas setengah jadi.
pub fn tulis_aman(tujuan: &Path, isi: &[u8]) -> std::io::Result<()> {
    if let Some(induk) = tujuan.parent() {
        fs::create_dir_all(induk)?;
    }
    let sementara = tujuan.with_extension("tmp");
    {
        let mut f = fs::File::create(&sementara)?;
        f.write_all(isi)?;
        f.sync_all()?;
    }
    fs::rename(&sementara, tujuan)
}

fn tulis(paths: &Paths, deck: &Deck, paksa: bool) -> std::io::Result<()> {
    cadangkan(paths, paksa);
    let teks = serde_json::to_string_pretty(deck)?;
    tulis_aman(&paths.deck_berkas(), teks.as_bytes())
}

fn cadangkan(paths: &Paths, paksa: bool) {
    let Ok(lama) = fs::read_to_string(paths.deck_berkas()) else {
        return;
    };
    let ada = daftar_cadangan(paths);
    if let (false, Some((_, waktu))) = (paksa, ada.first()) {
        let umur = SystemTime::now().duration_since(*waktu).unwrap_or_default();
        if umur < JEDA_CADANGAN {
            return;
        }
    }
    let nama = format!("deck-{}.json", crate::core::waktu::cap());
    if let Err(e) = tulis_aman(&paths.cadangan().join(nama), lama.as_bytes()) {
        crate::core::log::warn(&format!("cadangan gagal ditulis: {e}"));
        return;
    }
    let nama: Vec<String> = daftar_cadangan(paths).into_iter().map(|(n, _)| n).collect();
    for lama in yang_dibuang(&nama) {
        let _ = fs::remove_file(paths.cadangan().join(lama));
    }
}

/// Dari daftar terbaru-dulu: simpan 20 pertama, lalu satu per tanggal.
fn yang_dibuang(nama: &[String]) -> Vec<String> {
    let mut hari_disimpan: Vec<&str> = Vec::new();
    let mut buang = Vec::new();
    for n in nama.iter().skip(CADANGAN_TERBARU) {
        let hari = n.get(5..13).unwrap_or("");
        if hari_disimpan.contains(&hari) || hari_disimpan.len() >= CADANGAN_HARIAN {
            buang.push(n.clone());
        } else {
            hari_disimpan.push(hari);
        }
    }
    buang
}

/// Kode pasangan 8 digit heksadesimal dari `secret.json`.
pub fn muat_kode(paths: &Paths) -> String {
    let lama = fs::read_to_string(paths.rahasia_berkas())
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|d| d.get("token")?.as_str().map(|t| t.trim().to_lowercase()))
        .filter(|t| t.len() >= 8 && t.chars().all(|c| c.is_ascii_hexdigit()));
    if let Some(t) = lama {
        return t;
    }
    let baru = uuid::Uuid::new_v4().simple().to_string()[..8].to_string();
    simpan_kode(paths, &baru);
    baru
}

pub fn simpan_kode(paths: &Paths, kode: &str) {
    let isi = serde_json::to_string_pretty(&json!({ "token": kode })).unwrap_or_default();
    if let Err(e) = tulis_aman(&paths.rahasia_berkas(), isi.as_bytes()) {
        crate::core::log::warn(&format!("kode pasangan gagal disimpan: {e}"));
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn cadangan_harian_bertahan() {
        let mut nama: Vec<String> = (0..25)
            .rev()
            .map(|i| format!("deck-20261226-10{i:02}00-000.json"))
            .collect();
        nama.push("deck-20261225-100000-000.json".into());
        nama.push("deck-20261225-090000-000.json".into());
        nama.push("deck-20261201-090000-000.json".into());
        let buang = yang_dibuang(&nama);
        assert!(!buang.contains(&"deck-20261225-100000-000.json".to_string()));
        assert!(buang.contains(&"deck-20261225-090000-000.json".to_string()));
        assert!(!buang.contains(&"deck-20261201-090000-000.json".to_string()));
        assert_eq!(buang.len(), 5);
    }
}
