pub mod assets;
pub mod balas;
pub mod keamanan;
pub mod router;
pub mod rute;
pub mod state;
pub mod tls;
#[cfg(test)]
mod uji;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ConnectInfo;
use axum::Router;
use hyper_util::rt::{TokioExecutor, TokioIo};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpListener;

use state::App;

/// Pengambil sampel monitor. Berhenti bekerja selama tidak ada layar terbuka.
pub fn mulai_monitor(app: Arc<App>) {
    let _ = std::thread::Builder::new()
        .name("monitor".into())
        .spawn(move || {
            let mut s = crate::monitor::metrics::Sampler::new();
            loop {
                std::thread::sleep(Duration::from_secs(2));
                if app.hub.jumlah() == 0 {
                    continue;
                }
                let m = s.sample();
                app.hub.siar("monitor", &m);
                *app.monitor.lock().unwrap() = m;
            }
        });
}

pub async fn serve(app: Arc<App>, listener: TcpListener) {
    let rute = router::router(app);
    if let Err(e) = axum::serve(
        listener,
        rute.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    {
        crate::core::log::error(&format!("server berhenti: {e}"));
    }
}

/// Server HTTPS (port berikutnya). Dua jalur transport mengikuti asal
/// sertifikat: PFX 2.3.0 lewat SChannel, sertifikat buatan sendiri lewat rustls.
pub async fn serve_https(
    app: Arc<App>,
    listener: std::net::TcpListener,
    materi: tls::Materi,
) -> std::io::Result<()> {
    let listener = TcpListener::from_std(listener)?;
    let rute = router::router(app);
    match materi {
        tls::Materi::Pfx(identitas) => {
            let penerima = tokio_native_tls::TlsAcceptor::from(
                native_tls::TlsAcceptor::new(identitas)
                    .map_err(|e| std::io::Error::other(format!("tls: {e}")))?,
            );
            loop {
                let (aliran, peer) = terima(&listener).await;
                let (penerima, rute) = (penerima.clone(), rute.clone());
                tokio::spawn(async move {
                    if let Ok(tls) = penerima.accept(aliran).await {
                        layani(rute, tls, peer).await;
                    }
                });
            }
        }
        tls::Materi::Baru(cfg) => {
            let penerima = tokio_rustls::TlsAcceptor::from(cfg);
            loop {
                let (aliran, peer) = terima(&listener).await;
                let (penerima, rute) = (penerima.clone(), rute.clone());
                tokio::spawn(async move {
                    if let Ok(tls) = penerima.accept(aliran).await {
                        layani(rute, tls, peer).await;
                    }
                });
            }
        }
    }
}

async fn layani<S>(rute: Router, aliran: S, peer: SocketAddr)
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let svc = rute.layer(axum::Extension(ConnectInfo(peer)));
    let _ = hyper_util::server::conn::auto::Builder::new(TokioExecutor::new())
        .serve_connection_with_upgrades(
            TokioIo::new(aliran),
            hyper_util::service::TowerToHyperService::new(svc),
        )
        .await;
}

async fn terima(listener: &TcpListener) -> (tokio::net::TcpStream, SocketAddr) {
    loop {
        match listener.accept().await {
            Ok(v) => return v,
            Err(e) => {
                crate::core::log::warn(&format!("tls: koneksi gagal diterima: {e}"));
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }
    }
}

/// Cari port kosong mulai dari 4173. HTTPS memakai port berikutnya.
pub fn dengar() -> std::io::Result<(std::net::TcpListener, u16)> {
    dengar_dari(4173)
}

pub fn dengar_dari(awal: u16) -> std::io::Result<(std::net::TcpListener, u16)> {
    let mut terakhir = std::io::Error::new(std::io::ErrorKind::AddrInUse, "semua port terpakai");
    for port in awal..awal.saturating_add(17) {
        match std::net::TcpListener::bind(("0.0.0.0", port)) {
            Ok(l) => {
                l.set_nonblocking(true)?;
                return Ok((l, port));
            }
            Err(e) => terakhir = e,
        }
    }
    Err(terakhir)
}
