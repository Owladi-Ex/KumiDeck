//! Kotak "Pilih berkas" Windows untuk kolom jalur di editor.

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::ERROR_CANCELLED;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

/// `Ok(None)` berarti pengguna menutup kotaknya tanpa memilih.
pub fn pilih(jenis: &str) -> Result<Option<String>, String> {
    let saring: (PCWSTR, PCWSTR) = match jenis {
        "skrip" => (
            w!("Skrip dan program"),
            w!("*.ps1;*.bat;*.cmd;*.exe;*.vbs;*.py"),
        ),
        "suara" => (w!("Suara"), w!("*.mp3;*.wav;*.m4a;*.ogg;*.flac;*.aac")),
        _ => (w!("Semua berkas"), w!("*.*")),
    };
    let galat = |e: windows::core::Error| format!("Kotak pilih berkas gagal dibuka: {e}");
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let d: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL).map_err(galat)?;
        let mut opsi = d.GetOptions().map_err(galat)? | FOS_FORCEFILESYSTEM;
        if jenis == "folder" {
            opsi |= FOS_PICKFOLDERS;
        } else {
            d.SetFileTypes(&[COMDLG_FILTERSPEC {
                pszName: saring.0,
                pszSpec: saring.1,
            }])
            .map_err(galat)?;
        }
        d.SetOptions(opsi).map_err(galat)?;
        if let Err(e) = d.Show(Some(GetForegroundWindow())) {
            return if e.code() == ERROR_CANCELLED.to_hresult() {
                Ok(None)
            } else {
                Err(galat(e))
            };
        }
        let nama = d
            .GetResult()
            .and_then(|i| i.GetDisplayName(SIGDN_FILESYSPATH))
            .map_err(galat)?;
        let teks = nama.to_string().unwrap_or_default();
        CoTaskMemFree(Some(nama.0 as *const _));
        Ok(Some(teks))
    }
}
