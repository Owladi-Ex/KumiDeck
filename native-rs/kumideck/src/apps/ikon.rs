//! Ikon aplikasi sebagai PNG, lewat Shell Windows. Bekerja untuk `.exe`,
//! `.lnk`, folder, dokumen, dan aplikasi Store (`shell:AppsFolder\...`).

use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS, HBITMAP,
};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{
    IShellItem, IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK,
    SIIGBF_ICONONLY,
};

use crate::actions::proses::{perluas, wide};

const SISI: i32 = 96;

/// Nama pendek (`notepad`, `code`) dicari di PATH dan App Paths seperti Windows.
fn jalur_lengkap(target: &str) -> Option<String> {
    let t = perluas(target);
    if t.is_empty() {
        return None;
    }
    let kecil = t.to_lowercase();
    if kecil.starts_with("shell:") || std::path::Path::new(&t).exists() {
        return Some(t);
    }
    if t.contains(['\\', '/', ':']) {
        return None;
    }
    let exe = if kecil.ends_with(".exe") {
        t
    } else {
        format!("{t}.exe")
    };
    std::env::var_os("PATH")
        .iter()
        .flat_map(std::env::split_paths)
        .map(|d| d.join(&exe))
        .find(|p| p.exists())
        .map(|p| p.to_string_lossy().to_string())
}

pub fn png(target: &str) -> Option<Vec<u8>> {
    let jalur = wide(&jalur_lengkap(target)?);
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(jalur.as_ptr()), None).ok()?;
        let pabrik: IShellItemImageFactory = item.cast().ok()?;
        let gambar = pabrik
            .GetImage(
                SIZE { cx: SISI, cy: SISI },
                SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
            )
            .ok()?;
        let hasil = rgba(gambar);
        let _ = DeleteObject(gambar.into());
        let (w, h, piksel) = hasil?;
        sandi(w, h, &piksel)
    }
}

unsafe fn rgba(gambar: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    let mut info = BITMAP::default();
    let n = GetObjectW(
        gambar.into(),
        std::mem::size_of::<BITMAP>() as i32,
        Some(&mut info as *mut _ as *mut _),
    );
    let (w, h) = (info.bmWidth, info.bmHeight.abs());
    if n == 0 || w <= 0 || h <= 0 || w > 1024 || h > 1024 {
        return None;
    }
    let mut kepala = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            /* Negatif: baris pertama adalah baris paling atas. */
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut p = vec![0u8; (w * h * 4) as usize];
    let dc = GetDC(None);
    let baris = GetDIBits(
        dc,
        gambar,
        0,
        h as u32,
        Some(p.as_mut_ptr() as *mut _),
        &mut kepala,
        DIB_RGB_COLORS,
    );
    ReleaseDC(None, dc);
    if baris == 0 {
        return None;
    }
    let tembus = p.as_chunks::<4>().0.iter().any(|c| c[3] != 0);
    for c in p.as_chunks_mut::<4>().0 {
        c.swap(0, 2);
        match c[3] {
            _ if !tembus => c[3] = 255,
            0 | 255 => {}
            /* Shell memberi warna yang sudah dikali alfa; PNG butuh aslinya. */
            a => {
                for k in &mut c[..3] {
                    *k = ((*k as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8;
                }
            }
        }
    }
    Some((w as u32, h as u32, p))
}

fn sandi(w: u32, h: u32, piksel: &[u8]) -> Option<Vec<u8>> {
    let mut keluar = Vec::new();
    let mut e = png::Encoder::new(&mut keluar, w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let mut t = e.write_header().ok()?;
    t.write_image_data(piksel).ok()?;
    t.finish().ok()?;
    Some(keluar)
}

#[cfg(test)]
mod uji {
    #[test]
    fn ikon_program_bawaan() {
        let isi = super::png("notepad").expect("notepad punya ikon");
        assert!(isi.starts_with(b"\x89PNG"));
        assert!(isi.len() > 300);
        assert!(super::png("C:\\tidak\\ada.exe").is_none());
        assert!(super::png("").is_none());
    }
}
