//! Soundboard: pemutaran lewat MediaPlayer Windows, cache tautan http(s), dan
//! unggah berkas suara.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use serde_json::{json, Value};
use windows::core::HSTRING;
use windows::Devices::Enumeration::DeviceInformation;
use windows::Foundation::TypedEventHandler;
use windows::Media::Core::MediaSource;
use windows::Media::Playback::{MediaPlayer, MediaPlayerError};
use windows::Storage::StorageFile;

use crate::core::paths::Paths;
use crate::data::models::SuaraItem;

/// Berkas lokal terbuka dalam hitungan milidetik; lebih dari ini pasti macet.
const BATAS_BUKA: Duration = Duration::from_secs(6);
pub const MAKS_SUARA: usize = 40;
pub const EKSTENSI: &[&str] = &["mp3", "wav", "m4a", "ogg", "flac", "aac"];

struct Pemain {
    sumber: String,
    volume: i64,
}

static PEMAIN: Mutex<Option<Pemain>> = Mutex::new(None);
/// (status, persen, pesan)
type Unduhan = (String, i64, String);
/// Catatan unduhan tautan, dicari dengan alamatnya.
static UNDUHAN: Mutex<Option<HashMap<String, Unduhan>>> = Mutex::new(None);
/// Pemutar hidup di satu thread, jadi perintah yang beruntun tidak berebut.
static KANAL: OnceLock<Sender<Pesan>> = OnceLock::new();

enum Opsi {
    /// Berkas, volume, dan id perangkat (kosong = ikut Windows).
    Mainkan(PathBuf, i64, String),
    Hentikan,
    Status,
}

enum Balasan {
    Hasil(Result<(), String>),
    Memutar(bool),
}

struct Pesan {
    opsi: Opsi,
    balas: Sender<Balasan>,
}

/* ---------------------------------------------------------------- pemutar --- */

struct Pemutar {
    inti: MediaPlayer,
    /// Id perangkat yang sedang terpasang; kosong berarti ikut Windows.
    perangkat: String,
    /// Dari saat diputar sampai suaranya habis atau dihentikan.
    berbunyi: Arc<AtomicBool>,
}

impl Pemutar {
    fn baru(perangkat: &str) -> windows::core::Result<Self> {
        let inti = MediaPlayer::new()?;
        /* Tanpa ini, efek suara muncul sebagai "lagu yang diputar". */
        inti.CommandManager()?.SetIsEnabled(false)?;
        if !perangkat.is_empty() {
            /* Bentuk id yang diminta WinRT: id MMDevice dibungkus jenis antarmukanya. */
            let id =
                format!("\\\\?\\SWD#MMDEVAPI#{perangkat}#{{e6327cad-dcec-4949-ae8a-991e976a79d2}}");
            let info = DeviceInformation::CreateFromIdAsync(&HSTRING::from(id))?.join()?;
            inti.SetAudioDevice(&info)?;
        }
        let berbunyi = Arc::new(AtomicBool::new(false));
        let habis = Arc::clone(&berbunyi);
        inti.MediaEnded(&TypedEventHandler::new(move |_, _| {
            habis.store(false, Ordering::SeqCst);
            Ok(())
        }))?;
        Ok(Self {
            inti,
            perangkat: perangkat.into(),
            berbunyi,
        })
    }

    fn putar(&self, jalur: &Path, volume: i64) -> Result<(), String> {
        let windows = |e: windows::core::Error| e.message().trim().to_string();
        let jalur = std::path::absolute(jalur).map_err(|e| e.to_string())?;
        let berkas = StorageFile::GetFileFromPathAsync(&HSTRING::from(jalur.as_os_str()))
            .and_then(|o| o.join())
            .map_err(windows)?;
        let sumber = MediaSource::CreateFromStorageFile(&berkas).map_err(windows)?;

        let (tx, rx) = channel::<Result<(), String>>();
        let gagal = tx.clone();
        let t1 = self
            .inti
            .MediaOpened(&TypedEventHandler::new(move |_, _| {
                let _ = tx.send(Ok(()));
                Ok(())
            }))
            .map_err(windows)?;
        let t2 = self
            .inti
            .MediaFailed(&TypedEventHandler::new(
                move |_,
                      e: windows::core::Ref<
                    '_,
                    windows::Media::Playback::MediaPlayerFailedEventArgs,
                >| {
                    let jenis = e.as_ref().and_then(|e| e.Error().ok());
                    let _ = gagal.send(Err(match jenis {
                        Some(MediaPlayerError::DecodingError)
                        | Some(MediaPlayerError::SourceNotSupported) => {
                            "Windows tidak mengenali format berkasnya."
                        }
                        _ => "perangkat suaranya tidak bisa dibuka.",
                    }
                    .into()));
                    Ok(())
                },
            ))
            .map_err(windows)?;
        let hasil = (|| {
            self.inti
                .SetVolume(volume as f64 / 100.0)
                .map_err(windows)?;
            self.inti.SetSource(&sumber).map_err(windows)?;
            self.berbunyi.store(true, Ordering::SeqCst);
            self.inti.Play().map_err(windows)?;
            rx.recv_timeout(BATAS_BUKA)
                .unwrap_or_else(|_| Err("berkasnya terlalu lama dibuka.".into()))
        })();
        let _ = self.inti.RemoveMediaOpened(t1);
        let _ = self.inti.RemoveMediaFailed(t2);
        if hasil.is_err() {
            self.berhenti();
        }
        hasil
    }

    fn berhenti(&self) {
        self.berbunyi.store(false, Ordering::SeqCst);
        let _ = self.inti.Pause();
        let _ = self
            .inti
            .SetSource(None::<&windows::Media::Playback::IMediaPlaybackSource>);
    }

    fn memutar(&self) -> bool {
        self.berbunyi.load(Ordering::SeqCst)
    }
}

fn mainkan_di(
    pemutar: &mut Option<Pemutar>,
    jalur: &Path,
    volume: i64,
    perangkat: &str,
) -> Result<(), String> {
    if pemutar.as_ref().is_some_and(|p| p.perangkat != perangkat) {
        *pemutar = None;
    }
    if pemutar.is_none() {
        *pemutar = Some(Pemutar::baru(perangkat).map_err(|e| e.message())?);
    }
    let hasil = pemutar.as_ref().unwrap().putar(jalur, volume);
    if hasil.is_err() {
        /* Perangkatnya mungkin dicabut; pemutar berikutnya mulai bersih. */
        *pemutar = None;
    }
    hasil
}

fn kanal() -> &'static Sender<Pesan> {
    KANAL.get_or_init(|| {
        let (tx, rx) = channel::<Pesan>();
        std::thread::Builder::new()
            .name("soundboard".into())
            .spawn(move || {
                use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
                let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
                let mut pemutar: Option<Pemutar> = None;
                while let Ok(p) = rx.recv() {
                    let balas = match p.opsi {
                        Opsi::Mainkan(jalur, volume, perangkat) => {
                            Balasan::Hasil(mainkan_di(&mut pemutar, &jalur, volume, &perangkat))
                        }
                        Opsi::Hentikan => {
                            if let Some(p) = &pemutar {
                                p.berhenti();
                            }
                            Balasan::Hasil(Ok(()))
                        }
                        Opsi::Status => {
                            Balasan::Memutar(pemutar.as_ref().is_some_and(Pemutar::memutar))
                        }
                    };
                    let _ = p.balas.send(balas);
                }
            })
            .expect("thread soundboard tidak bisa dibuat");
        tx
    })
}

fn kirim(opsi: Opsi) -> Option<Balasan> {
    let (tx, rx) = channel();
    if kanal().send(Pesan { opsi, balas: tx }).is_err() {
        return None;
    }
    rx.recv().ok()
}

/* --------------------------------------------------------------- sumber --- */

fn tautan(sumber: &str) -> bool {
    let s = sumber.trim().to_ascii_lowercase();
    s.starts_with("http://") || s.starts_with("https://")
}

fn ekstensi(sumber: &str) -> &'static str {
    let bersih = sumber.split(['?', '#']).next().unwrap_or(sumber);
    let ext = bersih.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "mp3" => "mp3",
        "wav" => "wav",
        "m4a" | "mp4" => "m4a",
        "ogg" | "oga" => "ogg",
        "flac" => "flac",
        "aac" => "aac",
        _ => "mp3",
    }
}

fn sidik(teks: &str) -> String {
    /* FNV-1a 64-bit, cukup untuk nama berkas cache. */
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in teks.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    format!("{h:016x}")
}

fn folder_tautan(paths: &Paths) -> PathBuf {
    paths.suara().join("tautan")
}

fn berkas_cache(paths: &Paths, url: &str) -> Option<PathBuf> {
    let dir = folder_tautan(paths);
    let sidik = sidik(url);
    let Ok(isi) = std::fs::read_dir(&dir) else {
        return None;
    };
    for e in isi.flatten() {
        let nama = e.file_name().to_string_lossy().to_string();
        if nama.starts_with(&sidik) {
            let p = e.path();
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

fn catat_unduhan(url: &str, status: &str, persen: i64, pesan: &str) {
    let mut kunci = UNDUHAN.lock().unwrap();
    let peta = kunci.get_or_insert_with(HashMap::new);
    peta.insert(
        url.to_string(),
        (status.to_string(), persen, pesan.to_string()),
    );
}

fn unduh(url: &str, tujuan: &Path) -> Result<(), String> {
    use windows::Win32::System::Com::Urlmon::URLDownloadToFileW;
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};

    if let Some(induk) = tujuan.parent() {
        std::fs::create_dir_all(induk).map_err(|e| format!("Folder cache gagal dibuat: {e}"))?;
    }
    /* Unduh ke nama sementara: unduhan yang putus tidak boleh terbaca "siap". */
    let sementara = tujuan.with_file_name(format!("unduh-{}.tmp", uuid::Uuid::new_v4().simple()));
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        URLDownloadToFileW(
            None,
            &HSTRING::from(url),
            &HSTRING::from(sementara.to_string_lossy().to_string()),
            0,
            None,
        )
    }
    .map_err(|e| {
        let _ = std::fs::remove_file(&sementara);
        format!("Tautan tidak dapat diunduh: {e}")
    })?;
    std::fs::rename(&sementara, tujuan).map_err(|_| "Tautan tidak dapat diunduh.".to_string())
}

/// Jalur lokal untuk sebuah sumber. Tautan diunduh dulu ke cache.
async fn jalur_lokal(paths: Paths, sumber: &str) -> Result<PathBuf, String> {
    if tautan(sumber) {
        if let Some(p) = berkas_cache(&paths, sumber) {
            return Ok(p);
        }
        catat_unduhan(sumber, "mengunduh", -1, "");
        let url = sumber.to_string();
        let tujuan = folder_tautan(&paths).join(format!("{}.{}", sidik(sumber), ekstensi(sumber)));
        let url2 = url.clone();
        let tujuan2 = tujuan.clone();
        let hasil = tokio::task::spawn_blocking(move || unduh(&url2, &tujuan2))
            .await
            .map_err(|e| format!("Unduhan gagal: {e}"))?;
        match hasil {
            Ok(()) => {
                catat_unduhan(sumber, "siap", 100, "");
                Ok(tujuan)
            }
            Err(e) => {
                catat_unduhan(sumber, "gagal", -1, &e);
                Err(e)
            }
        }
    } else {
        let p = PathBuf::from(sumber);
        if !p.is_file() {
            return Err("Berkas suara tidak ditemukan.".into());
        }
        Ok(p)
    }
}

/// Mulai unduh di latar supaya ketukan pertama tidak menunggu jaringan.
pub fn unduh_latar(paths: Paths, sumber: String) {
    if !tautan(&sumber) || berkas_cache(&paths, &sumber).is_some() {
        return;
    }
    catat_unduhan(&sumber, "mengunduh", -1, "");
    tokio::task::spawn_blocking(move || {
        let tujuan =
            folder_tautan(&paths).join(format!("{}.{}", sidik(&sumber), ekstensi(&sumber)));
        match unduh(&sumber, &tujuan) {
            Ok(()) => catat_unduhan(&sumber, "siap", 100, ""),
            Err(e) => catat_unduhan(&sumber, "gagal", -1, &e),
        }
    });
}

/* ------------------------------------------------------------- pemutaran --- */

pub async fn mainkan(paths: Paths, sumber: &str, volume: i64, pilihan: &str) -> Result<(), String> {
    let sumber = sumber.trim().to_string();
    if sumber.is_empty() {
        return Err("Sumber suara kosong.".into());
    }
    if sumber.contains('"') {
        return Err("Sumber suara tidak valid.".into());
    }
    let jalur = jalur_lokal(paths, &sumber).await?;
    let volume = volume.clamp(0, 100);
    let pilihan = pilihan.to_string();
    let hasil = tokio::task::spawn_blocking(move || {
        let perangkat = crate::actions::perangkat::untuk_suara(&pilihan).unwrap_or_default();
        kirim(Opsi::Mainkan(jalur, volume, perangkat))
    })
    .await
    .ok()
    .flatten();
    match hasil {
        Some(Balasan::Hasil(Ok(()))) => {
            *PEMAIN.lock().unwrap() = Some(Pemain { sumber, volume });
            Ok(())
        }
        Some(Balasan::Hasil(Err(e))) => Err(format!("Suara tidak dapat diputar: {e}")),
        _ => Err("Suara tidak dapat diputar.".into()),
    }
}

pub fn hentikan() -> Value {
    let ada = PEMAIN.lock().unwrap().is_some();
    let _ = kirim(Opsi::Hentikan);
    *PEMAIN.lock().unwrap() = None;
    json!({
        "ok": true,
        "message": if ada { "Pemutaran dihentikan." } else { "Tidak ada pemutaran." },
    })
}

pub fn status() -> Value {
    let kini = PEMAIN
        .lock()
        .unwrap()
        .as_ref()
        .map(|p| (p.sumber.clone(), p.volume));
    let Some((sumber, volume)) = kini else {
        return json!({ "ok": true, "memutar": false, "sumber": "", "volume": 100 });
    };
    let memutar = matches!(kirim(Opsi::Status), Some(Balasan::Memutar(true)));
    if !memutar {
        lupakan_pemain(&sumber);
    }
    json!({
        "ok": true,
        "memutar": memutar,
        "sumber": sumber,
        "volume": volume,
    })
}

/// Bersihkan catatan pemutaran yang selesai sendiri, kecuali suara lain sudah
/// mulai di antaranya.
fn lupakan_pemain(sumber: &str) {
    let mut p = PEMAIN.lock().unwrap();
    if p.as_ref().is_some_and(|p| p.sumber == sumber) {
        *p = None;
    }
}

/// Sumber suara yang sedang berbunyi. Murah kalau tidak ada pemutaran.
pub fn sedang_main() -> Option<String> {
    if PEMAIN.lock().unwrap().is_none() {
        return None;
    }
    let s = status();
    (s["memutar"] == true).then(|| s["sumber"].as_str().unwrap_or("").to_string())
}

/* --------------------------------------------------------------- unduhan --- */

pub fn status_unduhan(paths: &Paths, daftar: &[SuaraItem]) -> Value {
    let mut hasil = Vec::new();
    for s in daftar {
        if !tautan(&s.sumber) {
            continue;
        }
        if berkas_cache(paths, &s.sumber).is_some() {
            hasil.push(json!({
                "sumber": s.sumber, "status": "siap", "persen": 100, "pesan": "",
            }));
            continue;
        }
        let catatan = UNDUHAN
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|p| p.get(&s.sumber).cloned());
        match catatan {
            Some((status, persen, pesan)) => hasil.push(json!({
                "sumber": s.sumber, "status": status, "persen": persen, "pesan": pesan,
            })),
            None => hasil.push(json!({
                "sumber": s.sumber, "status": "belum", "persen": -1, "pesan": "",
            })),
        }
    }
    json!({ "ok": true, "unduhan": hasil })
}

/// Buang berkas cache milik satu tautan, dipanggil saat item dihapus.
pub fn lupakan(paths: &Paths, sumber: &str) {
    if !tautan(sumber) {
        return;
    }
    if let Some(p) = berkas_cache(paths, sumber) {
        let _ = std::fs::remove_file(p);
    }
    if let Some(peta) = UNDUHAN.lock().unwrap().as_mut() {
        peta.remove(sumber);
    }
}

/* ---------------------------------------------------------------- unggah --- */

/// Simpan berkas suara ke `data/suara`. Mengembalikan jalurnya untuk dipakai
/// sebagai `sumber`.
pub fn unggah(paths: &Paths, nama: &str, isi: &[u8]) -> Result<String, String> {
    let ext = nama.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    if !EKSTENSI.contains(&ext.as_str()) {
        return Err(
            "Format suara tidak didukung. Pakai MP3, WAV, M4A, OGG, FLAC, atau AAC.".into(),
        );
    }
    if isi.is_empty() {
        return Err("Berkas suara kosong.".into());
    }
    let tujuan = paths
        .suara()
        .join(format!("{}.{ext}", crate::data::sah::id_baru("s")));
    crate::data::store::tulis_aman(&tujuan, isi)
        .map_err(|e| format!("Berkas suara gagal disimpan: {e}"))?;
    Ok(tujuan.to_string_lossy().to_string())
}

/* ------------------------------------------------------------------ sah --- */

/// Periksa item soundboard dari UI.
pub fn normal_item(nilai: &Value) -> Option<SuaraItem> {
    let sumber = nilai
        .get("sumber")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if sumber.is_empty() {
        return None;
    }
    let jenis = if tautan(&sumber) {
        "url"
    } else {
        let p = Path::new(&sumber);
        if !p.is_file() {
            return None;
        }
        "berkas"
    };
    let id = nilai
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let id = if id.is_empty() {
        format!("s_{}", &uuid::Uuid::new_v4().simple().to_string()[..6])
    } else {
        id
    };
    let nama = nilai
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("Suara")
        .trim()
        .to_string();
    let volume = nilai.get("volume").and_then(|v| v.as_i64()).unwrap_or(100);
    Some(SuaraItem {
        id,
        name: if nama.is_empty() {
            "Suara".into()
        } else {
            nama
        },
        sumber,
        jenis: jenis.into(),
        volume: volume.clamp(0, 100),
    })
}
