//! Perangkat suara: mana yang diatur volumenya, dan ke mana soundboard diputar.
//!
//! Windows (dan aplikasi mixer seperti Wave Link) bisa mengarahkan satu aplikasi
//! ke perangkat lain. Untuk aplikasi yang diarahkan, semua API resmi melaporkan
//! perangkat arahan itu sebagai "default", jadi penggeser volume mengatur kanal
//! virtual yang tidak terdengar. Perangkat utama yang asli dibaca dari registry.

use windows::core::{w, GUID, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Media::Audio::{
    eCapture, eConsole, eRender, EDataFlow, IMMDevice, IMMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
    STGM_READ,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER,
    HKEY_LOCAL_MACHINE, KEY_READ, RRF_RT_ANY,
};

const CLSID_MMDEVICE_ENUMERATOR: GUID = GUID::from_u128(0xBCDE0395_E52F_467C_8E3D_C4579291692E);
const PERANGKAT: PCWSTR =
    w!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\MMDevices\\Audio\\Render");
const RUTE: PCWSTR = w!("Software\\Microsoft\\Multimedia\\Audio\\DefaultEndpoint");
const AWALAN_ID: &str = "{0.0.0.00000000}.";

#[derive(Clone, Debug, PartialEq)]
pub struct Keluaran {
    pub id: String,
    pub nama: String,
}

pub fn pencacah() -> Result<IMMDeviceEnumerator, String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        CoCreateInstance(&CLSID_MMDEVICE_ENUMERATOR, None, CLSCTX_ALL)
            .map_err(|e| format!("Audio Windows tidak tersedia: {e}"))
    }
}

fn ambil_teks(p: PWSTR) -> String {
    unsafe {
        let teks = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const _));
        teks
    }
}

fn keluaran(d: &IMMDevice) -> Option<Keluaran> {
    unsafe {
        let id = ambil_teks(d.GetId().ok()?);
        let nama = d
            .OpenPropertyStore(STGM_READ)
            .and_then(|s| s.GetValue(&PKEY_Device_FriendlyName))
            .map(|v| v.to_string())
            .unwrap_or_default();
        Some(Keluaran { id, nama })
    }
}

fn tersambung(p: &IMMDeviceEnumerator, arah: EDataFlow) -> Vec<(Keluaran, IMMDevice)> {
    unsafe {
        let Ok(semua) = p.EnumAudioEndpoints(arah, DEVICE_STATE_ACTIVE) else {
            return Vec::new();
        };
        (0..semua.GetCount().unwrap_or(0))
            .filter_map(|i| {
                let d = semua.Item(i).ok()?;
                Some((keluaran(&d)?, d))
            })
            .collect()
    }
}

/// Semua perangkat keluaran yang sedang tersambung.
pub fn daftar() -> Vec<Keluaran> {
    let Ok(p) = pencacah() else {
        return Vec::new();
    };
    tersambung(&p, eRender)
        .into_iter()
        .map(|(k, _)| k)
        .collect()
}

/// Semua mikrofon yang tersambung, beserta id mikrofon utamanya.
pub fn mikrofon() -> Result<(Vec<(Keluaran, IMMDevice)>, String), String> {
    let p = pencacah()?;
    let mut semua = tersambung(&p, eCapture);
    if semua.iter().any(|(k, _)| !campuran(&k.nama)) {
        semua.retain(|(k, _)| !campuran(&k.nama));
    }
    if semua.is_empty() {
        return Err("Mikrofon tidak ditemukan.".into());
    }
    let utama = unsafe { p.GetDefaultAudioEndpoint(eCapture, eConsole).ok() }
        .and_then(|d| keluaran(&d))
        .map(|k| k.id)
        .unwrap_or_default();
    Ok((semua, utama))
}

/// Campuran Wave Link terdaftar sebagai mikrofon, tetapi isinya musik dan
/// soundboard. Suara orangnya sudah hening di mikrofon asalnya.
fn campuran(nama: &str) -> bool {
    kanal_wave_link(nama) && nama.contains("Mix")
}

fn aktif(p: &IMMDeviceEnumerator, id: &str) -> Option<IMMDevice> {
    if id.is_empty() {
        return None;
    }
    unsafe {
        let d = p.GetDevice(&HSTRING::from(id)).ok()?;
        (d.GetState().ok()? == DEVICE_STATE_ACTIVE).then_some(d)
    }
}

/// Perangkat utama Windows, walau KumiDeck sendiri diarahkan ke tempat lain.
fn utama(p: &IMMDeviceEnumerator) -> Option<IMMDevice> {
    let menurut_windows = || unsafe { p.GetDefaultAudioEndpoint(eRender, eConsole).ok() };
    if !diarahkan() {
        return menurut_windows();
    }
    utama_registry()
        .and_then(|id| aktif(p, &id))
        .or_else(menurut_windows)
}

/// Perangkat yang diatur penggeser volume: pilihan pengguna, atau yang utama.
pub fn untuk_volume(pilihan: &str) -> Result<IMMDevice, String> {
    let p = pencacah()?;
    aktif(&p, pilihan)
        .or_else(|| utama(&p))
        .ok_or_else(|| "Perangkat audio tidak ditemukan.".into())
}

/// Perangkat soundboard. `None` berarti ikut Windows, termasuk arahan mixer.
pub fn untuk_suara(pilihan: &str) -> Option<String> {
    let p = pencacah().ok()?;
    if aktif(&p, pilihan).is_some() {
        return Some(pilihan.to_string());
    }
    /* Kanal Wave Link bisu selama aplikasinya tertutup. */
    let kini = keluaran(&unsafe { p.GetDefaultAudioEndpoint(eRender, eConsole) }.ok()?)?;
    if !kanal_wave_link(&kini.nama) || wave_link_jalan() {
        return None;
    }
    let asli = keluaran(&utama(&p)?)?;
    (!kanal_wave_link(&asli.nama)).then_some(asli.id)
}

/// Nama perangkat yang dipakai kalau pilihannya otomatis: (volume, soundboard).
pub fn nama_otomatis() -> (String, String) {
    let nama = |d: Option<IMMDevice>| {
        d.and_then(|d| keluaran(&d))
            .map(|k| k.nama)
            .unwrap_or_default()
    };
    let Ok(p) = pencacah() else {
        return Default::default();
    };
    let suara = match untuk_suara("") {
        Some(id) => aktif(&p, &id),
        None => unsafe { p.GetDefaultAudioEndpoint(eRender, eConsole).ok() },
    };
    (nama(utama(&p)), nama(suara))
}

fn kanal_wave_link(nama: &str) -> bool {
    nama.contains("Elgato Virtual Audio")
}

fn wave_link_jalan() -> bool {
    crate::monitor::ports::nama_semua()
        .values()
        .any(|n| proses_wave_link(n))
}

/// `WavelinkSEService.exe` selalu hidup dan tidak menyalurkan suara apa pun.
fn proses_wave_link(nama: &str) -> bool {
    let n = nama.to_lowercase();
    n.contains("wavelink") && !n.contains("service")
}

/* --------------------------------------------------------------- registry --- */

struct Kunci(HKEY);

impl Drop for Kunci {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

impl Kunci {
    fn buka(induk: HKEY, jalur: PCWSTR) -> Option<Self> {
        let mut k = HKEY::default();
        let r = unsafe { RegOpenKeyExW(induk, jalur, Some(0), KEY_READ, &mut k) };
        (r == ERROR_SUCCESS).then_some(Self(k))
    }

    fn anak(&self) -> Vec<String> {
        let mut hasil = Vec::new();
        loop {
            let mut buf = [0u16; 256];
            let mut n = buf.len() as u32;
            let r = unsafe {
                RegEnumKeyExW(
                    self.0,
                    hasil.len() as u32,
                    Some(PWSTR(buf.as_mut_ptr())),
                    &mut n,
                    None,
                    None,
                    None,
                    None,
                )
            };
            if r != ERROR_SUCCESS {
                return hasil;
            }
            hasil.push(String::from_utf16_lossy(&buf[..n as usize]));
        }
    }

    fn nilai(&self, anak: &str, nama: PCWSTR) -> Option<Vec<u8>> {
        let mut buf = vec![0u8; 2048];
        let mut n = buf.len() as u32;
        let r = unsafe {
            RegGetValueW(
                self.0,
                &HSTRING::from(anak),
                nama,
                RRF_RT_ANY,
                None,
                Some(buf.as_mut_ptr().cast()),
                Some(&mut n),
            )
        };
        (r == ERROR_SUCCESS).then(|| {
            buf.truncate(n as usize);
            buf
        })
    }

    fn teks(&self, anak: &str, nama: PCWSTR) -> Option<String> {
        let b = self.nilai(anak, nama)?;
        let u: Vec<u16> = b
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_le_bytes)
            .collect();
        Some(String::from_utf16_lossy(&u).trim_end_matches('\0').into())
    }

    fn angka(&self, anak: &str, nama: PCWSTR) -> Option<u32> {
        let b = self.nilai(anak, nama)?;
        Some(u32::from_le_bytes(b.get(..4)?.try_into().ok()?))
    }
}

/// Windows menyimpan arahan per aplikasi dengan jalur
/// `\Device\HarddiskVolume4\...`; yang dibandingkan bagian setelah volumenya.
fn jalur_sama(tercatat: &str, exe: &str) -> bool {
    let Some(sisa) = tercatat.strip_prefix("\\Device\\") else {
        return false;
    };
    let (Some(a), Some(b)) = (sisa.find('\\'), exe.find('\\')) else {
        return false;
    };
    sisa[a..].to_lowercase() == exe[b..].to_lowercase()
}

/// Apakah Windows mengarahkan keluaran KumiDeck ke perangkat tertentu.
fn diarahkan() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let exe = exe.to_string_lossy();
    let Some(k) = Kunci::buka(HKEY_CURRENT_USER, RUTE) else {
        return false;
    };
    k.anak().iter().any(|a| {
        k.teks(a, w!("")).is_some_and(|j| jalur_sama(&j, &exe))
            && k.teks(a, w!("000_000")).is_some_and(|id| !id.is_empty())
    })
}

#[derive(Debug)]
struct Peringkat {
    id: String,
    /// Kapan pengguna terakhir memilihnya sebagai perangkat utama.
    dipilih: Vec<u16>,
    tingkat: u32,
}

/// Yang terakhir dipilih pengguna menang; tanpa catatan itu, tingkat tertinggi.
fn teratas(semua: Vec<Peringkat>) -> Option<String> {
    semua
        .into_iter()
        .max_by(|a, b| (&a.dipilih, a.tingkat).cmp(&(&b.dipilih, b.tingkat)))
        .map(|p| p.id)
}

/// SYSTEMTIME tanpa hari pekan, supaya bisa dibandingkan berurutan.
fn waktu_dipilih(b: &[u8]) -> Vec<u16> {
    let u: Vec<u16> = b
        .as_chunks::<2>()
        .0
        .iter()
        .copied()
        .map(u16::from_le_bytes)
        .collect();
    if u.len() < 8 || u[0] == 0 {
        return Vec::new();
    }
    [0, 1, 3, 4, 5, 6, 7].map(|i| u[i]).to_vec()
}

fn utama_registry() -> Option<String> {
    let k = Kunci::buka(HKEY_LOCAL_MACHINE, PERANGKAT)?;
    let semua = k
        .anak()
        .into_iter()
        .filter(|a| k.angka(a, w!("DeviceState")) == Some(DEVICE_STATE_ACTIVE.0))
        .map(|a| Peringkat {
            dipilih: k
                .nilai(&a, w!("Role:0"))
                .map(|b| waktu_dipilih(&b))
                .unwrap_or_default(),
            tingkat: k.angka(&a, w!("Level:0")).unwrap_or(0),
            id: format!("{AWALAN_ID}{a}"),
        })
        .collect();
    teratas(semua)
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn jalur_rute_dikenali() {
        let exe = r"C:\Users\A\Programs\KumiDeck\KumiDeck.exe";
        assert!(jalur_sama(
            r"\Device\HarddiskVolume4\Users\a\Programs\KumiDeck\kumideck.exe",
            exe
        ));
        assert!(!jalur_sama(
            r"\Device\HarddiskVolume4\Lain\KumiDeck.exe",
            exe
        ));
        assert!(!jalur_sama("", exe));
    }

    #[test]
    fn perangkat_utama_menurut_catatan() {
        let p = |id: &str, dipilih: &[u16], tingkat| Peringkat {
            id: id.into(),
            dipilih: dipilih.to_vec(),
            tingkat,
        };
        assert_eq!(teratas(vec![]), None);
        assert_eq!(
            teratas(vec![p("a", &[], 82), p("b", &[], 253), p("c", &[], 0)]).as_deref(),
            Some("b")
        );
        let lama = [2025, 12, 31, 9, 0, 0, 0];
        let baru = [2026, 1, 2, 8, 0, 0, 0];
        assert_eq!(
            teratas(vec![p("a", &lama, 253), p("b", &baru, 5), p("c", &[], 300)]).as_deref(),
            Some("b")
        );
    }

    #[test]
    fn hanya_campuran_wave_link_yang_bukan_mikrofon() {
        assert!(campuran("Personal Mix (Elgato Virtual Audio)"));
        assert!(!campuran("Mic 1 (Elgato Virtual Audio)"));
        assert!(!campuran("Microphone (Mix USB)"));
    }

    #[test]
    fn proses_wave_link_dibedakan_dari_layanannya() {
        assert!(proses_wave_link("Elgato.WaveLink.exe"));
        assert!(!proses_wave_link("WavelinkSEService.exe"));
        assert!(!proses_wave_link("Spotify.exe"));
    }

    /// Tanpa arahan, hasil registry harus sama dengan jawaban Windows. Dilewati
    /// di komputer tanpa perangkat suara (mis. mesin CI).
    #[test]
    fn registry_sepakat_dengan_windows() {
        if diarahkan() {
            return;
        }
        let Some(d) = pencacah()
            .ok()
            .and_then(|p| unsafe { p.GetDefaultAudioEndpoint(eRender, eConsole).ok() })
        else {
            return;
        };
        assert_eq!(utama_registry(), keluaran(&d).map(|k| k.id));
    }
}
