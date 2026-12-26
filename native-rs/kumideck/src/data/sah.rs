//! Batas dan isi bawaan supaya papan yang tersimpan selalu sah.

use std::collections::HashSet;

use super::models::{Deck, Halaman, Tombol};

pub const MAKS_KOLOM: i64 = 8;
pub const MAKS_BARIS: i64 = 6;
const MAKS_HALAMAN: usize = 24;

pub fn id_baru(awalan: &str) -> String {
    let acak = uuid::Uuid::new_v4().simple().to_string();
    format!("{awalan}_{}", &acak[..8])
}

/// `#rgb`, `#rrggbb`, atau kosong. Selain itu dibuang supaya papan impor tidak
/// bisa menyelipkan CSS.
fn warna_sah(teks: &mut String) {
    let t = teks.trim();
    let ok = matches!(t.len(), 4 | 7)
        && t.starts_with('#')
        && t[1..].chars().all(|c| c.is_ascii_hexdigit());
    *teks = if ok { t.to_string() } else { String::new() };
}

fn sah_tombol(t: &mut Tombol, terpakai: &mut HashSet<String>, kolom: i64, baris: i64) {
    /* Id menentukan aksi mana yang jalan, jadi harus unik di seluruh papan,
    termasuk anak folder. */
    if t.id.trim().is_empty() || !terpakai.insert(t.id.clone()) {
        t.id = id_baru("k");
        terpakai.insert(t.id.clone());
    }
    if t.icon.trim().is_empty() {
        t.icon = "i-grid".into();
    }
    if t.variant == "hijau" {
        t.variant = "lime".into();
    }
    if !matches!(
        t.variant.as_str(),
        "default" | "tint" | "accent" | "lime" | "dark"
    ) {
        t.variant = "default".into();
    }
    if let Some(w) = &mut t.warna {
        warna_sah(&mut w.bg);
        warna_sah(&mut w.fg);
    }
    if t.warna.as_ref().is_some_and(|w| w.bg.is_empty()) {
        t.warna = None;
    }
    if let Some(s) = &mut t.span {
        s.c = s.c.clamp(1, kolom);
        s.r = s.r.clamp(1, baris);
    }
    if t.span.as_ref().is_some_and(|s| s.c == 1 && s.r == 1) {
        t.span = None;
    }
    if t.kondisi
        .as_ref()
        .is_some_and(|k| k.jenis.trim().is_empty())
    {
        t.kondisi = None;
    }
    if t.tandai_aktif
        .as_ref()
        .is_some_and(|p| p.proses.trim().is_empty() && p.jendela.trim().is_empty())
    {
        t.tandai_aktif = None;
    }
    if t.folder {
        t.keys.resize((kolom * baris) as usize, None);
        for anak in t.keys.iter_mut().flatten() {
            sah_tombol(anak, terpakai, kolom, baris);
        }
    } else {
        t.keys.clear();
    }
}

pub fn normalisasi(deck: &mut Deck) {
    deck.version = deck.version.max(1);
    deck.rev = deck.rev.max(0);
    deck.profile.columns = deck.profile.columns.clamp(1, MAKS_KOLOM);
    deck.profile.rows = deck.profile.rows.clamp(1, MAKS_BARIS);
    let (kolom, baris) = (deck.profile.columns, deck.profile.rows);
    if deck.profile.name.trim().is_empty() {
        deck.profile.name = "Meja Kerja".into();
    }

    if deck.pages.is_empty() {
        deck.pages.push(Halaman::default());
    }
    deck.pages.truncate(MAKS_HALAMAN);

    let mut id_halaman = HashSet::new();
    let mut id_tombol = HashSet::new();
    for h in &mut deck.pages {
        if h.id.trim().is_empty() || !id_halaman.insert(h.id.clone()) {
            h.id = id_baru("h");
            id_halaman.insert(h.id.clone());
        }
        h.skala = h.skala.clamp(50, 160);
        warna_sah(&mut h.warna);
        h.keys.resize((kolom * baris) as usize, None);
        for t in h.keys.iter_mut().flatten() {
            sah_tombol(t, &mut id_tombol, kolom, baris);
        }
    }

    deck.soundboard.truncate(200);
    let mut id_suara = HashSet::new();
    for s in &mut deck.soundboard {
        s.volume = s.volume.clamp(0, 100);
        if s.id.trim().is_empty() || !id_suara.insert(s.id.clone()) {
            s.id = id_baru("s");
            id_suara.insert(s.id.clone());
        }
    }
    deck.otomatis.truncate(50);

    let s = &mut deck.settings;
    warna_sah(&mut s.aksen);
    warna_sah(&mut s.aksen2);
    if !matches!(s.tema.as_str(), "terang" | "gelap" | "sistem") {
        s.tema = "terang".into();
    }
    if !s.home.is_empty() && !id_halaman.contains(&s.home) {
        s.home.clear();
    }
}
