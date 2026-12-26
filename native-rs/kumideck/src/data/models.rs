//! Bentuk data papan (deck.json).
//! Nama bidang JSON dipertahankan sejak 2.3.0 supaya papan lama terbaca apa adanya.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deck {
    #[serde(default = "satu")]
    pub version: i64,
    /// Naik satu setiap kali papan disimpan. Dipakai UI untuk tahu apakah
    /// salinannya sudah ketinggalan.
    #[serde(default)]
    pub rev: i64,
    #[serde(default)]
    pub profile: Profil,
    #[serde(default)]
    pub pages: Vec<Halaman>,
    #[serde(default)]
    pub otomatis: Vec<AturanOtomatis>,
    #[serde(default)]
    pub soundboard: Vec<SuaraItem>,
    #[serde(default)]
    pub settings: Setelan,
}

fn satu() -> i64 {
    1
}

impl Default for Deck {
    fn default() -> Self {
        Self {
            version: 1,
            rev: 0,
            profile: Profil::default(),
            pages: vec![Halaman::default()],
            otomatis: Vec::new(),
            soundboard: Vec::new(),
            settings: Setelan::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profil {
    #[serde(default = "meja")]
    pub name: String,
    #[serde(default = "lima")]
    pub columns: i64,
    #[serde(default = "tiga")]
    pub rows: i64,
}

fn meja() -> String {
    "Meja Kerja".into()
}
fn lima() -> i64 {
    5
}
fn tiga() -> i64 {
    3
}

impl Default for Profil {
    fn default() -> Self {
        Self {
            name: meja(),
            columns: 5,
            rows: 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Halaman {
    #[serde(default)]
    pub id: String,
    #[serde(default = "halaman")]
    pub name: String,
    #[serde(default = "seratus")]
    pub skala: i64,
    #[serde(default)]
    pub warna: String,
    #[serde(default)]
    pub keys: Vec<Option<Tombol>>,
}

fn halaman() -> String {
    "Halaman".into()
}
fn seratus() -> i64 {
    100
}

impl Default for Halaman {
    fn default() -> Self {
        Self {
            id: "h1".into(),
            name: halaman(),
            skala: 100,
            warna: String::new(),
            keys: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tombol {
    #[serde(default)]
    pub id: String,
    #[serde(default = "tombol")]
    pub label: String,
    #[serde(default = "grid")]
    pub icon: String,
    #[serde(default = "default_variant")]
    pub variant: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warna: Option<Warna>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widget: Option<Widget>,
    #[serde(
        default,
        rename = "tandaiAktif",
        skip_serializing_if = "Option::is_none"
    )]
    pub tandai_aktif: Option<Penanda>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span: Option<Rentang>,
    #[serde(default)]
    pub action: Aksi,
    #[serde(
        default,
        rename = "actionKedua",
        skip_serializing_if = "Option::is_none"
    )]
    pub action_kedua: Option<Aksi>,
    /// Tombol folder: membuka kumpulan tombol anak, bukan menjalankan aksi.
    #[serde(default)]
    pub folder: bool,
    #[serde(default)]
    pub keys: Vec<Option<Tombol>>,
    /// Syarat tampil/jalan yang lebih kaya daripada `Aksi.syarat`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kondisi: Option<Kondisi>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Kondisi {
    #[serde(default)]
    pub jenis: String,
    #[serde(default)]
    pub nilai: String,
}

fn tombol() -> String {
    "Tombol".into()
}
fn grid() -> String {
    "i-grid".into()
}
fn default_variant() -> String {
    "default".into()
}

impl Default for Tombol {
    fn default() -> Self {
        Self {
            id: String::new(),
            label: tombol(),
            icon: grid(),
            variant: default_variant(),
            warna: None,
            widget: None,
            tandai_aktif: None,
            span: None,
            action: Aksi::kosong(),
            action_kedua: None,
            folder: false,
            keys: Vec::new(),
            kondisi: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Rentang {
    #[serde(default = "satu_i")]
    pub c: i64,
    #[serde(default = "satu_i")]
    pub r: i64,
}

fn satu_i() -> i64 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Warna {
    #[serde(default)]
    pub bg: String,
    #[serde(default)]
    pub fg: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Widget {
    #[serde(default = "jam", rename = "type")]
    pub tipe: String,
}

fn jam() -> String {
    "jam".into()
}

impl Default for Widget {
    fn default() -> Self {
        Self { tipe: jam() }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Penanda {
    #[serde(default)]
    pub proses: String,
    #[serde(default)]
    pub jendela: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Syarat {
    #[serde(default)]
    pub proses: String,
    #[serde(default)]
    pub jendela: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HeaderHttp {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Langkah {
    #[serde(default)]
    pub delay: i64,
    #[serde(default)]
    pub action: Aksi,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Aksi {
    #[serde(default = "kosong_tipe", rename = "type")]
    pub tipe: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<Vec<HeaderHttp>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args: Option<String>,
    #[serde(default)]
    pub izin: bool,
    #[serde(default, rename = "pageId", skip_serializing_if = "Option::is_none")]
    pub page_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<Langkah>>,
    #[serde(default, rename = "soundId", skip_serializing_if = "Option::is_none")]
    pub sound_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nilai: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub syarat: Option<Syarat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aktif: Option<Box<Aksi>>,
    #[serde(
        default,
        rename = "tidakAktif",
        skip_serializing_if = "Option::is_none"
    )]
    pub tidak_aktif: Option<Box<Aksi>>,
}

fn kosong_tipe() -> String {
    "kosong".into()
}

impl Default for Aksi {
    fn default() -> Self {
        Self::kosong()
    }
}

impl Aksi {
    pub fn kosong() -> Self {
        Self {
            tipe: kosong_tipe(),
            combo: None,
            text: None,
            target: None,
            method: None,
            url: None,
            body: None,
            headers: None,
            cmd: None,
            args: None,
            izin: false,
            page_id: None,
            steps: None,
            sound_id: None,
            mode: None,
            nilai: None,
            syarat: None,
            aktif: None,
            tidak_aktif: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AturanOtomatis {
    #[serde(default)]
    pub proses: String,
    #[serde(default)]
    pub jendela: String,
    #[serde(default, rename = "pageId")]
    pub page_id: String,
    #[serde(default = "benar")]
    pub aktif: bool,
}

fn benar() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuaraItem {
    #[serde(default)]
    pub id: String,
    #[serde(default = "suara")]
    pub name: String,
    #[serde(default)]
    pub sumber: String,
    #[serde(default = "berkas")]
    pub jenis: String,
    #[serde(default = "seratus")]
    pub volume: i64,
}

fn suara() -> String {
    "Suara".into()
}
fn berkas() -> String {
    "berkas".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setelan {
    #[serde(default = "benar")]
    pub sound: bool,
    #[serde(default)]
    pub home: String,
    #[serde(default)]
    pub terkunci: bool,
    #[serde(default)]
    pub teratas: bool,
    #[serde(default, rename = "autoProfil")]
    pub auto_profile: bool,
    #[serde(default, rename = "mulaiOtomatis")]
    pub mulai_otomatis: bool,
    #[serde(default)]
    pub aksen: String,
    #[serde(default)]
    pub aksen2: String,
    /// Pintasan global tampil/sembunyikan, mis. `ctrl+alt+k`. Kosong = mati.
    #[serde(default)]
    pub pintasan: String,
    /// HTTPS di port 4174. Dibaca saat aplikasi mulai.
    #[serde(default = "benar")]
    pub https: bool,
    /// Periksa rilis baru di GitHub saat aplikasi dibuka.
    #[serde(default = "benar", rename = "periksaPembaruan")]
    pub periksa_pembaruan: bool,
    /// Tombol tutup menyembunyikan jendela ke baki, Remote tetap hidup.
    #[serde(default, rename = "tutupKeBaki")]
    pub tutup_ke_baki: bool,
    /// `terang`, `gelap`, atau `sistem`.
    #[serde(default = "terang")]
    pub tema: String,
    /// Id perangkat Windows yang diatur penggeser volume. Kosong = otomatis.
    #[serde(default, rename = "perangkatVolume")]
    pub perangkat_volume: String,
    /// Id perangkat untuk soundboard. Kosong = otomatis.
    #[serde(default, rename = "perangkatSuara")]
    pub perangkat_suara: String,
}

fn terang() -> String {
    "terang".into()
}

impl Default for Setelan {
    fn default() -> Self {
        Self {
            sound: true,
            home: String::new(),
            terkunci: false,
            teratas: false,
            auto_profile: false,
            mulai_otomatis: false,
            aksen: String::new(),
            aksen2: String::new(),
            pintasan: String::new(),
            https: true,
            periksa_pembaruan: true,
            tutup_ke_baki: false,
            tema: terang(),
            perangkat_volume: String::new(),
            perangkat_suara: String::new(),
        }
    }
}

/* ------------------------------------------------------- pembacaan luwes --- */

/// Bidang yang harus berupa bilangan bulat. UI lama kadang menyimpannya sebagai
/// teks (`"50"`), dan satu saja sudah membuat seluruh papan ditolak.
const BILANGAN: &[&str] = &[
    "version", "rev", "columns", "rows", "skala", "c", "r", "delay", "nilai", "volume",
];

fn ke_bilangan(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f.round() as i64)),
        Value::String(s) => s.trim().parse::<f64>().ok().map(|f| f.round() as i64),
        _ => None,
    }
}

fn rapikan(v: &mut Value) {
    match v {
        Value::Array(isi) => isi.iter_mut().for_each(rapikan),
        Value::Object(m) => {
            m.retain(|_, x| !x.is_null());
            let tipe = m
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            /* Editor 2.4.0 menulis lama tunggu di `ms`. */
            if tipe == "tunggu" && !m.contains_key("nilai") {
                if let Some(ms) = m.remove("ms") {
                    m.insert("nilai".into(), ms);
                }
            }
            /* Editor 2.4.0 menulis perintah mikrofon di `cmd`. */
            if tipe == "mic" && !m.contains_key("mode") {
                let mode = match m.get("cmd").and_then(Value::as_str) {
                    Some("mati") => "senyap",
                    Some("hidup") => "nyala",
                    _ => "togel",
                };
                m.insert("mode".into(), mode.into());
            }
            /* `nilai` pada kondisi adalah teks ("08:00-17:00"), bukan angka. */
            let kondisi = m.contains_key("jenis") && !m.contains_key("sumber");
            for k in BILANGAN {
                if *k == "nilai" && kondisi {
                    if let Some(Value::Number(n)) = m.get("nilai") {
                        let teks = n.to_string();
                        m.insert("nilai".into(), teks.into());
                    }
                    continue;
                }
                let Some(lama) = m.get(*k) else { continue };
                if lama.is_i64() {
                    continue;
                }
                match ke_bilangan(lama) {
                    Some(n) => {
                        m.insert((*k).into(), n.into());
                    }
                    None => {
                        m.remove(*k);
                    }
                }
            }
            m.values_mut().for_each(rapikan);
        }
        _ => {}
    }
}

/// Baca papan dari JSON mana pun (berkas, UI, impor) dengan aturan yang sama.
pub fn baca_deck(mut v: Value) -> Result<Deck, String> {
    if !v.is_object() || !v.get("pages").map(Value::is_array).unwrap_or(false) {
        return Err("Berkas ini bukan papan KumiDeck.".into());
    }
    rapikan(&mut v);
    let mut deck: Deck =
        serde_json::from_value(v).map_err(|e| format!("Isi papan tidak bisa dibaca: {e}"))?;
    super::sah::normalisasi(&mut deck);
    Ok(deck)
}

pub fn baca_deck_teks(teks: &str) -> Result<Deck, String> {
    let v: Value = serde_json::from_str(teks.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("Isi papan tidak bisa dibaca: {e}"))?;
    baca_deck(v)
}

pub fn baca_aksi(mut v: Value) -> Result<Aksi, String> {
    rapikan(&mut v);
    serde_json::from_value(v).map_err(|e| format!("Aksi tidak bisa dibaca: {e}"))
}

impl Aksi {
    /// Kunjungi aksi ini dan semua aksi di dalamnya (urutan, bersyarat).
    pub fn telusuri<'a>(&'a self, f: &mut dyn FnMut(&'a Aksi)) {
        f(self);
        for l in self.steps.iter().flatten() {
            l.action.telusuri(f);
        }
        for a in [&self.aktif, &self.tidak_aktif].into_iter().flatten() {
            a.telusuri(f);
        }
    }

    pub fn telusuri_ubah(&mut self, f: &mut dyn FnMut(&mut Aksi)) {
        f(self);
        for l in self.steps.iter_mut().flatten() {
            l.action.telusuri_ubah(f);
        }
        for a in [&mut self.aktif, &mut self.tidak_aktif]
            .into_iter()
            .flatten()
        {
            a.telusuri_ubah(f);
        }
    }

    /// Skrip di dalam aksi ini yang belum pernah disetujui.
    pub fn skrip_belum_diizinkan(&self) -> Vec<&Aksi> {
        let mut hasil = Vec::new();
        self.telusuri(&mut |a| {
            if a.tipe == "skrip" && !a.izin {
                hasil.push(a);
            }
        });
        hasil
    }
}

impl Tombol {
    /// Kunjungi tombol ini dan semua anak foldernya.
    pub fn telusuri_ubah(&mut self, f: &mut dyn FnMut(&mut Tombol)) {
        f(self);
        for anak in self.keys.iter_mut().flatten() {
            anak.telusuri_ubah(f);
        }
    }

    fn cari(&self, id: &str) -> Option<&Tombol> {
        if self.id == id {
            return Some(self);
        }
        self.keys.iter().flatten().find_map(|a| a.cari(id))
    }

    fn cari_ubah(&mut self, id: &str) -> Option<&mut Tombol> {
        if self.id == id {
            return Some(self);
        }
        self.keys.iter_mut().flatten().find_map(|a| a.cari_ubah(id))
    }
}

impl Halaman {
    pub fn tombol(&self, id: &str) -> Option<&Tombol> {
        self.keys.iter().flatten().find_map(|k| k.cari(id))
    }

    pub fn tombol_ubah(&mut self, id: &str) -> Option<&mut Tombol> {
        self.keys.iter_mut().flatten().find_map(|k| k.cari_ubah(id))
    }
}

impl Deck {
    pub fn semua_tombol_ubah(&mut self, f: &mut dyn FnMut(&mut Tombol)) {
        for h in &mut self.pages {
            for k in h.keys.iter_mut().flatten() {
                k.telusuri_ubah(f);
            }
        }
    }

    /// Papan dari luar tidak boleh membawa izin skrip yang tidak pernah
    /// disetujui di komputer ini.
    pub fn cabut_izin_skrip(&mut self) {
        self.semua_tombol_ubah(&mut |k| {
            let mut f = |a: &mut Aksi| a.izin = false;
            k.action.telusuri_ubah(&mut f);
            if let Some(a) = k.action_kedua.as_mut() {
                a.telusuri_ubah(&mut f);
            }
        });
    }

    /// Salinan untuk ponsel: isi aksi (jalur skrip, teks, header HTTP) tidak
    /// ikut dikirim karena Remote hanya butuh jenisnya.
    pub fn untuk_remote(&self) -> Deck {
        let mut d = self.clone();
        let ringkas = |a: &Aksi| Aksi {
            tipe: a.tipe.clone(),
            page_id: a.page_id.clone(),
            ..Aksi::kosong()
        };
        d.semua_tombol_ubah(&mut |k| {
            k.action = ringkas(&k.action);
            k.action_kedua = k.action_kedua.as_ref().map(ringkas);
            k.tandai_aktif = None;
            k.kondisi = None;
        });
        d.otomatis.clear();
        for s in &mut d.soundboard {
            s.sumber.clear();
        }
        d
    }
}
