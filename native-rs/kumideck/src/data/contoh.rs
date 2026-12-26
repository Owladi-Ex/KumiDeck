//! Papan contoh untuk pemasangan baru.

use super::models::{Aksi, Deck, Halaman, Langkah, Profil, Setelan, Tombol, Widget};

fn tombol(id: &str, label: &str, icon: &str, aksi: Aksi, variant: &str) -> Option<Tombol> {
    Some(Tombol {
        id: id.into(),
        label: label.into(),
        icon: icon.into(),
        variant: variant.into(),
        action: aksi,
        ..Tombol::default()
    })
}

fn widget(id: &str, label: &str, icon: &str, tipe: &str) -> Option<Tombol> {
    Some(Tombol {
        id: id.into(),
        label: label.into(),
        icon: icon.into(),
        variant: "dark".into(),
        widget: Some(Widget { tipe: tipe.into() }),
        action: Aksi::kosong(),
        ..Tombol::default()
    })
}

fn halaman_ke(id: &str) -> Aksi {
    Aksi {
        tipe: "halaman".into(),
        page_id: Some(id.into()),
        ..Aksi::kosong()
    }
}

fn buka(target: &str) -> Aksi {
    Aksi {
        tipe: "buka".into(),
        target: Some(target.into()),
        ..Aksi::kosong()
    }
}

fn media(cmd: &str) -> Aksi {
    Aksi {
        tipe: "media".into(),
        cmd: Some(cmd.into()),
        ..Aksi::kosong()
    }
}

fn hotkey(combo: &str) -> Aksi {
    Aksi {
        tipe: "hotkey".into(),
        combo: Some(combo.into()),
        ..Aksi::kosong()
    }
}

fn daya(cmd: &str) -> Aksi {
    Aksi {
        tipe: "daya".into(),
        cmd: Some(cmd.into()),
        ..Aksi::kosong()
    }
}

fn halaman(id: &str, nama: &str, keys: Vec<Option<Tombol>>) -> Halaman {
    Halaman {
        id: id.into(),
        name: nama.into(),
        keys,
        ..Halaman::default()
    }
}

/// Papan bawaan: 5 x 3, tiga halaman.
pub fn contoh() -> Deck {
    let mut utama = vec![
        tombol("k1", "Putar / Jeda", "i-play", media("playpause"), "accent"),
        tombol(
            "k2",
            "Lagu Berikut",
            "i-arrow-right",
            media("next"),
            "default",
        ),
        tombol("k3", "Volume Naik", "i-volume", media("volup"), "default"),
        tombol(
            "k4",
            "Volume Turun",
            "i-volume-off",
            media("voldown"),
            "default",
        ),
        tombol("k5", "Senyapkan", "i-volume-off", media("mute"), "default"),
        tombol(
            "k6",
            "Tangkapan Layar",
            "i-image",
            hotkey("win+shift+s"),
            "default",
        ),
        tombol(
            "k7",
            "Buka Peramban",
            "i-globe",
            buka("https://www.google.com"),
            "tint",
        ),
        tombol(
            "k8",
            "Unduhan",
            "i-download",
            buka("%USERPROFILE%\\Downloads"),
            "default",
        ),
        tombol("k9", "Kalkulator", "i-plus", buka("calc"), "default"),
        tombol("k10", "Kunci Layar", "i-lock", daya("kunci"), "default"),
        tombol(
            "k11",
            "Aplikasi",
            "i-grid",
            halaman_ke("p_aplikasi"),
            "dark",
        ),
        tombol("k12", "Web", "i-link", halaman_ke("p_web"), "dark"),
        tombol(
            "k13",
            "Catatan Cepat",
            "i-pencil",
            buka("notepad"),
            "default",
        ),
        widget("k14", "Sekarang", "i-clock", "jam"),
        widget("k15", "Sedang Diputar", "i-play", "media"),
    ];
    utama.resize(15, None);

    let aplikasi = vec![
        tombol("a1", "Explorer", "i-folder", buka("explorer"), "tint"),
        tombol("a2", "Terminal", "i-code", buka("wt"), "default"),
        tombol("a3", "VS Code", "i-file", buka("code"), "default"),
        tombol("a4", "Paint", "i-image", buka("mspaint"), "default"),
        tombol(
            "a5",
            "Task Manager",
            "i-database",
            hotkey("ctrl+shift+esc"),
            "default",
        ),
        tombol("a6", "Salin", "i-copy", hotkey("ctrl+c"), "default"),
        tombol("a7", "Tempel", "i-upload", hotkey("ctrl+v"), "default"),
        tombol(
            "a8",
            "Kembali",
            "i-arrow-left",
            halaman_ke("p_utama"),
            "dark",
        ),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ];

    let fokus = Aksi {
        tipe: "urutan".into(),
        steps: Some(vec![
            Langkah {
                delay: 300,
                action: buka("code"),
            },
            Langkah {
                delay: 900,
                action: buka("https://github.com"),
            },
        ]),
        ..Aksi::kosong()
    };
    let web = vec![
        tombol(
            "w1",
            "YouTube",
            "i-play",
            buka("https://www.youtube.com"),
            "default",
        ),
        tombol(
            "w2",
            "GitHub",
            "i-code",
            buka("https://github.com"),
            "default",
        ),
        tombol(
            "w3",
            "WhatsApp",
            "i-mail",
            buka("https://web.whatsapp.com"),
            "default",
        ),
        tombol(
            "w4",
            "Spotify",
            "i-volume",
            buka("https://open.spotify.com"),
            "default",
        ),
        tombol("w5", "Fokus Kerja", "i-bolt", fokus, "lime"),
        tombol(
            "w6",
            "Kembali",
            "i-arrow-left",
            halaman_ke("p_utama"),
            "dark",
        ),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ];

    Deck {
        version: 1,
        profile: Profil {
            name: "Meja Kerja".into(),
            columns: 5,
            rows: 3,
        },
        pages: vec![
            halaman("p_utama", "Utama", utama),
            halaman("p_aplikasi", "Aplikasi", aplikasi),
            halaman("p_web", "Web", web),
        ],
        settings: Setelan {
            sound: true,
            home: "p_utama".into(),
            ..Setelan::default()
        },
        ..Deck::default()
    }
}
