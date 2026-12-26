//! Jendela yang sedang dipakai pengguna.
//!
//! Saat tombol papan diklik di desktop, jendela depan adalah KumiDeck sendiri.
//! Pintasan, ketikan, dan perintah jendela harus sampai ke aplikasi yang tadi
//! dipakai, jadi jendela luar terakhir diingat di sini.

use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
    IsWindow, IsWindowVisible, SetForegroundWindow,
};

static TERAKHIR: AtomicIsize = AtomicIsize::new(0);

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Jendela {
    pub proses: String,
    pub judul: String,
}

fn pid(h: HWND) -> u32 {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
    pid
}

fn milik_sendiri(h: HWND) -> bool {
    pid(h) == std::process::id()
}

/// Bilah tugas, desktop, dan menu Mulai bukan tujuan ketikan.
fn cangkang(h: HWND) -> bool {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut buf) };
    let kelas = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
    matches!(
        kelas.as_str(),
        "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Progman"
            | "WorkerW"
            | "XamlExplorerHostIslandWindow"
    )
}

/// Ingat jendela depan kalau bukan milik KumiDeck. Dipanggil berkala.
pub fn catat() {
    let h = unsafe { GetForegroundWindow() };
    if !h.0.is_null() && !milik_sendiri(h) && !cangkang(h) {
        TERAKHIR.store(h.0 as isize, Ordering::Relaxed);
    }
}

/// Jendela tujuan aksi: jendela depan, atau jendela luar terakhir kalau yang
/// di depan adalah KumiDeck sendiri.
pub fn tujuan() -> Option<HWND> {
    let depan = unsafe { GetForegroundWindow() };
    if !depan.0.is_null() && !milik_sendiri(depan) {
        return Some(depan);
    }
    let lama = HWND(TERAKHIR.load(Ordering::Relaxed) as *mut _);
    let ada = !lama.0.is_null()
        && unsafe { IsWindow(Some(lama)).as_bool() && IsWindowVisible(lama).as_bool() };
    ada.then_some(lama)
}

/// Kembalikan fokus ke jendela pengguna sebelum mengirim tombol. Tidak berbuat
/// apa-apa kalau jendela itu memang sudah di depan.
pub fn fokuskan() -> Option<HWND> {
    let h = tujuan()?;
    unsafe {
        if GetForegroundWindow() == h {
            return Some(h);
        }
        /* Jendela yang diminimalkan sengaja disembunyikan pengguna. */
        if IsIconic(h).as_bool() {
            return None;
        }
        let _ = SetForegroundWindow(h);
        let batas = Instant::now() + Duration::from_millis(400);
        while Instant::now() < batas {
            if GetForegroundWindow() == h {
                /* Aplikasi butuh sesaat untuk memindahkan fokus ke kolomnya. */
                std::thread::sleep(Duration::from_millis(60));
                return Some(h);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    None
}

pub fn info() -> Option<Jendela> {
    let h = tujuan()?;
    let mut buf = [0u16; 512];
    let n = unsafe { GetWindowTextW(h, &mut buf) };
    Some(Jendela {
        proses: super::proses::nama(pid(h)),
        judul: String::from_utf16_lossy(&buf[..n.max(0) as usize]),
    })
}

/// Cocokkan jendela dengan syarat. Bidang kosong berarti "apa saja".
pub fn cocok(j: &Jendela, proses: &str, jendela: &str) -> bool {
    let polos = |s: &str| {
        let s = s.trim().to_lowercase();
        s.strip_suffix(".exe").map(str::to_string).unwrap_or(s)
    };
    let p = polos(proses);
    let judul = jendela.trim().to_lowercase();
    (p.is_empty() || polos(&j.proses) == p)
        && (judul.is_empty() || j.judul.to_lowercase().contains(&judul))
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn syarat_jendela() {
        let j = Jendela {
            proses: "Code.exe".into(),
            judul: "main.rs - KumiDeck".into(),
        };
        assert!(cocok(&j, "code", ""));
        assert!(cocok(&j, "CODE.EXE", "kumideck"));
        assert!(cocok(&j, "", ""));
        assert!(!cocok(&j, "chrome", ""));
        assert!(!cocok(&j, "code", "spotify"));
    }
}
