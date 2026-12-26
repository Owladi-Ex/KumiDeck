//! Penggerak aksi. Setiap cabang mengerjakan sesuatu atau menjelaskan kenapa
//! tidak bisa.

pub mod audio;
pub mod depan;
pub mod http;
pub mod keys;
pub mod kondisi;
pub mod perangkat;
pub mod proses;

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use serde_json::{json, Value};

use crate::data::models::{Aksi, Langkah, SuaraItem};

/// Aksi boleh bersarang sedalam ini; lebih dari itu hampir pasti salah susun.
const MAKS_DALAM: usize = 6;

/// Naik setiap kali pengguna menekan Hentikan. Urutan yang mulai sebelum
/// kenaikan itu berhenti; yang mulai sesudahnya tidak terpengaruh.
static GENERASI: AtomicU64 = AtomicU64::new(0);
static URUTAN_JALAN: AtomicUsize = AtomicUsize::new(0);

pub fn urutan_berjalan() -> usize {
    URUTAN_JALAN.load(Ordering::SeqCst)
}

/// `true` kalau ada urutan yang benar-benar sedang berjalan.
pub fn hentikan_urutan() -> bool {
    GENERASI.fetch_add(1, Ordering::SeqCst);
    urutan_berjalan() > 0
}

pub struct Konteks {
    pub halaman: Vec<String>,
    pub port: Vec<u16>,
    pub paths: crate::core::paths::Paths,
    pub suara: Vec<SuaraItem>,
    /// Pilihan perangkat dari Setelan; kosong berarti otomatis.
    pub perangkat_volume: String,
    pub perangkat_suara: String,
    generasi: u64,
}

impl Konteks {
    pub fn baru(app: &crate::server::state::App) -> Self {
        let deck = app.store.deck();
        Self {
            halaman: deck.pages.iter().map(|h| h.id.clone()).collect(),
            port: vec![app.port, app.https_port],
            paths: app.paths.clone(),
            suara: deck.soundboard.clone(),
            perangkat_volume: deck.settings.perangkat_volume.clone(),
            perangkat_suara: deck.settings.perangkat_suara.clone(),
            generasi: GENERASI.load(Ordering::SeqCst),
        }
    }

    fn dibatalkan(&self) -> bool {
        GENERASI.load(Ordering::SeqCst) != self.generasi
    }

    /// Tidur yang bisa dihentikan. `false` berarti dibatalkan.
    fn tunggu(&self, ms: i64) -> bool {
        let mut sisa = ms.max(0) as u64;
        while sisa > 0 && !self.dibatalkan() {
            let potong = sisa.min(40);
            std::thread::sleep(Duration::from_millis(potong));
            sisa -= potong;
        }
        !self.dibatalkan()
    }
}

#[derive(Debug, Default)]
pub struct Hasil {
    pub ok: bool,
    pub pesan: String,
    /// Id halaman tujuan, kalau aksinya berpindah halaman.
    pub navigate: Option<String>,
    /// `{persen, mute}` sesudah volume diubah.
    pub volume: Option<Value>,
}

impl Hasil {
    fn ok(pesan: impl Into<String>) -> Self {
        Self {
            ok: true,
            pesan: pesan.into(),
            ..Self::default()
        }
    }

    fn gagal(pesan: impl Into<String>) -> Self {
        Self {
            pesan: pesan.into(),
            ..Self::default()
        }
    }

    fn dari(r: Result<(), String>, pesan: &str) -> Self {
        match r {
            Ok(()) => Self::ok(pesan),
            Err(e) => Self::gagal(e),
        }
    }
}

/// Jalankan aksi di thread pemblokir. Pemanggil sudah memastikan semua skrip
/// di dalamnya diizinkan; pemeriksaan di sini adalah lapis kedua.
pub fn jalankan(aksi: &Aksi, ctx: &Konteks) -> Hasil {
    kerjakan(aksi, ctx, 0)
}

fn kerjakan(aksi: &Aksi, ctx: &Konteks, dalam: usize) -> Hasil {
    if dalam > MAKS_DALAM {
        return Hasil::gagal("Aksi bersarang terlalu dalam.");
    }
    let isi = |v: &Option<String>| v.clone().unwrap_or_default();
    match aksi.tipe.as_str() {
        "kosong" | "" => Hasil::ok("Tombol ini belum punya aksi."),
        "hotkey" => {
            depan::fokuskan();
            Hasil::dari(
                keys::hotkey(&isi(&aksi.combo)),
                &format!("{} ditekan.", isi(&aksi.combo)),
            )
        }
        "teks" => {
            depan::fokuskan();
            Hasil::dari(keys::ketik(&isi(&aksi.text)), "Teks diketik.")
        }
        "buka" => Hasil::dari(
            proses::buka(&isi(&aksi.target), aksi.args.as_deref()),
            "Dibuka.",
        ),
        "skrip" => {
            if !aksi.izin {
                return Hasil::gagal("Skrip ini belum diizinkan di komputer.");
            }
            Hasil::dari(
                proses::jalankan_skrip(&isi(&aksi.target), aksi.args.as_deref()),
                "Skrip dijalankan.",
            )
        }
        "media" => Hasil::dari(
            keys::tombol_media(aksi.cmd.as_deref().unwrap_or("playpause")),
            "Perintah media dikirim.",
        ),
        "jendela" => Hasil::dari(
            proses::jendela(aksi.cmd.as_deref().unwrap_or("minimize")),
            "Jendela diatur.",
        ),
        "daya" => {
            let cmd = aksi.cmd.as_deref().unwrap_or("kunci");
            let pesan = match cmd {
                "restart" => "Komputer dimulai ulang dalam 5 detik.",
                "matikan" => "Komputer dimatikan dalam 5 detik.",
                "batal" => "Dibatalkan.",
                _ => "Perintah daya dikirim.",
            };
            Hasil::dari(proses::daya(cmd), pesan)
        }
        "volume" => match audio::atur(
            aksi.mode.as_deref().unwrap_or("naik"),
            aksi.nilai,
            &ctx.perangkat_volume,
        ) {
            Ok(Some((persen, mute))) => Hasil {
                volume: Some(json!({ "persen": persen, "mute": mute })),
                ..Hasil::ok(if mute {
                    "Suara dibisukan.".into()
                } else {
                    format!("Volume {persen}%.")
                })
            },
            Ok(None) => Hasil::ok("Volume diubah."),
            Err(e) => Hasil::gagal(e),
        },
        "mic" => match audio::mikrofon(aksi.mode.as_deref().unwrap_or("togel")) {
            Ok(senyap) => Hasil::ok(if senyap {
                "Semua mikrofon dimatikan."
            } else {
                "Mikrofon dinyalakan."
            }),
            Err(e) => Hasil::gagal(e),
        },
        "halaman" => {
            let id = isi(&aksi.page_id);
            if ctx.halaman.contains(&id) {
                Hasil {
                    navigate: Some(id),
                    ..Hasil::ok("Pindah halaman.")
                }
            } else {
                Hasil::gagal("Halaman tujuan sudah tidak ada.")
            }
        }
        "urutan" => urutan(aksi.steps.as_deref().unwrap_or(&[]), ctx, dalam),
        "kondisional" => {
            let syarat = aksi.syarat.clone().unwrap_or_default();
            let cocok =
                depan::info().is_some_and(|j| depan::cocok(&j, &syarat.proses, &syarat.jendela));
            let cabang = if cocok {
                aksi.aktif.as_deref()
            } else {
                aksi.tidak_aktif.as_deref()
            };
            match cabang {
                Some(a) => kerjakan(a, ctx, dalam + 1),
                None => Hasil::ok("Tidak ada aksi untuk keadaan ini."),
            }
        }
        "tunggu" => {
            let ms = aksi.nilai.unwrap_or(500).clamp(0, 60_000);
            if ctx.tunggu(ms) {
                Hasil::ok(format!("Menunggu {ms} ms."))
            } else {
                Hasil::gagal("Dihentikan.")
            }
        }
        "http" => match http::kirim(aksi, &ctx.port) {
            Ok(p) => Hasil::ok(p),
            Err(e) => Hasil::gagal(e),
        },
        "suara" => suara(&isi(&aksi.sound_id), ctx),
        lain => Hasil::gagal(format!("Aksi \"{lain}\" tidak dikenal versi ini.")),
    }
}

fn suara(id: &str, ctx: &Konteks) -> Hasil {
    let Some(item) = ctx.suara.iter().find(|s| s.id == id) else {
        return Hasil::gagal("Suara ini sudah tidak ada di soundboard.");
    };
    let Ok(h) = tokio::runtime::Handle::try_current() else {
        return Hasil::gagal("Pemutar suara belum siap.");
    };
    /* Pemutaran bisa perlu mengunduh tautan, yang berjalan di runtime Tokio. */
    match h.block_on(crate::soundboard::mainkan(
        ctx.paths.clone(),
        &item.sumber,
        item.volume,
        &ctx.perangkat_suara,
    )) {
        Ok(()) => Hasil::ok(format!("Memutar {}.", item.name)),
        Err(e) => Hasil::gagal(e),
    }
}

struct Penanda;
impl Penanda {
    fn baru() -> Self {
        URUTAN_JALAN.fetch_add(1, Ordering::SeqCst);
        Self
    }
}
impl Drop for Penanda {
    fn drop(&mut self) {
        URUTAN_JALAN.fetch_sub(1, Ordering::SeqCst);
    }
}

fn urutan(langkah: &[Langkah], ctx: &Konteks, dalam: usize) -> Hasil {
    if langkah.is_empty() {
        return Hasil::gagal("Urutan ini belum punya langkah.");
    }
    let _jalan = Penanda::baru();
    let mut akhir = Hasil::ok(format!("{} langkah selesai.", langkah.len()));
    for (i, l) in langkah.iter().enumerate() {
        if !ctx.tunggu(l.delay.clamp(0, 60_000)) {
            return Hasil::gagal(format!("Dihentikan sebelum langkah {}.", i + 1));
        }
        let h = kerjakan(&l.action, ctx, dalam + 1);
        if !h.ok {
            return Hasil::gagal(format!("Berhenti di langkah {}: {}", i + 1, h.pesan));
        }
        akhir.navigate = h.navigate.or(akhir.navigate);
        akhir.volume = h.volume.or(akhir.volume);
    }
    akhir
}

#[cfg(test)]
mod uji {
    use super::*;

    fn ctx() -> Konteks {
        Konteks {
            halaman: vec!["a".into()],
            port: vec![4173],
            paths: crate::core::paths::Paths::di(
                std::env::temp_dir().join(format!("kd-aksi-{}", uuid::Uuid::new_v4())),
            ),
            suara: Vec::new(),
            perangkat_volume: String::new(),
            perangkat_suara: String::new(),
            generasi: GENERASI.load(Ordering::SeqCst),
        }
    }

    fn aksi(v: Value) -> Aksi {
        crate::data::models::baca_aksi(v).unwrap()
    }

    #[test]
    fn skrip_tanpa_izin_di_dalam_urutan_ditolak() {
        let a = aksi(
            json!({"type":"urutan","steps":[{"delay":0,"action":{"type":"skrip","target":"C:\\x.bat"}}]}),
        );
        assert_eq!(a.skrip_belum_diizinkan().len(), 1);
        let h = jalankan(&a, &ctx());
        assert!(!h.ok && h.pesan.contains("belum diizinkan"), "{h:?}");
    }

    #[test]
    fn bersarang_terlalu_dalam_ditolak() {
        let mut v = json!({"type":"kosong"});
        for _ in 0..10 {
            v = json!({"type":"urutan","steps":[{"action":v}]});
        }
        assert!(!jalankan(&aksi(v), &ctx()).ok);
    }

    #[test]
    fn pindah_halaman() {
        let c = ctx();
        let h = jalankan(&aksi(json!({"type":"halaman","pageId":"a"})), &c);
        assert_eq!(h.navigate.as_deref(), Some("a"));
        assert!(!jalankan(&aksi(json!({"type":"halaman","pageId":"z"})), &c).ok);
    }

    #[test]
    fn urutan_bisa_dihentikan() {
        let c = ctx();
        let a = aksi(json!({"type":"urutan","steps":[
            {"delay":0,"action":{"type":"tunggu","nilai":"20000"}},
            {"delay":0,"action":{"type":"kosong"}}]}));
        let mulai = std::time::Instant::now();
        let t = std::thread::spawn(move || jalankan(&a, &c));
        while urutan_berjalan() == 0 {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(hentikan_urutan());
        assert!(!t.join().unwrap().ok);
        assert!(mulai.elapsed() < Duration::from_secs(3));
    }
}
