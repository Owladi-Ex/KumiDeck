//! Syarat tombol: jam, hari, proses, mikrofon, jaringan, dan halaman.

use crate::data::models::{Halaman, Kondisi};

/// `Err` berisi alasan yang ditampilkan ke pengguna.
pub fn terpenuhi(kondisi: &Kondisi, halaman: &Halaman) -> Result<(), String> {
    let jenis = kondisi.jenis.trim().to_lowercase();
    let nilai = kondisi.nilai.trim().to_lowercase();
    let ok = match jenis.as_str() {
        "jam" => dalam_rentang(&nilai, menit_sekarang()),
        "hari" => hari_cocok(&nilai, crate::core::waktu::lokal().day_of_week as i64),
        "proses" => super::proses::berjalan(&nilai),
        "mikrofon" => match (super::audio::mikrofon_senyap(), nilai.as_str()) {
            (Some(s), "mati" | "senyap" | "mute") => s,
            (Some(s), "hidup" | "nyala") => !s,
            _ => true,
        },
        "jaringan" => jaringan_cocok(&nilai),
        "halaman" => halaman.name.trim().to_lowercase() == nilai || halaman.id == nilai,
        _ => true,
    };
    if ok {
        return Ok(());
    }
    let nilai = kondisi.nilai.trim();
    Err(match jenis.as_str() {
        "jam" => format!("Tombol ini hanya jalan pada jam {nilai}."),
        "hari" => format!("Tombol ini hanya jalan pada hari {nilai}."),
        "proses" => format!("Tombol ini hanya jalan saat {nilai} terbuka."),
        "mikrofon" => format!("Tombol ini hanya jalan saat mikrofon {nilai}."),
        "jaringan" => format!("Tombol ini hanya jalan di jaringan {nilai}."),
        _ => "Syarat tombol ini belum terpenuhi.".into(),
    })
}

fn menit_sekarang() -> i64 {
    let t = crate::core::waktu::lokal();
    t.hour as i64 * 60 + t.minute as i64
}

fn menit_dari(teks: &str) -> Option<i64> {
    let (j, m) = teks.trim().split_once(':')?;
    let j: i64 = j.trim().parse().ok()?;
    let m: i64 = m.trim().parse().ok()?;
    if !(0..24).contains(&j) || !(0..60).contains(&m) {
        return None;
    }
    Some(j * 60 + m)
}

fn dalam_rentang(nilai: &str, kini: i64) -> bool {
    let Some((a, b)) = nilai.split_once('-') else {
        return true;
    };
    let (Some(mulai), Some(selesai)) = (menit_dari(a), menit_dari(b)) else {
        return true;
    };
    if mulai <= selesai {
        kini >= mulai && kini < selesai
    } else {
        /* Lewat tengah malam, mis. 22:00-06:00. */
        kini >= mulai || kini < selesai
    }
}

fn indeks_hari(nama: &str) -> Option<i64> {
    let daftar = [
        "minggu", "senin", "selasa", "rabu", "kamis", "jumat", "sabtu",
    ];
    daftar.iter().position(|d| *d == nama).map(|i| i as i64)
}

/// `kini`: 0 = Minggu, seperti Windows.
fn hari_cocok(nilai: &str, kini: i64) -> bool {
    if nilai.is_empty() {
        return true;
    }
    if nilai == "hari-kerja" || nilai == "kerja" {
        return (1..=5).contains(&kini);
    }
    if nilai == "akhir-pekan" || nilai == "weekend" {
        return kini == 0 || kini == 6;
    }
    if let Some((a, b)) = nilai.split_once('-') {
        if let (Some(awal), Some(akhir)) = (indeks_hari(a.trim()), indeks_hari(b.trim())) {
            return if awal <= akhir {
                (awal..=akhir).contains(&kini)
            } else {
                kini >= awal || kini <= akhir
            };
        }
    }
    nilai
        .split(',')
        .filter_map(|d| indeks_hari(d.trim()))
        .any(|d| d == kini)
}

fn jaringan_cocok(nilai: &str) -> bool {
    if nilai.is_empty() {
        return true;
    }
    if nilai == "kabel" || nilai == "ethernet" {
        use windows::Win32::NetworkManagement::IpHelper::{
            GetAdaptersAddresses, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER,
            GAA_FLAG_SKIP_MULTICAST, IP_ADAPTER_ADDRESSES_LH,
        };
        let mut ukuran = 16 * 1024u32;
        let mut buf = vec![0u8; ukuran as usize];
        unsafe {
            let kode = GetAdaptersAddresses(
                0,
                GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_DNS_SERVER | GAA_FLAG_SKIP_MULTICAST,
                None,
                Some(buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH),
                &mut ukuran,
            );
            if kode != 0 {
                return false;
            }
            let mut kini = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
            while !kini.is_null() {
                let a = &*kini;
                if a.OperStatus == windows::Win32::NetworkManagement::Ndis::IF_OPER_STATUS(1)
                    && a.IfType != 71
                    && !a.FirstUnicastAddress.is_null()
                {
                    return true;
                }
                kini = a.Next;
            }
        }
        return false;
    }

    /* Cari SSID lewat netsh; hanya dipakai saat tombol bersyarat ditekan. */
    let mut netsh = std::process::Command::new("netsh");
    netsh.args(["wlan", "show", "interfaces"]);
    crate::core::tanpa_jendela(&mut netsh);
    let keluaran = netsh.output();
    match keluaran {
        Ok(o) => String::from_utf8_lossy(&o.stdout)
            .lines()
            .filter(|l| l.trim_start().to_lowercase().starts_with("ssid"))
            .any(|l| {
                l.split_once(':')
                    .map(|(_, v)| v.trim().to_lowercase().contains(nilai))
                    .unwrap_or(false)
            }),
        Err(_) => false,
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn rentang_jam() {
        assert!(dalam_rentang("08:00-17:00", 9 * 60));
        assert!(!dalam_rentang("08:00-17:00", 17 * 60));
        assert!(dalam_rentang("22:00-06:00", 60));
        assert!(dalam_rentang("22:00-06:00", 23 * 60));
        assert!(!dalam_rentang("22:00-06:00", 12 * 60));
    }

    #[test]
    fn hari() {
        assert!(hari_cocok("hari-kerja", 1));
        assert!(!hari_cocok("hari-kerja", 0));
        assert!(hari_cocok("akhir-pekan", 6));
        assert!(hari_cocok("jumat-minggu", 0));
        assert!(hari_cocok("senin, rabu", 3));
        assert!(!hari_cocok("senin, rabu", 2));
    }
}
