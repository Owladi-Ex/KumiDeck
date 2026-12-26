//! Jendela KumiDeck: tao + WebView2 (wry), tanpa caption Windows.
//! Tombol jendela ada di dalam UI dan mengirim perintah lewat IPC.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Window, WindowBuilder};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WAIT_OBJECT_0, WPARAM};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Threading::{
    CreateEventW, OpenEventW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE, INFINITE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN,
};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, DispatchMessageW, PeekMessageW, TranslateMessage, ASFW_ANY, MSG,
    PM_REMOVE, WM_EXITSIZEMOVE, WM_HOTKEY,
};
use wry::{WebView, WebViewBuilder};

use crate::server::state::App;

/// Peristiwa dari thread di luar jendela.
#[derive(Debug, Clone)]
pub enum Pesan {
    Pintasan,
    Tampilkan,
    Tutup,
    Menu(String),
    SelesaiSeret,
}

const ID_PINTASAN: i32 = 0x4B44;

/// 32x32 RGBA dari `assets/icon.png`, ditanam supaya baki sistem tetap punya
/// ikon walau berkas gambar tidak ikut terpasang.
const IKON_TRAY: &[u8] = include_bytes!("../../../../assets/tray32.rgba");

/// Jendela tidak bisa lebih kecil dari ini; papan masih terbaca di batasnya.
const JENDELA_MIN: (f64, f64) = (720.0, 420.0);
const JENDELA_MAKS: (f64, f64) = (2400.0, 2000.0);
const JENDELA_AWAL: (f64, f64) = (1180.0, 760.0);

#[derive(Debug, Clone)]
struct Geometri {
    /// Posisi dalam piksel layar. `None` berarti biarkan di tengah.
    posisi: Option<(i32, i32)>,
    lebar: f64,
    tinggi: f64,
    maks: bool,
}

fn berkas_geometri(app: &App) -> std::path::PathBuf {
    app.paths.jendela().join("jendela.json")
}

fn muat_geometri(app: &App) -> Geometri {
    let v = std::fs::read_to_string(berkas_geometri(app))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .unwrap_or(Value::Null);
    let angka = |k: &str| v.get(k).and_then(Value::as_f64).filter(|n| n.is_finite());
    /* Sampai versi 2 posisi disimpan dalam satuan logis: tidak bisa dipakai di
    monitor dengan skala berbeda, jadi hanya ukurannya yang diambil. */
    Geometri {
        posisi: angka("px")
            .zip(angka("py"))
            .map(|(x, y)| (x as i32, y as i32)),
        lebar: angka("lebar")
            .unwrap_or(JENDELA_AWAL.0)
            .clamp(JENDELA_MIN.0, JENDELA_MAKS.0),
        tinggi: angka("tinggi")
            .unwrap_or(JENDELA_AWAL.1)
            .clamp(JENDELA_MIN.1, JENDELA_MAKS.1),
        maks: v.get("maks").and_then(Value::as_bool).unwrap_or(false),
    }
}

/// Bilah judul harus terjangkau: monitor kedua yang dicabut tidak boleh
/// membuat jendela hilang.
fn terjangkau(x: i32, y: i32, lebar: i32, area: &[(i32, i32, i32, i32)]) -> bool {
    area.iter().any(|(kiri, atas, kanan, bawah)| {
        let tampak = (x + lebar).min(*kanan) - x.max(*kiri);
        tampak >= 160 && y >= atas - 8 && y + 40 <= *bawah
    })
}

fn rapikan_posisi(w: &Window) {
    let area: Vec<_> = crate::actions::proses::semua_area_kerja()
        .iter()
        .map(|r| (r.left, r.top, r.right, r.bottom))
        .collect();
    let (Ok(p), ukuran) = (w.outer_position(), w.outer_size()) else {
        return;
    };
    if area.is_empty() || terjangkau(p.x, p.y, ukuran.width as i32, &area) {
        return;
    }
    let utama = area
        .iter()
        .find(|a| a.0 <= 0 && a.1 <= 0 && a.2 > 0)
        .unwrap_or(&area[0]);
    let x = utama.0 + (utama.2 - utama.0 - ukuran.width as i32).max(0) / 2;
    let y = utama.1 + (utama.3 - utama.1 - ukuran.height as i32).max(0) / 2;
    w.set_outer_position(PhysicalPosition::new(x, y));
}

fn simpan_geometri(app: &App, w: &Window) {
    /* Jendela yang diminimalkan dilaporkan di -32000,-32000. */
    if w.is_minimized() {
        return;
    }
    let berkas = berkas_geometri(app);
    let v = if w.is_maximized() {
        let mut lama = std::fs::read_to_string(&berkas)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({}));
        lama["maks"] = json!(true);
        lama
    } else {
        let Ok(p) = w.outer_position() else { return };
        /* Ukuran dalam, karena saat dimuat dipasang lewat `with_inner_size`. */
        let u = w.inner_size().to_logical::<f64>(w.scale_factor());
        json!({ "versi": 3, "px": p.x, "py": p.y, "lebar": u.width, "tinggi": u.height, "maks": false })
    };
    let teks = serde_json::to_string_pretty(&v).unwrap_or_default();
    if let Err(e) = crate::data::store::tulis_aman(&berkas, teks.as_bytes()) {
        crate::core::log::warn(&format!("ukuran jendela gagal disimpan: {e}"));
    }
}

/* -------------------------------------------------------- instance tunggal --- */

const NAMA_PANGGILAN: PCWSTR = w!("KumiDeck.Tampilkan");

/// Dipanggil instance kedua: minta instance pertama menampilkan jendelanya.
pub fn panggil_yang_sudah_jalan() {
    unsafe {
        /* Proses yang baru dibuka pengguna boleh mewariskan hak ke depan. */
        let _ = AllowSetForegroundWindow(ASFW_ANY);
        if let Ok(h) = OpenEventW(EVENT_MODIFY_STATE, false, NAMA_PANGGILAN) {
            let _ = SetEvent(h);
        }
    }
}

fn dengar_panggilan(proxy: EventLoopProxy<Pesan>) {
    std::thread::spawn(move || unsafe {
        let Ok(h) = CreateEventW(None, false, false, NAMA_PANGGILAN) else {
            return;
        };
        while WaitForSingleObject(h, INFINITE) == WAIT_OBJECT_0 {
            if proxy.send_event(Pesan::Tampilkan).is_err() {
                break;
            }
        }
    });
}

const SKRIP_JENDELA: &str = r#"
(() => {
  const pendengar = [];
  const jembatan = {
    postMessage: (m) => { try { window.ipc.postMessage(String(m)); } catch (e) {} },
    addEventListener: (t, f) => { if (t === 'message') pendengar.push(f); },
    __emit: (d) => pendengar.forEach((f) => { try { f({ data: d }); } catch (e) {} }),
    __siap: false
  };
  window.chrome = window.chrome || {};
  window.chrome.webview = window.chrome.webview || jembatan;
  window.__kdJendela = jembatan;
  window.addEventListener('DOMContentLoaded', () => {
    setTimeout(() => { try { jembatan.postMessage('siap'); } catch (e) {} }, 250);
  });
})();
"#;

unsafe extern "system" fn subclass_jendela(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _uid: usize,
    refdata: usize,
) -> LRESULT {
    if msg == WM_EXITSIZEMOVE {
        let proxy = &*(refdata as *const EventLoopProxy<Pesan>);
        let _ = proxy.send_event(Pesan::SelesaiSeret);
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

fn urai_pintasan(teks: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let mut mods = HOT_KEY_MODIFIERS(0);
    let mut vk = None;
    for bagian in teks.to_lowercase().split('+').map(str::trim) {
        match bagian {
            "ctrl" | "control" => mods |= MOD_CONTROL,
            "alt" => mods |= MOD_ALT,
            "shift" => mods |= MOD_SHIFT,
            "win" => mods |= MOD_WIN,
            "" => {}
            lain => {
                let kode = if lain.len() == 1 {
                    let c = lain.chars().next().unwrap().to_ascii_uppercase();
                    if c.is_ascii_alphanumeric() {
                        c as u32
                    } else {
                        return None;
                    }
                } else {
                    match lain {
                        "space" | "spasi" => 0x20,
                        "f1" => 0x70,
                        "f2" => 0x71,
                        "f3" => 0x72,
                        "f4" => 0x73,
                        "f5" => 0x74,
                        "f6" => 0x75,
                        "f7" => 0x76,
                        "f8" => 0x77,
                        "f9" => 0x78,
                        "f10" => 0x79,
                        "f11" => 0x7A,
                        "f12" => 0x7B,
                        _ => return None,
                    }
                };
                if vk.is_some() {
                    return None;
                }
                vk = Some(kode);
            }
        }
    }
    if mods.0 == 0 {
        return None;
    }
    vk.map(|v| (mods, v))
}

/// Pesan kosong berarti terpasang (atau memang tidak dipakai).
fn pasang_pintasan(teks: &str) -> String {
    if teks.is_empty() {
        return String::new();
    }
    match urai_pintasan(teks) {
        None => format!("Pintasan {teks} tidak dikenal."),
        Some((mods, vk)) => match unsafe { RegisterHotKey(None, ID_PINTASAN, mods, vk) } {
            Ok(()) => String::new(),
            Err(_) => format!("Pintasan {teks} sudah dipakai aplikasi lain."),
        },
    }
}

/// Thread pintasan global. Membaca setelan tiap 120 ms supaya perubahan di
/// layar Setelan langsung berlaku tanpa membuka ulang aplikasi.
fn mulai_pintasan(app: Arc<App>, proxy: EventLoopProxy<Pesan>) {
    std::thread::spawn(move || {
        let mut terpasang: Option<String> = None;
        loop {
            let ingin = app.store.deck().settings.pintasan.trim().to_lowercase();
            if terpasang.as_deref() != Some(ingin.as_str()) {
                if terpasang.is_some() {
                    let _ = unsafe { UnregisterHotKey(None, ID_PINTASAN) };
                }
                let galat = pasang_pintasan(&ingin);
                if !galat.is_empty() {
                    crate::core::log::warn(&galat);
                }
                let berubah = {
                    let mut lama = app.pintasan_galat.lock().unwrap();
                    let beda = *lama != galat;
                    *lama = galat;
                    beda
                };
                if berubah {
                    app.siar_state();
                }
                terpasang = Some(ingin);
            }

            unsafe {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    if msg.message == WM_HOTKEY {
                        let _ = proxy.send_event(Pesan::Pintasan);
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            std::thread::sleep(Duration::from_millis(120));
        }
    });
}

/// Salin teks ke clipboard Windows. Dipakai menu baki sistem.
fn salin_teks(teks: &str) {
    unsafe {
        if OpenClipboard(None).is_err() {
            return;
        }
        let _ = EmptyClipboard();
        let data: Vec<u16> = teks.encode_utf16().chain(std::iter::once(0)).collect();
        let bytes = data.len() * 2;
        if let Ok(handle) = GlobalAlloc(GMEM_MOVEABLE, bytes) {
            let ptr = GlobalLock(handle);
            if !ptr.is_null() {
                std::ptr::copy_nonoverlapping(data.as_ptr() as *const u8, ptr as *mut u8, bytes);
                let _ = GlobalUnlock(handle);
                // CF_UNICODETEXT = 13
                let _ = SetClipboardData(13, Some(windows::Win32::Foundation::HANDLE(handle.0)));
            }
        }
        let _ = CloseClipboard();
    }
}

/// Ikon baki sistem: menu Buka, Buka di peramban, Salin tautan Remote, Keluar.
fn siapkan_tray(proxy: EventLoopProxy<Pesan>) -> Option<TrayIcon> {
    let buka = MenuItem::with_id("buka", "Buka KumiDeck", true, None);
    let peramban = MenuItem::with_id("peramban", "Buka di peramban", true, None);
    let salin = MenuItem::with_id("salin", "Salin tautan Remote", true, None);
    let keluar = MenuItem::with_id("keluar", "Keluar", true, None);
    let pisah = PredefinedMenuItem::separator();
    let menu = Menu::new();
    menu.append_items(&[&buka, &peramban, &salin, &pisah, &keluar])
        .ok()?;
    let ikon = Icon::from_rgba(IKON_TRAY.to_vec(), 32, 32).ok()?;
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_icon(ikon)
        .with_tooltip("KumiDeck")
        .build()
        .ok()?;
    // Menu dan klik ikon dikirim lewat kanal global; teruskan ke thread jendela.
    let proxy_klik = proxy.clone();
    std::thread::spawn(move || {
        while let Ok(ev) = TrayIconEvent::receiver().recv() {
            let klik = matches!(
                ev,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            );
            if klik && proxy_klik.send_event(Pesan::Tampilkan).is_err() {
                break;
            }
        }
    });
    std::thread::spawn(move || {
        while let Ok(ev) = MenuEvent::receiver().recv() {
            if proxy.send_event(Pesan::Menu(ev.id.0)).is_err() {
                break;
            }
        }
    });
    Some(tray)
}

fn tampilkan(w: &Window) {
    w.set_visible(true);
    w.set_minimized(false);
    rapikan_posisi(w);
    w.set_focus();
}

/// HTTP, bukan HTTPS: sertifikat lokal belum dipercaya ponsel.
fn tautan_remote(app: &App) -> String {
    format!(
        "http://{}:{}/remote?kode={}",
        crate::server::state::lan_ip(),
        app.port,
        app.store.pasangan.kode()
    )
}

pub fn jalankan(app: Arc<App>) -> ! {
    let geo = muat_geometri(&app);
    let event_loop = EventLoopBuilder::<Pesan>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    mulai_pintasan(app.clone(), proxy);
    dengar_panggilan(event_loop.create_proxy());
    let url = format!("http://127.0.0.1:{}/", app.port);
    let tray = siapkan_tray(event_loop.create_proxy());
    if tray.is_none() {
        crate::core::log::warn("ikon baki sistem tidak bisa dibuat");
    }
    let setelan = app.store.deck().settings.clone();
    let ikon_jendela = tao::window::Icon::from_rgba(IKON_TRAY.to_vec(), 32, 32).ok();
    let window = Arc::new(
        WindowBuilder::new()
            .with_title("KumiDeck")
            .with_decorations(false)
            .with_resizable(true)
            .with_always_on_top(setelan.teratas)
            .with_window_icon(ikon_jendela)
            .with_inner_size(LogicalSize::new(geo.lebar, geo.tinggi))
            .with_min_inner_size(LogicalSize::new(JENDELA_MIN.0, JENDELA_MIN.1))
            .with_visible(false)
            .build(&event_loop)
            .expect("jendela KumiDeck tidak bisa dibuat"),
    );
    if let Some((x, y)) = geo.posisi {
        window.set_outer_position(PhysicalPosition::new(x, y));
    }
    rapikan_posisi(&window);
    if geo.maks {
        window.set_maximized(true);
    }
    window.set_visible(true);

    // Tangkap WM_EXITSIZEMOVE agar tahu persis kapan seretan jendela berhenti dilepas pengguna.
    let proxy_seret = Box::new(event_loop.create_proxy());
    unsafe {
        let hwnd = HWND(window.hwnd() as *mut _);
        let _ = SetWindowSubclass(
            hwnd,
            Some(subclass_jendela),
            1001,
            Box::into_raw(proxy_seret) as usize,
        );
    }

    std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", app.paths.webview());

    let webview: Rc<RefCell<Option<WebView>>> = Rc::new(RefCell::new(None));
    let wv_untuk_ipc = webview.clone();
    let win_untuk_ipc = window.clone();
    let proxy_ipc = event_loop.create_proxy();
    let latar = if setelan.tema == "gelap" {
        (24, 25, 28, 255)
    } else {
        (245, 245, 246, 255)
    };
    let asal = url.clone();

    let wv = WebViewBuilder::new()
        .with_url(url.clone())
        .with_initialization_script(SKRIP_JENDELA)
        .with_background_color(latar)
        /* Tautan luar dibuka di peramban, bukan menggantikan papan. */
        .with_navigation_handler(move |tujuan| {
            if tujuan.starts_with(&asal) || tujuan.starts_with("about:") {
                return true;
            }
            if tujuan.starts_with("https://") {
                let _ = crate::actions::proses::buka(&tujuan, None);
            }
            false
        })
        .with_new_window_req_handler(|tujuan, _| {
            if tujuan.starts_with("https://") || tujuan.starts_with("http://") {
                let _ = crate::actions::proses::buka(&tujuan, None);
            }
            wry::NewWindowResponse::Deny
        })
        .with_devtools(cfg!(debug_assertions))
        .with_ipc_handler(move |req: wry::http::Request<String>| {
            let pesan = req.body().trim().to_string();
            match pesan.as_str() {
                "minimalkan" => win_untuk_ipc.set_minimized(true),
                "maksimalkan" => {
                    let penuh = !win_untuk_ipc.is_maximized();
                    win_untuk_ipc.set_maximized(penuh);
                    if let Some(w) = wv_untuk_ipc.borrow().as_ref() {
                        let _ = w.evaluate_script(if penuh {
                            "window.__kdJendela && window.__kdJendela.__emit('maks');"
                        } else {
                            "window.__kdJendela && window.__kdJendela.__emit('normal');"
                        });
                    }
                }
                "tutup" => {
                    let _ = proxy_ipc.send_event(Pesan::Tutup);
                }
                "geser" => {
                    let _ = win_untuk_ipc.drag_window();
                }
                "siap" => {
                    if let Some(w) = wv_untuk_ipc.borrow().as_ref() {
                        let _ = w.evaluate_script(
                            "window.__kdJendela && window.__kdJendela.__emit('siap');",
                        );
                    }
                }
                lain if lain.starts_with("teratas:") => {
                    win_untuk_ipc.set_always_on_top(lain.ends_with('1'));
                }
                _ => crate::core::log::warn(&format!("perintah jendela tidak dikenal: {pesan}")),
            }
        })
        .build(&*window)
        .expect("WebView2 tidak bisa dibuat. Pastikan Edge WebView2 Runtime terpasang.");
    *webview.borrow_mut() = Some(wv);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        // Baki sistem harus hidup selama jendela hidup.
        let _ = &tray;
        match event {
            Event::UserEvent(Pesan::Pintasan) => {
                if window.is_visible() && !window.is_minimized() {
                    simpan_geometri(&app, &window);
                    window.set_visible(false);
                } else {
                    tampilkan(&window);
                }
            }
            Event::UserEvent(Pesan::Tampilkan) => tampilkan(&window),
            Event::UserEvent(Pesan::Tutup)
            | Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                simpan_geometri(&app, &window);
                if tray.is_some() && app.store.deck().settings.tutup_ke_baki {
                    window.set_visible(false);
                } else {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(Pesan::Menu(aksi)) => match aksi.as_str() {
                "buka" => tampilkan(&window),
                "peramban" => {
                    if let Err(e) = crate::actions::proses::buka(&url, None) {
                        crate::core::log::warn(&e);
                    }
                }
                "salin" => salin_teks(&tautan_remote(&app)),
                "keluar" => {
                    simpan_geometri(&app, &window);
                    *control_flow = ControlFlow::Exit;
                }
                lain => crate::core::log::warn(&format!("menu baki tidak dikenal: {lain}")),
            },
            Event::UserEvent(Pesan::SelesaiSeret) => {
                if let Some(w) = webview.borrow().as_ref() {
                    let _ = w.evaluate_script(
                        "window.__kdJendela && window.__kdJendela.__emit('selesai-seret');",
                    );
                }
            }
            _ => {}
        }
    })
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn jendela_di_monitor_yang_dicabut() {
        let satu = [(0, 0, 1920, 1040)];
        assert!(terjangkau(100, 80, 1180, &satu));
        assert!(terjangkau(-900, 80, 1180, &satu));
        assert!(!terjangkau(2200, 80, 1180, &satu));
        assert!(!terjangkau(100, 1030, 1180, &satu));
        assert!(!terjangkau(100, -500, 1180, &satu));
        assert!(terjangkau(
            2200,
            80,
            1180,
            &[(0, 0, 1920, 1040), (1920, 0, 3840, 1040)]
        ));
    }

    #[test]
    fn urai_pintasan_global() {
        assert!(urai_pintasan("ctrl+alt+k").is_some());
        assert!(urai_pintasan("k").is_none());
        assert!(urai_pintasan("ctrl+ngawur").is_none());
    }
}
