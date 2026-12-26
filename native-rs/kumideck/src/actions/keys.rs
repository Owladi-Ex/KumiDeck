//! Kirim tombol dan teks ke jendela yang sedang aktif lewat SendInput.

use std::thread::sleep;
use std::time::Duration;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    MapVirtualKeyW, SendInput, VkKeyScanW, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYBD_EVENT_FLAGS, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC,
    VIRTUAL_KEY,
};

const CTRL: u16 = 0x11;
const SHIFT: u16 = 0x10;
const ALT: u16 = 0x12;
const WIN: u16 = 0x5B;

/// Tombol yang harus membawa bendera "extended", kalau tidak Windows
/// membacanya sebagai tombol numpad.
fn extended(vk: u16) -> bool {
    matches!(vk, 0x21..=0x28 | 0x2C..=0x2E | 0x5B..=0x5D | 0x6F | 0x90 | 0xA3 | 0xA5..=0xB7)
}

fn masukan(vk: u16, scan: u16, bendera: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                wScan: scan,
                dwFlags: bendera,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn kirim(daftar: &[INPUT]) -> Result<(), String> {
    let n = unsafe { SendInput(daftar, std::mem::size_of::<INPUT>() as i32) };
    if n as usize == daftar.len() {
        Ok(())
    } else {
        Err("Windows menolak kiriman tombol. Jendela tujuan mungkin berjalan sebagai administrator.".into())
    }
}

fn tombol(vk: u16, lepas: bool) -> INPUT {
    let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16;
    let mut b = KEYBD_EVENT_FLAGS(0);
    if extended(vk) {
        b |= KEYEVENTF_EXTENDEDKEY;
    }
    if lepas {
        b |= KEYEVENTF_KEYUP;
    }
    masukan(vk, scan, b)
}

fn kode(nama: &str) -> Option<Vec<u16>> {
    let n = nama.trim().to_lowercase();
    let satu = match n.as_str() {
        "ctrl" | "control" => CTRL,
        "shift" => SHIFT,
        "alt" => ALT,
        "win" | "meta" | "super" => WIN,
        "enter" | "return" => 0x0D,
        "tab" => 0x09,
        "esc" | "escape" => 0x1B,
        "space" | "spasi" => 0x20,
        "backspace" => 0x08,
        "delete" | "del" => 0x2E,
        "insert" | "ins" => 0x2D,
        "home" => 0x24,
        "end" => 0x23,
        "pageup" | "pgup" => 0x21,
        "pagedown" | "pgdn" => 0x22,
        "left" | "kiri" => 0x25,
        "up" | "atas" => 0x26,
        "right" | "kanan" => 0x27,
        "down" | "bawah" => 0x28,
        "capslock" => 0x14,
        "numlock" => 0x90,
        "scrolllock" => 0x91,
        "pause" => 0x13,
        "printscreen" | "prtsc" => 0x2C,
        "menu" | "apps" => 0x5D,
        "plus" => 0xBB,
        "minus" => 0xBD,
        "koma" | "comma" => 0xBC,
        "titik" | "period" => 0xBE,
        "num*" | "multiply" => 0x6A,
        "num+" | "add" => 0x6B,
        "num-" | "subtract" => 0x6D,
        "num." | "decimal" => 0x6E,
        "num/" | "divide" => 0x6F,
        "playpause" | "media-play" => 0xB3,
        "next" | "media-next" => 0xB0,
        "prev" | "media-prev" => 0xB1,
        "mute" | "volume-mute" => 0xAD,
        "volup" | "volume-up" => 0xAF,
        "voldown" | "volume-down" => 0xAE,
        _ => {
            if let Some(no) = n.strip_prefix('f').and_then(|s| s.parse::<u16>().ok()) {
                return (1..=24).contains(&no).then(|| vec![0x6F + no]);
            }
            if let Some(no) = n.strip_prefix("num").and_then(|s| s.parse::<u16>().ok()) {
                return (no <= 9).then(|| vec![0x60 + no]);
            }
            let mut huruf = n.chars();
            return match (huruf.next(), huruf.next()) {
                (Some(c), None) => kode_karakter(c),
                _ => None,
            };
        }
    };
    Some(vec![satu])
}

fn kode_karakter(c: char) -> Option<Vec<u16>> {
    let hasil = unsafe { VkKeyScanW(u16::try_from(c as u32).ok()?) };
    if hasil == -1 {
        return None;
    }
    let bantu = hasil >> 8;
    let mut urutan = Vec::new();
    for (bit, vk) in [(1, SHIFT), (2, CTRL), (4, ALT)] {
        if bantu & bit != 0 {
            urutan.push(vk);
        }
    }
    urutan.push((hasil & 0xFF) as u16);
    Some(urutan)
}

/// `ctrl+shift+esc` menjadi deretan kode tombol, atau alasan kenapa tidak bisa.
pub fn urai(combo: &str) -> Result<Vec<u16>, String> {
    /* "ctrl++" berarti ctrl dan tombol plus. */
    let rapi = combo.trim().replace("++", "+plus");
    let rapi = if rapi == "+" { "plus".into() } else { rapi };
    let bagian: Vec<&str> = rapi.split('+').filter(|b| !b.trim().is_empty()).collect();
    if bagian.is_empty() {
        return Err("Pintasan belum diisi.".into());
    }
    let mut urutan: Vec<u16> = Vec::new();
    for b in bagian {
        let vk = kode(b).ok_or_else(|| format!("Tombol \"{}\" tidak dikenal.", b.trim()))?;
        for v in vk {
            if !urutan.contains(&v) {
                urutan.push(v);
            }
        }
    }
    Ok(urutan)
}

pub fn hotkey(combo: &str) -> Result<(), String> {
    let urutan = urai(combo)?;
    /* Windows mengabaikan Win+L buatan program; ini jalur resminya. */
    if urutan == [WIN, 0x4C] {
        return super::proses::daya("kunci");
    }
    let mut hasil = Ok(());
    let mut turun = Vec::new();
    for vk in &urutan {
        hasil = kirim(&[tombol(*vk, false)]);
        if hasil.is_err() {
            break;
        }
        turun.push(*vk);
        sleep(Duration::from_millis(12));
    }
    /* Yang sudah ditekan selalu dilepas, supaya Ctrl tidak tersangkut. */
    for vk in turun.iter().rev() {
        let _ = kirim(&[tombol(*vk, true)]);
        sleep(Duration::from_millis(8));
    }
    hasil
}

/// Ketik teks apa adanya, termasuk emoji. Baris baru dan tab jadi tombolnya.
pub fn ketik(teks: &str) -> Result<(), String> {
    if teks.is_empty() {
        return Err("Teks belum diisi.".into());
    }
    let teks = teks.replace("\r\n", "\n");
    let mut antre: Vec<INPUT> = Vec::new();
    for c in teks.chars() {
        match c {
            '\n' | '\r' => antre.extend([tombol(0x0D, false), tombol(0x0D, true)]),
            '\t' => antre.extend([tombol(0x09, false), tombol(0x09, true)]),
            _ => {
                let mut buf = [0u16; 2];
                for unit in c.encode_utf16(&mut buf) {
                    antre.push(masukan(0, *unit, KEYEVENTF_UNICODE));
                    antre.push(masukan(0, *unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
                }
            }
        }
        /* Beberapa aplikasi menjatuhkan huruf kalau semuanya datang sekaligus. */
        if antre.len() >= 32 {
            kirim(&antre)?;
            antre.clear();
            sleep(Duration::from_millis(8));
        }
    }
    if antre.is_empty() {
        Ok(())
    } else {
        kirim(&antre)
    }
}

pub fn tombol_media(cmd: &str) -> Result<(), String> {
    let vk = match cmd {
        "" | "playpause" => 0xB3,
        "next" => 0xB0,
        "prev" => 0xB1,
        "stop" => 0xB2,
        "mute" => 0xAD,
        "volup" => 0xAF,
        "voldown" => 0xAE,
        lain => return Err(format!("Perintah media \"{lain}\" tidak dikenal.")),
    };
    kirim(&[tombol(vk, false)])?;
    sleep(Duration::from_millis(30));
    kirim(&[tombol(vk, true)])
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn pintasan_terurai() {
        assert_eq!(urai("ctrl+shift+esc").unwrap(), vec![CTRL, SHIFT, 0x1B]);
        assert_eq!(urai("Win+Left").unwrap(), vec![WIN, 0x25]);
        assert_eq!(urai("f13").unwrap(), vec![0x7C]);
        assert_eq!(urai("num5").unwrap(), vec![0x65]);
        assert_eq!(urai("ctrl++").unwrap(), vec![CTRL, 0xBB]);
        assert!(urai("").is_err());
        assert!(urai("ctrl+ngawur").is_err());
        assert!(urai("f25").is_err());
    }

    #[test]
    fn panah_memakai_bendera_extended() {
        for vk in [0x25, 0x26, 0x27, 0x28, 0x2E, 0x24, 0xB3, WIN] {
            assert!(extended(vk), "{vk:#x}");
        }
        for vk in [CTRL, SHIFT, 0x41, 0x0D, 0x65] {
            assert!(!extended(vk), "{vk:#x}");
        }
    }
}
