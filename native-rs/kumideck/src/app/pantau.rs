//! Satu thread yang mengikuti keadaan komputer: jendela depan, volume,
//! mikrofon, dan suara yang berbunyi. Layar hanya dikabari kalau ada yang
//! berubah. Profil otomatis memakai data yang sama.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};

use crate::actions::{self, audio, depan};
use crate::data::models::Deck;
use crate::server::state::{tombol_menyala, App};

const JEDA: Duration = Duration::from_millis(300);
/// Volume dan mikrofon dibaca setiap sekian putaran; COM lebih mahal.
const PUTARAN_AUDIO: u32 = 3;

pub fn mulai(app: Arc<App>) {
    let _ = std::thread::Builder::new()
        .name("pantau".into())
        .spawn(move || pantau(&app));
}

fn pantau(app: &App) {
    let mut halaman_terakhir = String::new();
    let (mut volume, mut mic) = (Value::Null, Value::Null);
    let mut putaran = 0u32;
    loop {
        depan::catat();
        let deck = app.store.deck();
        let jendela = depan::info();

        if app.hub.jumlah() > 0 {
            if putaran.is_multiple_of(PUTARAN_AUDIO) {
                volume = audio::baca(&deck.settings.perangkat_volume)
                    .map(|(p, m)| json!({ "persen": p, "mute": m }))
                    .unwrap_or(Value::Null);
                mic = json!(audio::mikrofon_senyap());
            }
            let suara = crate::soundboard::sedang_main().and_then(|s| {
                deck.soundboard
                    .iter()
                    .find(|x| x.sumber == s)
                    .map(|x| x.id.clone())
            });
            let baru = json!({
                "menyala": tombol_menyala(&deck, jendela.as_ref()),
                "volume": volume,
                "micSenyap": mic,
                "suara": suara,
                "urutan": actions::urutan_berjalan(),
            });
            let berubah = {
                let mut lama = app.sinyal.lock().unwrap();
                let beda = *lama != baru;
                if beda {
                    *lama = baru.clone();
                }
                beda
            };
            if berubah {
                app.hub.siar("sinyal", &baru);
            }
        }

        if let Some(j) = &jendela {
            profil(app, &deck, j, &mut halaman_terakhir);
        }
        putaran = putaran.wrapping_add(1);
        std::thread::sleep(JEDA);
    }
}

/// Halaman tujuan aturan pertama yang cocok.
fn cari_aturan<'a>(deck: &'a Deck, j: &depan::Jendela) -> Option<&'a str> {
    if !deck.settings.auto_profile {
        return None;
    }
    deck.otomatis
        .iter()
        .filter(|r| r.aktif && !(r.proses.trim().is_empty() && r.jendela.trim().is_empty()))
        .find(|r| depan::cocok(j, &r.proses, &r.jendela))
        .map(|r| r.page_id.as_str())
        .filter(|id| deck.pages.iter().any(|p| p.id == *id))
}

fn profil(app: &App, deck: &Deck, j: &depan::Jendela, terakhir: &mut String) {
    /* Aplikasi tanpa aturan mengosongkan ingatan, jadi kembali ke aplikasi
    yang punya aturan akan memindahkan halaman lagi. */
    let tuju = cari_aturan(deck, j).unwrap_or("");
    if tuju == terakhir {
        return;
    }
    *terakhir = tuju.to_string();
    if !tuju.is_empty() {
        app.hub
            .siar("profil", &json!({ "pageId": tuju, "alasan": j.proses }));
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn aturan_profil() {
        let d = crate::data::models::baca_deck(json!({
            "pages": [{"id":"a","name":"A"},{"id":"b","name":"B"}],
            "otomatis": [
                {"proses":"","jendela":"","pageId":"a","aktif":true},
                {"proses":"code","jendela":"","pageId":"hilang","aktif":false},
                {"proses":"code","jendela":"","pageId":"b","aktif":true}
            ],
            "settings": {"autoProfil": true}
        }))
        .unwrap();
        let j = |p: &str| depan::Jendela {
            proses: p.into(),
            judul: String::new(),
        };
        assert_eq!(cari_aturan(&d, &j("Code.exe")), Some("b"));
        assert_eq!(cari_aturan(&d, &j("chrome.exe")), None);
    }
}
