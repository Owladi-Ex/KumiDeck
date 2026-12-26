//! Keadaan bersama: papan, hub peristiwa, aktivitas, dan sampel monitor.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use serde_json::{json, Value};
use tokio::sync::broadcast;

use crate::actions::Hasil;
use crate::core::paths::Paths;
use crate::data::models::{Deck, Tombol};
use crate::data::store::Store;
use crate::monitor::metrics::Monitor;

pub const VERSI: &str = env!("CARGO_PKG_VERSION");

/// Satu peristiwa SSE. `lan` diisi kalau ponsel mendapat isi yang berbeda.
#[derive(Clone, Debug)]
pub struct Pesan {
    pub nama: &'static str,
    pub data: Arc<str>,
    pub lan: Option<Arc<str>>,
}

pub struct Hub {
    tx: broadcast::Sender<Pesan>,
}

fn teks<T: Serialize>(data: &T) -> Arc<str> {
    serde_json::to_string(data)
        .unwrap_or_else(|_| "null".into())
        .into()
}

impl Hub {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(256);
        Self { tx }
    }

    pub fn siar<T: Serialize>(&self, nama: &'static str, data: &T) {
        self.siar_dua(nama, data, None::<&T>);
    }

    pub fn siar_dua<T: Serialize, U: Serialize>(
        &self,
        nama: &'static str,
        data: &T,
        lan: Option<&U>,
    ) {
        if self.tx.receiver_count() == 0 {
            return;
        }
        let _ = self.tx.send(Pesan {
            nama,
            data: teks(data),
            lan: lan.map(teks),
        });
    }

    pub fn langgan(&self) -> broadcast::Receiver<Pesan> {
        self.tx.subscribe()
    }

    pub fn jumlah(&self) -> usize {
        self.tx.receiver_count()
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Aktivitas {
    pub id: String,
    pub time: i64,
    pub page_id: String,
    pub key_id: String,
    pub label: String,
    pub icon: String,
    pub ok: bool,
    pub message: String,
    /// Nama ponsel, atau kosong kalau ditekan di komputer ini.
    pub perangkat: String,
    pub durasi: i64,
}

pub struct App {
    pub store: Arc<Store>,
    pub paths: Paths,
    pub hub: Hub,
    pub port: u16,
    /// 0 berarti HTTPS tidak menyala.
    pub https_port: u16,
    /// Boleh menyentuh registry dan jendela. `false` saat diuji.
    pub sistem: bool,
    pub monitor: Mutex<Monitor>,
    pub aktivitas: Mutex<VecDeque<Aktivitas>>,
    /// Kegagalan kode/kunci per alamat IP: (jumlah, awal hitungan ms).
    gagal: Mutex<HashMap<String, (u32, i64)>>,
    /// Sinyal terakhir dari pemantau: jendela depan, volume, mikrofon.
    pub sinyal: Mutex<Value>,
    /// Alasan pintasan global tidak terpasang, kosong kalau beres.
    pub pintasan_galat: Mutex<String>,
}

const MAKS_GAGAL: u32 = 10;
const MAKS_AKTIVITAS: usize = 100;

impl App {
    pub fn new(store: Arc<Store>, port: u16, https_port: u16, sistem: bool) -> Arc<Self> {
        Arc::new(Self {
            paths: store.paths.clone(),
            store,
            hub: Hub::new(),
            port,
            https_port,
            sistem,
            monitor: Mutex::new(Monitor::default()),
            aktivitas: Mutex::new(VecDeque::new()),
            gagal: Mutex::new(HashMap::new()),
            sinyal: Mutex::new(json!({ "menyala": [] })),
            pintasan_galat: Mutex::new(String::new()),
        })
    }

    pub fn server_json(&self) -> Value {
        let lan = lan_ip();
        let https = self.https_port > 0;
        json!({
            "name": "KumiDeck",
            "komputer": nama_komputer(),
            "versi": VERSI,
            "port": self.port,
            "httpsPort": self.https_port,
            "https": https,
            "lan": lan,
            "lanUrl": format!("http://{lan}:{}/remote", self.port),
            "lanUrlHttps": if https {
                format!("https://{lan}:{}/remote", self.https_port)
            } else {
                String::new()
            },
            "connected": self.hub.jumlah(),
            "pintasanGalat": *self.pintasan_galat.lock().unwrap(),
        })
    }

    /// Keadaan lengkap. Ponsel mendapat papan yang sudah diringkas.
    pub fn state(&self, lan: bool) -> Value {
        let deck = self.store.deck();
        let mut v = json!({
            "live": { "now": now_ms(), "media": crate::media::info() },
            "sinyal": *self.sinyal.lock().unwrap(),
            "monitor": *self.monitor.lock().unwrap(),
            "server": self.server_json(),
        });
        if lan {
            v["deck"] = json!(deck.untuk_remote());
        } else {
            v["deck"] = json!(*deck);
            v["devices"] = self.store.pasangan.json();
            v["activity"] = json!(*self.aktivitas.lock().unwrap());
            v["pemberitahuan"] = json!(self.store.pemberitahuan());
        }
        v
    }

    pub fn siar_state(&self) {
        if self.hub.jumlah() > 0 {
            self.hub
                .siar_dua("sync", &self.state(false), Some(&self.state(true)));
        }
    }

    pub fn siar_perangkat(&self) {
        self.hub.siar_dua(
            "devices",
            &json!({ "devices": self.store.pasangan.json() }),
            Some(&json!({})),
        );
    }

    /// Catat hasil tekan dan kabari semua layar.
    pub fn catat_tekan(
        &self,
        halaman: &str,
        tombol: &Tombol,
        perangkat: String,
        hasil: &Hasil,
        durasi: i64,
    ) {
        let entri = Aktivitas {
            id: crate::data::sah::id_baru("a"),
            time: now_ms(),
            page_id: halaman.into(),
            key_id: tombol.id.clone(),
            label: tombol.label.clone(),
            icon: tombol.icon.clone(),
            ok: hasil.ok,
            message: hasil.pesan.clone(),
            perangkat,
            durasi,
        };
        {
            let mut a = self.aktivitas.lock().unwrap();
            a.push_front(entri.clone());
            a.truncate(MAKS_AKTIVITAS);
        }
        self.hub.siar_dua(
            "press",
            &entri,
            Some(&json!({ "pageId": entri.page_id, "keyId": entri.key_id, "ok": entri.ok })),
        );
    }

    /* ------------------------------------------------- pembatas percobaan --- */

    pub fn terlalu_sering(&self, ip: &str) -> bool {
        let mut g = self.gagal.lock().unwrap();
        let kini = now_ms();
        g.retain(|_, (_, awal)| kini - *awal < 60_000);
        g.get(ip).is_some_and(|(n, _)| *n >= MAKS_GAGAL)
    }

    pub fn catat_gagal(&self, ip: &str) {
        let mut g = self.gagal.lock().unwrap();
        g.entry(ip.into()).or_insert((0, now_ms())).0 += 1;
    }

    pub fn lupakan_gagal(&self, ip: &str) {
        self.gagal.lock().unwrap().remove(ip);
    }
}

/// Id tombol yang penandanya cocok dengan jendela depan.
pub fn tombol_menyala(deck: &Deck, j: Option<&crate::actions::depan::Jendela>) -> Vec<String> {
    fn kumpul(
        keys: &[Option<Tombol>],
        j: &crate::actions::depan::Jendela,
        keluar: &mut Vec<String>,
    ) {
        for k in keys.iter().flatten() {
            if let Some(p) = &k.tandai_aktif {
                if crate::actions::depan::cocok(j, &p.proses, &p.jendela) {
                    keluar.push(k.id.clone());
                }
            }
            kumpul(&k.keys, j, keluar);
        }
    }
    let mut keluar = Vec::new();
    if let Some(j) = j {
        for h in &deck.pages {
            kumpul(&h.keys, j, &mut keluar);
        }
    }
    keluar
}

pub fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn nama_komputer() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_default()
}

/// Alamat LAN dibaca ulang setiap kali dibutuhkan: laptop sering pindah Wi-Fi.
/// Tidak ada paket yang benar-benar dikirim, hanya menanyakan rute.
pub fn lan_ip() -> String {
    std::net::UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| {
            s.connect("8.8.8.8:80")?;
            s.local_addr()
        })
        .map(|a| a.ip().to_string())
        .ok()
        .filter(|ip| ip != "0.0.0.0")
        .unwrap_or_else(|| "127.0.0.1".into())
}
