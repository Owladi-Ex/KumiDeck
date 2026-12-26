//! Ponsel yang dipasangkan. Setiap perangkat punya kunci sendiri di
//! `data/perangkat.json`, jadi mencabut satu ponsel tidak mengganggu yang lain.
//!
//! Kode pasangan 8 digit hanya dipakai sekali untuk menukar kunci itu.

use std::collections::HashMap;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::store::{muat_kode, simpan_kode, tulis_aman};
use crate::core::paths::Paths;
use crate::server::state::now_ms;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Perangkat {
    pub id: String,
    pub platform: String,
    pub name: String,
    pub token: String,
    pub last_seen: i64,
    pub dicabut: bool,
}

impl Default for Perangkat {
    fn default() -> Self {
        Self {
            id: String::new(),
            platform: "android".into(),
            name: "Perangkat".into(),
            token: String::new(),
            last_seen: 0,
            dicabut: false,
        }
    }
}

#[derive(Default)]
struct Isi {
    kode: String,
    daftar: Vec<Perangkat>,
    /// Jumlah sambungan peristiwa yang hidup per perangkat.
    sambungan: HashMap<String, usize>,
}

pub struct Pasangan {
    paths: Paths,
    isi: Mutex<Isi>,
}

/// Bandingkan tanpa berhenti di huruf pertama yang berbeda.
fn sama(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

pub fn rapikan_kode(teks: &str) -> String {
    teks.trim().to_lowercase().replace(['-', ' '], "")
}

impl Pasangan {
    pub fn muat(paths: &Paths) -> Self {
        let daftar = std::fs::read_to_string(paths.perangkat_berkas())
            .ok()
            .and_then(|t| serde_json::from_str::<Vec<Perangkat>>(&t).ok())
            .unwrap_or_default()
            .into_iter()
            .filter(|p| !p.id.trim().is_empty() && !p.token.is_empty() && !p.dicabut)
            .collect();
        Self {
            paths: paths.clone(),
            isi: Mutex::new(Isi {
                kode: muat_kode(paths),
                daftar,
                sambungan: HashMap::new(),
            }),
        }
    }

    fn simpan(&self, isi: &Isi) {
        let teks = serde_json::to_string_pretty(&isi.daftar).unwrap_or_default();
        if let Err(e) = tulis_aman(&self.paths.perangkat_berkas(), teks.as_bytes()) {
            crate::core::log::warn(&format!("daftar perangkat gagal disimpan: {e}"));
        }
    }

    pub fn kode(&self) -> String {
        self.isi.lock().unwrap().kode.clone()
    }

    /// `ABCD-EFGH`
    pub fn kode_tampil(&self) -> String {
        let k = self.kode().to_uppercase();
        match (k.get(..4), k.get(4..8)) {
            (Some(a), Some(b)) => format!("{a}-{b}"),
            _ => k,
        }
    }

    pub fn ganti_kode(&self) -> String {
        let mut isi = self.isi.lock().unwrap();
        isi.kode = uuid::Uuid::new_v4().simple().to_string()[..8].to_string();
        simpan_kode(&self.paths, &isi.kode);
        isi.kode.clone()
    }

    /// Tukar kode pasangan dengan kunci perangkat. `None` kalau kodenya salah.
    pub fn pasangkan(&self, kode: &str, id: &str, platform: &str, nama: &str) -> Option<String> {
        let mut isi = self.isi.lock().unwrap();
        if !sama(&rapikan_kode(kode), &isi.kode) {
            return None;
        }
        let token = uuid::Uuid::new_v4().simple().to_string();
        let id = if id.trim().is_empty() {
            super::sah::id_baru("p")
        } else {
            id.chars().take(64).collect()
        };
        isi.daftar.retain(|p| p.id != id);
        isi.daftar.push(Perangkat {
            id,
            platform: platform.chars().take(20).collect(),
            name: nama.chars().take(60).collect(),
            token: token.clone(),
            last_seen: now_ms(),
            dicabut: false,
        });
        self.simpan(&isi);
        Some(token)
    }

    /// Id perangkat pemilik kunci ini.
    pub fn kenali(&self, token: &str) -> Option<String> {
        if token.is_empty() {
            return None;
        }
        let mut isi = self.isi.lock().unwrap();
        let p = isi.daftar.iter_mut().find(|p| sama(&p.token, token))?;
        p.last_seen = now_ms();
        Some(p.id.clone())
    }

    pub fn nama(&self, id: &str) -> String {
        let isi = self.isi.lock().unwrap();
        isi.daftar
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.name.clone())
            .unwrap_or_default()
    }

    /// Cabut satu perangkat. Kode pasangan ikut diganti: perangkat itu pernah
    /// tahu kodenya dan bisa memasangkan diri lagi.
    pub fn cabut(&self, id: &str) -> bool {
        let ada = {
            let mut isi = self.isi.lock().unwrap();
            let n = isi.daftar.len();
            isi.daftar.retain(|p| p.id != id);
            let ada = isi.daftar.len() != n;
            if ada {
                self.simpan(&isi);
            }
            ada
        };
        if ada {
            self.ganti_kode();
        }
        ada
    }

    pub fn masih_sah(&self, id: &str) -> bool {
        self.isi.lock().unwrap().daftar.iter().any(|p| p.id == id)
    }

    pub fn sambung(&self, id: &str) {
        *self
            .isi
            .lock()
            .unwrap()
            .sambungan
            .entry(id.into())
            .or_insert(0) += 1;
    }

    pub fn putus(&self, id: &str) {
        let mut isi = self.isi.lock().unwrap();
        if let Some(n) = isi.sambungan.get_mut(id) {
            *n = n.saturating_sub(1);
            if *n == 0 {
                isi.sambungan.remove(id);
            }
        }
        if let Some(p) = isi.daftar.iter_mut().find(|p| p.id == id) {
            p.last_seen = now_ms();
        }
        self.simpan(&isi);
    }

    /// Daftar untuk UI, tanpa kunci.
    pub fn json(&self) -> Value {
        let isi = self.isi.lock().unwrap();
        let mut d: Vec<_> = isi.daftar.iter().collect();
        d.sort_by_key(|p| std::cmp::Reverse(p.last_seen));
        json!(d
            .iter()
            .map(|p| json!({
                "id": p.id,
                "platform": p.platform,
                "name": p.name,
                "lastSeen": p.last_seen,
                "terhubung": isi.sambungan.contains_key(&p.id),
            }))
            .collect::<Vec<_>>())
    }
}
