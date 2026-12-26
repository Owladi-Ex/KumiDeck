//! Penjaga pintu semua permintaan.
//!
//! 1. Alamat yang diketik harus milik komputer ini (menahan DNS rebinding).
//! 2. Halaman web lain tidak boleh memanggil API dari browser pengguna.
//! 3. Dari jaringan, hanya rute Remote yang terbuka dan butuh kunci perangkat.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, HeaderMap, Method, StatusCode, Uri};
use axum::middleware::Next;
use axum::response::Response;
use serde_json::json;

use super::balas::{galat, galat_kode};
use super::state::{nama_komputer, App};

/// Dari mana permintaan datang. Dipasang penjaga, dibaca rute.
#[derive(Clone, Debug, Default)]
pub struct Asal {
    pub lan: bool,
    /// Id perangkat terpasang, kosong untuk desktop.
    pub perangkat: String,
}

fn tanpa_port(otoritas: &str) -> &str {
    if let Some(v6) = otoritas.strip_prefix('[') {
        return v6.split(']').next().unwrap_or("");
    }
    match otoritas.rsplit_once(':') {
        Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) => h,
        _ => otoritas,
    }
}

/// Alamat IP langsung selalu aman: rebinding butuh nama domain.
fn host_sah(otoritas: &str) -> bool {
    let h = tanpa_port(otoritas).trim_end_matches('.').to_lowercase();
    if h.parse::<IpAddr>().is_ok() || h == "localhost" {
        return true;
    }
    let komputer = nama_komputer().to_lowercase();
    !komputer.is_empty() && (h == komputer || h == format!("{komputer}.local"))
}

fn otoritas<'a>(uri: &'a Uri, headers: &'a HeaderMap) -> Option<&'a str> {
    headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .or_else(|| uri.authority().map(|a| a.as_str()))
}

fn asal_sama(headers: &HeaderMap, host: &str) -> bool {
    let baca = |k: &str| headers.get(k).and_then(|v| v.to_str().ok());
    /* same-site juga ditolak: localhost:3000 satu "situs" dengan kita. */
    if let Some(s) = baca("sec-fetch-site") {
        if s != "same-origin" && s != "none" {
            return false;
        }
    }
    match baca("origin") {
        None => true,
        Some(o) => o
            .split_once("://")
            .is_some_and(|(_, a)| a.eq_ignore_ascii_case(host)),
    }
}

/// Rute yang boleh dipanggil ponsel. Sisanya hanya untuk komputer ini.
fn rute_remote(metode: &Method, jalur: &str) -> bool {
    if metode == Method::GET {
        return matches!(
            jalur,
            "/api/state"
                | "/api/events"
                | "/api/hello"
                | "/api/monitor"
                | "/api/sinyal"
                | "/api/audio/status"
        );
    }
    metode == Method::POST
        && (matches!(
            jalur,
            "/api/press"
                | "/api/aksi"
                | "/api/aksi/hentikan"
                | "/api/audio/mainkan"
                | "/api/audio/hentikan"
        ) || jalur.starts_with("/api/tekan/"))
}

pub async fn gerbang(
    State(app): State<Arc<App>>,
    ConnectInfo(alamat): ConnectInfo<SocketAddr>,
    mut req: Request,
    next: Next,
) -> Response {
    let host = otoritas(req.uri(), req.headers()).unwrap_or("").to_string();
    if !host_sah(&host) {
        return galat(
            StatusCode::MISDIRECTED_REQUEST,
            "Buka KumiDeck lewat alamat IP komputer ini.",
        );
    }

    let jalur = req.uri().path().to_string();
    let api = jalur.starts_with("/api/");
    if api && !asal_sama(req.headers(), &host) {
        return galat(StatusCode::FORBIDDEN, "Permintaan dari situs lain ditolak.");
    }

    let ip = alamat.ip().to_canonical();
    if ip.is_loopback() && !paksa_lan(&host) {
        req.extensions_mut().insert(Asal::default());
        return next.run(req).await;
    }

    let mut asal = Asal {
        lan: true,
        perangkat: String::new(),
    };
    if api && jalur != "/api/pair" {
        let ip = ip.to_string();
        if app.terlalu_sering(&ip) {
            return terlalu_sering();
        }
        let kunci = kunci_dari(&req);
        let Some(id) = app.store.pasangan.kenali(&kunci) else {
            /* Tanpa kunci bukan percobaan menebak, hanya belum dipasangkan. */
            if !kunci.is_empty() {
                app.catat_gagal(&ip);
            }
            return galat_kode(
                StatusCode::UNAUTHORIZED,
                "butuh-pasangan",
                "Ponsel ini belum dipasangkan.",
                json!({}),
            );
        };
        if !rute_remote(req.method(), &jalur) {
            return galat_kode(
                StatusCode::FORBIDDEN,
                "hanya-desktop",
                "Ini hanya bisa dilakukan di komputer.",
                json!({}),
            );
        }
        asal.perangkat = id;
    }
    req.extensions_mut().insert(asal);
    next.run(req).await
}

pub fn terlalu_sering() -> Response {
    galat_kode(
        StatusCode::TOO_MANY_REQUESTS,
        "terlalu-sering",
        "Terlalu banyak percobaan. Coba lagi satu menit lagi.",
        json!({}),
    )
}

/// Uji tampilan Remote tanpa ponsel: `1` menganggap semua permintaan datang dari
/// ponsel, `localhost` hanya yang memakai nama itu. Tidak ada di build rilis.
fn paksa_lan(host: &str) -> bool {
    cfg!(any(debug_assertions, feature = "uji"))
        && std::env::var("KUMIDECK_UJI_LAN").is_ok_and(|v| v == "1" || host.starts_with(&v))
}

/// EventSource tidak bisa mengirim header, jadi `?kode=` tetap diterima.
fn kunci_dari(req: &Request) -> String {
    if let Some(v) = req
        .headers()
        .get("x-kumi-token")
        .and_then(|v| v.to_str().ok())
    {
        return v.trim().to_lowercase();
    }
    req.uri()
        .query()
        .and_then(|q| q.split('&').find_map(|p| p.strip_prefix("kode=")))
        .unwrap_or("")
        .to_lowercase()
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn host() {
        for h in [
            "127.0.0.1:4173",
            "localhost:4173",
            "192.168.1.5:4174",
            "[::1]:4173",
        ] {
            assert!(host_sah(h), "{h}");
        }
        for h in [
            "jahat.example:4173",
            "",
            "localhost.jahat.com",
            "127.0.0.1.nip.io",
        ] {
            assert!(!host_sah(h), "{h}");
        }
    }
}
