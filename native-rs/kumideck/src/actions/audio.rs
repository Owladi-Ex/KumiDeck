//! Volume sistem dan mute mikrofon lewat Core Audio (WASAPI).

use std::sync::Mutex;

use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::IMMDevice;
use windows::Win32::System::Com::CLSCTX_ALL;

use super::perangkat;

fn buka(perangkat: &IMMDevice) -> Result<IAudioEndpointVolume, String> {
    unsafe { perangkat.Activate(CLSCTX_ALL, None) }
        .map_err(|e| format!("Volume tidak bisa dibuka: {e}"))
}

/// `pilihan`: id perangkat dari Setelan, atau kosong untuk yang utama.
pub fn baca(pilihan: &str) -> Option<(i64, bool)> {
    let v = buka(&perangkat::untuk_volume(pilihan).ok()?).ok()?;
    unsafe {
        let skala = v.GetMasterVolumeLevelScalar().ok()?;
        let mute = v.GetMute().ok()?.as_bool();
        Some(((skala as f64 * 100.0).round() as i64, mute))
    }
}

/// `naik`, `turun`, `mute`, `set` (dengan nilai 0–100), atau `baca`.
pub fn atur(mode: &str, nilai: Option<i64>, pilihan: &str) -> Result<Option<(i64, bool)>, String> {
    let v = buka(&perangkat::untuk_volume(pilihan)?)?;
    unsafe {
        match mode {
            "naik" => {
                let skala = v.GetMasterVolumeLevelScalar().unwrap_or(0.5);
                let baru = (skala + 0.05).min(1.0);
                v.SetMasterVolumeLevelScalar(baru, std::ptr::null())
                    .map_err(|e| format!("Volume gagal diubah: {e}"))?;
            }
            "turun" => {
                let skala = v.GetMasterVolumeLevelScalar().unwrap_or(0.5);
                let baru = (skala - 0.05).max(0.0);
                v.SetMasterVolumeLevelScalar(baru, std::ptr::null())
                    .map_err(|e| format!("Volume gagal diubah: {e}"))?;
            }
            "mute" => {
                let mute = v.GetMute().unwrap_or_default().as_bool();
                v.SetMute(!mute, std::ptr::null())
                    .map_err(|e| format!("Mute gagal diubah: {e}"))?;
            }
            "set" => {
                let skala = (nilai.unwrap_or(50).clamp(0, 100) as f32) / 100.0;
                v.SetMasterVolumeLevelScalar(skala, std::ptr::null())
                    .map_err(|e| format!("Volume gagal diubah: {e}"))?;
            }
            "baca" => {}
            lain => return Err(format!("Perintah volume \"{lain}\" tidak dikenal.")),
        }
        let skala = v.GetMasterVolumeLevelScalar().unwrap_or(0.0);
        let mute = v.GetMute().unwrap_or_default().as_bool();
        Ok(Some(((skala as f64 * 100.0).round() as i64, mute)))
    }
}

/// Mikrofon yang sudah mati sebelum KumiDeck mematikan semuanya; dibiarkan mati
/// waktu yang lain dihidupkan lagi.
static MATI_SEBELUMNYA: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Mikrofon {
    id: String,
    nama: String,
    kendali: IAudioEndpointVolume,
    mati: bool,
}

fn semua_mikrofon() -> Result<(Vec<Mikrofon>, String), String> {
    let (semua, utama) = perangkat::mikrofon()?;
    let daftar = semua
        .into_iter()
        .map(|(k, d)| {
            let kendali = buka(&d)?;
            let mati = unsafe { kendali.GetMute() }
                .map_err(|e| format!("Keadaan {} tidak terbaca: {e}", k.nama))?
                .as_bool();
            Ok(Mikrofon {
                id: k.id,
                nama: k.nama,
                kendali,
                mati,
            })
        })
        .collect::<Result<_, String>>()?;
    Ok((daftar, utama))
}

/// Senyap berarti semua mikrofon mati, bukan hanya yang utama: aplikasi obrolan
/// sering memakai mikrofon lain.
pub fn mikrofon_senyap() -> Option<bool> {
    let (semua, _) = semua_mikrofon().ok()?;
    Some(semua.iter().all(|m| m.mati))
}

/// Mikrofon yang dihidupkan lagi: semua kecuali yang sudah mati sebelumnya.
/// Yang utama selalu ikut, dan kalau tidak ada yang tersisa, semuanya.
fn dihidupkan<'a>(semua: &[&'a str], utama: &str, sebelumnya: &[String]) -> Vec<&'a str> {
    let pilih: Vec<&str> = semua
        .iter()
        .copied()
        .filter(|id| *id == utama || !sebelumnya.iter().any(|x| x == id))
        .collect();
    if pilih.is_empty() {
        semua.to_vec()
    } else {
        pilih
    }
}

/// `togel`, `senyap`, atau `nyala`, untuk semua mikrofon sekaligus.
pub fn mikrofon(mode: &str) -> Result<bool, String> {
    let mut sebelumnya = MATI_SEBELUMNYA.lock().unwrap_or_else(|e| e.into_inner());
    let (semua, utama) = semua_mikrofon()?;
    let senyap = semua.iter().all(|m| m.mati);
    let baru = match mode {
        "togel" => !senyap,
        "senyap" => true,
        "nyala" => false,
        lain => return Err(format!("Perintah mikrofon \"{lain}\" tidak dikenal.")),
    };
    if baru && !senyap {
        *sebelumnya = semua
            .iter()
            .filter(|m| m.mati)
            .map(|m| m.id.clone())
            .collect();
    }
    let id: Vec<&str> = semua.iter().map(|m| m.id.as_str()).collect();
    let sasaran = if baru {
        id
    } else {
        dihidupkan(&id, &utama, &sebelumnya)
    };
    let mut gagal = Vec::new();
    for m in &semua {
        if m.mati != baru
            && sasaran.contains(&m.id.as_str())
            && unsafe { m.kendali.SetMute(baru, std::ptr::null()) }.is_err()
        {
            gagal.push(m.nama.as_str());
        }
    }
    if gagal.is_empty() {
        Ok(baru)
    } else {
        Err(format!("Mikrofon gagal diubah: {}.", gagal.join(", ")))
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn mikrofon_yang_sudah_mati_dibiarkan() {
        let mati = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let semua = ["utama", "kedua", "ketiga"];
        assert_eq!(
            dihidupkan(&semua, "utama", &mati(&["kedua"])),
            ["utama", "ketiga"]
        );
        assert_eq!(dihidupkan(&semua, "utama", &[]), semua);
        /* Yang utama selalu hidup, dan tombolnya tidak pernah buntu. */
        assert_eq!(
            dihidupkan(&semua, "utama", &mati(&["utama", "kedua", "ketiga"])),
            ["utama"]
        );
        assert_eq!(dihidupkan(&["kedua"], "", &mati(&["kedua"])), ["kedua"]);
    }
}
