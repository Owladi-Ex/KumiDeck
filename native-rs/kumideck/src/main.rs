//! KumiDeck: inti Rust + WebView2.

// Rilis berjalan sebagai aplikasi jendela: tidak ada konsol yang ikut terbuka.
// Build debug tetap memakai konsol supaya log gampang dibaca saat mengembangkan.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod app;
mod apps;
mod core;
mod data;
mod media;
mod monitor;
mod server;
mod soundboard;

use std::sync::Arc;

use windows::core::w;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows::Win32::System::Threading::CreateMutexW;

use core::paths::Paths;
use data::store::Store;
use server::state::{App, VERSI};

fn main() {
    #[cfg(any(debug_assertions, feature = "uji"))]
    if let Some(dir) = std::env::var_os("KUMIDECK_UJI") {
        return tanpa_jendela(dir.into());
    }

    // Satu proses saja. Instance kedua memunculkan jendela yang sudah ada.
    unsafe {
        let _ = CreateMutexW(None, false, w!("KumiDeck.Instance"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            app::window::panggil_yang_sudah_jalan();
            return;
        }
    }

    let paths = Paths::init();
    core::log::init(paths.log_berkas());
    core::log::pasang_penangkap_panik();
    core::log::info(&format!("KumiDeck {VERSI} mulai"));

    let store = Store::open(paths);
    let setelan = store.deck().settings.clone();
    app::autostart::selaraskan(setelan.mulai_otomatis);
    let (listener, port) = match server::dengar() {
        Ok(v) => v,
        Err(e) => {
            core::log::error(&format!("server tidak bisa mendengar: {e}"));
            return;
        }
    };

    // HTTPS hanya menyala bila setelan mengizinkannya dan sertifikat siap.
    let https = setelan
        .https
        .then(|| server::tls::siapkan(&store.paths))
        .flatten()
        .and_then(|materi| match server::dengar_dari(port + 1) {
            Ok((l, p)) => Some((l, p, materi)),
            Err(e) => {
                core::log::warn(&format!("https: port tidak tersedia: {e}"));
                None
            }
        });

    let port_https = https.as_ref().map_or(0, |(_, p, _)| *p);
    let app = App::new(store, port, port_https, true);
    let runtime = runtime();

    let server_app = Arc::clone(&app);
    runtime.spawn(async move {
        match tokio::net::TcpListener::from_std(listener) {
            Ok(l) => server::serve(server_app, l).await,
            Err(e) => core::log::error(&format!("listener gagal: {e}")),
        }
    });
    if let Some((l, _, materi)) = https {
        let app = Arc::clone(&app);
        runtime.spawn(async move {
            if let Err(e) = server::serve_https(app, l, materi).await {
                core::log::error(&format!("https gagal: {e}"));
            }
        });
    }
    mulai_latar(&app);

    core::log::info(&format!(
        "server http {port}, https {port_https}, data {}: {}",
        if app.paths.portabel {
            "portabel"
        } else {
            "lokal"
        },
        app.paths.data.display()
    ));

    // Jendela memakai thread utama; runtime tetap hidup sampai proses berakhir.
    let _runtime = runtime;
    app::window::jalankan(app);
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime tokio gagal dibuat")
}

fn mulai_latar(app: &Arc<App>) {
    server::mulai_monitor(Arc::clone(app));
    media::mulai(Arc::clone(app));
    app::pantau::mulai(Arc::clone(app));
}

/// Server saja, hanya di 127.0.0.1, dengan folder data sendiri. Dipakai uji
/// tampilan; tidak menyentuh registry dan tidak ada di build rilis.
#[cfg(any(debug_assertions, feature = "uji"))]
fn tanpa_jendela(data: std::path::PathBuf) {
    let port = std::env::var("KUMIDECK_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(4999);
    let paths = Paths::di(data);
    core::log::init(paths.log_berkas());
    let app = App::new(Store::open(paths), port, 0, false);
    mulai_latar(&app);
    let jendela = std::env::var_os("KUMIDECK_UJI_JENDELA").map(|_| Arc::clone(&app));
    let layani = async move {
        let l = tokio::net::TcpListener::bind(("127.0.0.1", port))
            .await
            .expect("port uji terpakai");
        println!("siap {port}");
        server::serve(app, l).await;
    };
    let runtime = runtime();
    match jendela {
        Some(app) => {
            runtime.spawn(layani);
            app::window::jalankan(app);
        }
        None => runtime.block_on(layani),
    }
}
