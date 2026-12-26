//! Buka berkas/URL, jalankan skrip, tindakan jendela, dan daya.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::process::Command;

use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR, MONITORINFO,
    MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowRect, IsZoomed, PostMessageW, SetWindowPos, ShowWindow, SWP_NOACTIVATE, SWP_NOZORDER,
    SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, SW_SHOWNORMAL, WM_CLOSE,
};

pub fn wide(teks: &str) -> Vec<u16> {
    OsStr::new(teks).encode_wide().chain(Some(0)).collect()
}

/// Apakah proses dengan nama itu sedang berjalan? Dipakai syarat `proses`.
pub fn berjalan(cari: &str) -> bool {
    use windows::Win32::System::ProcessStatus::K32EnumProcesses;
    let cari = cari.trim().to_lowercase();
    if cari.is_empty() {
        return true;
    }
    let target = if cari.ends_with(".exe") {
        cari
    } else {
        format!("{cari}.exe")
    };
    let mut pids = vec![0u32; 4096];
    let mut perlu = 0u32;
    let ok = unsafe {
        K32EnumProcesses(
            pids.as_mut_ptr(),
            std::mem::size_of_val(pids.as_slice()) as u32,
            &mut perlu,
        )
    };
    if !ok.as_bool() {
        return false;
    }
    pids.truncate(perlu as usize / std::mem::size_of::<u32>());
    pids.iter().any(|pid| nama(*pid).to_lowercase() == target)
}

/// Nama exe pemilik proses, mis. `Code.exe`.
pub fn nama(pid: u32) -> String {
    match pid {
        0 => return "System Idle Process".into(),
        4 => return "System".into(),
        _ => {}
    }
    let jalur = unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return "Tidak diketahui".into();
        };
        let mut buf = [0u16; 1024];
        let mut n = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n);
        let _ = CloseHandle(h);
        if ok.is_err() {
            return "Tidak diketahui".into();
        }
        String::from_utf16_lossy(&buf[..n as usize])
    };
    jalur
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(&jalur)
        .to_string()
}

/// `%VARIABEL%`, `~`, dan tanda kutip pembungkus.
pub fn perluas(teks: &str) -> String {
    use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
    let teks = teks.trim();
    let teks = teks
        .strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .unwrap_or(teks);
    let teks = match teks.strip_prefix('~') {
        Some(sisa) if sisa.is_empty() || sisa.starts_with(['\\', '/']) => {
            format!("%USERPROFILE%{sisa}")
        }
        _ => teks.to_string(),
    };
    let sumber = wide(&teks);
    let mut buf = vec![0u16; 4096];
    let n = unsafe { ExpandEnvironmentStringsW(PCWSTR(sumber.as_ptr()), Some(&mut buf)) } as usize;
    if n == 0 || n > buf.len() {
        return teks;
    }
    String::from_utf16_lossy(&buf[..n - 1])
}

/// Buka URL, folder, dokumen, atau aplikasi.
pub fn buka(target: &str, args: Option<&str>) -> Result<(), String> {
    let target = perluas(target);
    if target.is_empty() {
        return Err("Belum ada yang dipilih untuk dibuka.".into());
    }
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
        );
    }
    let berkas = wide(&target);
    let args = args
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .map(|a| wide(&perluas(a)));
    /* Banyak program mencari berkasnya di folder kerja. */
    let folder = Path::new(&target)
        .is_file()
        .then(|| Path::new(&target).parent())
        .flatten()
        .map(|p| wide(&p.to_string_lossy()));
    let ptr = |v: &Option<Vec<u16>>| v.as_ref().map_or(PCWSTR::null(), |v| PCWSTR(v.as_ptr()));
    let hasil = unsafe {
        ShellExecuteW(
            None,
            PCWSTR::null(),
            PCWSTR(berkas.as_ptr()),
            ptr(&args),
            ptr(&folder),
            SW_SHOWNORMAL,
        )
    };
    match hasil.0 as isize {
        n if n > 32 => Ok(()),
        2 | 3 => Err(format!("{target} tidak ditemukan.")),
        5 => Err(format!("Windows menolak membuka {target}.")),
        31 => Err(format!("Belum ada aplikasi untuk membuka {target}.")),
        _ => Err(format!("{target} tidak bisa dibuka.")),
    }
}

/// Pecah argumen seperti baris perintah: kutip ganda menjaga spasi.
pub fn pecah_argumen(teks: &str) -> Vec<String> {
    let mut hasil = Vec::new();
    let mut kini = String::new();
    let (mut dalam, mut ada) = (false, false);
    for c in teks.chars() {
        match c {
            '"' => {
                dalam = !dalam;
                ada = true;
            }
            c if c.is_whitespace() && !dalam => {
                if ada {
                    hasil.push(std::mem::take(&mut kini));
                    ada = false;
                }
            }
            c => {
                kini.push(c);
                ada = true;
            }
        }
    }
    if ada {
        hasil.push(kini);
    }
    hasil
}

pub fn jalankan_skrip(target: &str, args: Option<&str>) -> Result<(), String> {
    let target = perluas(target);
    if target.is_empty() {
        return Err("Berkas skrip belum dipilih.".into());
    }
    let jalur = Path::new(&target);
    if !jalur.is_file() {
        return Err(format!("Berkas skrip tidak ditemukan: {target}"));
    }
    let ext = jalur
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let mut cmd = match ext.as_str() {
        "exe" | "com" | "bat" | "cmd" => Command::new(jalur),
        "ps1" => {
            let mut c = Command::new("powershell.exe");
            c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
                .arg(jalur);
            c
        }
        "vbs" | "js" | "wsf" => {
            let mut c = Command::new("wscript.exe");
            c.arg(jalur);
            c
        }
        "py" | "pyw" => {
            let mut c = Command::new("py.exe");
            c.arg(jalur);
            c
        }
        _ => return Err(
            "Jenis berkas ini tidak bisa dijalankan. Pakai .ps1, .bat, .cmd, .exe, .vbs, atau .py."
                .into(),
        ),
    };
    cmd.args(pecah_argumen(args.unwrap_or("")));
    if let Some(folder) = jalur.parent().filter(|p| p.is_dir()) {
        cmd.current_dir(folder);
    }
    if !matches!(ext.as_str(), "exe" | "com") {
        crate::core::tanpa_jendela(&mut cmd);
    }
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("Skrip gagal dijalankan: {e}"))
}

/* ----------------------------------------------------------------- jendela --- */

fn area_kerja(m: HMONITOR) -> Option<RECT> {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetMonitorInfoW(m, &mut info) }
        .as_bool()
        .then_some(info.rcWork)
}

pub fn semua_area_kerja() -> Vec<RECT> {
    unsafe extern "system" fn kumpulkan(
        m: HMONITOR,
        _: HDC,
        _: *mut RECT,
        l: LPARAM,
    ) -> windows::core::BOOL {
        let daftar = &mut *(l.0 as *mut Vec<RECT>);
        daftar.extend(area_kerja(m));
        true.into()
    }
    let mut daftar: Vec<RECT> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(kumpulkan),
            LPARAM(&mut daftar as *mut _ as isize),
        );
    }
    daftar.sort_by_key(|r| (r.left, r.top));
    daftar
}

fn letakkan(h: HWND, x: i32, y: i32, w: i32, t: i32) -> Result<(), String> {
    unsafe {
        if IsZoomed(h).as_bool() {
            let _ = ShowWindow(h, SW_RESTORE);
        }
        SetWindowPos(h, None, x, y, w, t, SWP_NOZORDER | SWP_NOACTIVATE)
            .map_err(|e| format!("Jendela tidak bisa dipindah: {e}"))
    }
}

pub fn jendela(perintah: &str) -> Result<(), String> {
    use super::keys::hotkey;
    match perintah {
        "task-view" => return hotkey("win+tab"),
        "tampilkan-desktop" => return hotkey("win+d"),
        _ => {}
    }
    let h = super::depan::tujuan().ok_or("Tidak ada jendela yang sedang dipakai.")?;
    let area = || {
        area_kerja(unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) })
            .ok_or_else(|| "Monitor tidak terbaca.".to_string())
    };
    unsafe {
        match perintah {
            "" | "minimize" => {
                let _ = ShowWindow(h, SW_MINIMIZE);
            }
            "maximize" => {
                let _ = ShowWindow(h, SW_MAXIMIZE);
            }
            "restore" => {
                let _ = ShowWindow(h, SW_RESTORE);
            }
            "kiri" => {
                let r = area()?;
                letakkan(h, r.left, r.top, (r.right - r.left) / 2, r.bottom - r.top)?;
            }
            "kanan" => {
                let r = area()?;
                let w = (r.right - r.left) / 2;
                letakkan(h, r.right - w, r.top, w, r.bottom - r.top)?;
            }
            "monitor-berikut" => {
                let layar = semua_area_kerja();
                if layar.len() < 2 {
                    return Err("Hanya ada satu monitor.".into());
                }
                let kini = area()?;
                let i = layar.iter().position(|r| *r == kini).unwrap_or(0);
                let tuju = layar[(i + 1) % layar.len()];
                let penuh = IsZoomed(h).as_bool();
                let mut r = RECT::default();
                GetWindowRect(h, &mut r).map_err(|e| e.to_string())?;
                let (w, t) = (
                    (r.right - r.left).min(tuju.right - tuju.left),
                    (r.bottom - r.top).min(tuju.bottom - tuju.top),
                );
                let p = POINT {
                    x: tuju.left + ((tuju.right - tuju.left) - w) / 2,
                    y: tuju.top + ((tuju.bottom - tuju.top) - t) / 2,
                };
                letakkan(h, p.x, p.y, w, t)?;
                if penuh {
                    let _ = ShowWindow(h, SW_MAXIMIZE);
                }
            }
            "tutup-jendela" => PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0))
                .map_err(|e| format!("Jendela tidak bisa ditutup: {e}"))?,
            lain => return Err(format!("Perintah jendela \"{lain}\" tidak dikenal.")),
        }
    }
    Ok(())
}

/* -------------------------------------------------------------------- daya --- */

pub fn daya(perintah: &str) -> Result<(), String> {
    use windows::Win32::System::Power::SetSuspendState;
    use windows::Win32::System::Shutdown::LockWorkStation;
    match perintah {
        "" | "kunci" => unsafe { LockWorkStation() }.map_err(|e| format!("Kunci layar gagal: {e}")),
        "tidur" => {
            unsafe { SetSuspendState(false, false, false) };
            Ok(())
        }
        /* Jeda lima detik memberi waktu untuk membatalkan salah tekan. */
        "restart" => shutdown(&["/r", "/t", "5"]),
        "matikan" => shutdown(&["/s", "/t", "5"]),
        "batal" => shutdown(&["/a"]),
        lain => Err(format!("Perintah daya \"{lain}\" tidak dikenal.")),
    }
}

fn shutdown(args: &[&str]) -> Result<(), String> {
    let mut cmd = Command::new("shutdown.exe");
    cmd.args(args);
    crate::core::tanpa_jendela(&mut cmd);
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("Perintah daya gagal: {e}"))
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn argumen_berkutip() {
        assert_eq!(
            pecah_argumen(r#"-n "nama saya" --kosong "" x"#),
            vec!["-n", "nama saya", "--kosong", "", "x"]
        );
        assert!(pecah_argumen("  ").is_empty());
    }

    #[test]
    fn jalur_diperluas() {
        let rumah = std::env::var("USERPROFILE").unwrap();
        assert_eq!(perluas("~\\Unduhan"), format!("{rumah}\\Unduhan"));
        assert_eq!(perluas("\"%USERPROFILE%\""), rumah);
        assert_eq!(perluas("~aneh"), "~aneh");
    }

    #[test]
    fn skrip_powershell_dan_batch_jalan() {
        let dir = std::env::temp_dir().join(format!("kd skrip {}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        for (nama, isi) in [
            (
                "a.ps1",
                "Set-Content -Path \"$PSScriptRoot\\a.txt\" -Value $args[0]",
            ),
            ("b.bat", "@echo off\r\necho %~1>\"%~dp0b.txt\"\r\n"),
        ] {
            let f = dir.join(nama);
            std::fs::write(&f, isi).unwrap();
            jalankan_skrip(&f.to_string_lossy(), Some("\"dua kata\"")).unwrap();
        }
        let batas = std::time::Instant::now() + std::time::Duration::from_secs(20);
        for nama in ["a.txt", "b.txt"] {
            loop {
                let isi = std::fs::read_to_string(dir.join(nama)).unwrap_or_default();
                if isi.trim() == "dua kata" {
                    break;
                }
                assert!(std::time::Instant::now() < batas, "{nama}: {isi:?}");
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn skrip_hilang_ditolak() {
        assert!(jalankan_skrip("C:\\tidak-ada\\x.ps1", None).is_err());
    }
}
