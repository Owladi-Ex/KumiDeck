//! Aksi permintaan HTTP lewat `curl.exe` bawaan Windows.

use std::io::Write;
use std::net::{IpAddr, ToSocketAddrs};
use std::process::{Command, Stdio};

use crate::data::models::Aksi;

const METODE: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD"];

/// Pisahkan host dan port tanpa crate URL.
fn host_port(url: &str) -> Option<(String, u16)> {
    let (skema, sisa) = url.split_once("://")?;
    let bawaan = match skema.to_ascii_lowercase().as_str() {
        "http" => 80,
        "https" => 443,
        _ => return None,
    };
    let otoritas = sisa.split(['/', '?', '#', '\\']).next()?;
    let otoritas = otoritas.rsplit('@').next()?;
    let (host, port) = if let Some(v6) = otoritas.strip_prefix('[') {
        let (h, ekor) = v6.split_once(']')?;
        (h, ekor.strip_prefix(':'))
    } else {
        match otoritas.split_once(':') {
            Some((h, p)) => (h, Some(p)),
            None => (otoritas, None),
        }
    };
    if host.is_empty() {
        return None;
    }
    let port = match port {
        Some(p) if !p.is_empty() => p.parse().ok()?,
        _ => bawaan,
    };
    Some((host.to_string(), port))
}

fn link_local(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => v.is_link_local(),
        IpAddr::V6(v) => (v.segments()[0] & 0xffc0) == 0xfe80,
    }
}

pub fn periksa(url: &str, port_sendiri: &[u16]) -> Result<(), String> {
    let (host, port) =
        host_port(url).ok_or("Alamat harus diawali http:// atau https://.".to_string())?;
    let alamat: Vec<IpAddr> = (host.as_str(), port)
        .to_socket_addrs()
        .map(|d| d.map(|a| a.ip()).collect())
        .unwrap_or_default();
    if alamat.iter().any(|ip| link_local(*ip)) {
        return Err("Alamat itu tidak boleh dipanggil dari tombol.".into());
    }
    if port_sendiri.contains(&port) && alamat.iter().any(|ip| ip.is_loopback()) {
        return Err("Tombol tidak bisa memanggil server KumiDeck sendiri.".into());
    }
    Ok(())
}

pub fn kirim(aksi: &Aksi, port_sendiri: &[u16]) -> Result<String, String> {
    let url = aksi.url.as_deref().unwrap_or("").trim();
    if url.is_empty() {
        return Err("Alamat HTTP belum diisi.".into());
    }
    periksa(url, port_sendiri)?;
    let metode = aksi
        .method
        .as_deref()
        .unwrap_or("GET")
        .trim()
        .to_uppercase();
    let metode = if metode.is_empty() {
        "GET".into()
    } else {
        metode
    };
    if !METODE.contains(&metode.as_str()) {
        return Err(format!("Metode {metode} tidak didukung."));
    }
    let badan = aksi
        .body
        .as_deref()
        .filter(|b| !b.is_empty() && !matches!(metode.as_str(), "GET" | "HEAD"));

    let mut cmd = Command::new("curl.exe");
    cmd.args(["-q", "-s", "-S", "--proto", "=http,https"])
        .args(["--connect-timeout", "8", "--max-time", "20"])
        .args(["-o", "NUL", "-w", "%{http_code}"]);
    if metode == "HEAD" {
        cmd.arg("--head");
    } else {
        cmd.args(["-X", &metode]);
    }
    for h in aksi.headers.iter().flatten() {
        let (n, v) = (h.name.trim(), h.value.trim());
        if n.is_empty() {
            continue;
        }
        if n.contains(['\r', '\n', ':']) || v.contains(['\r', '\n']) || n.starts_with('@') {
            return Err(format!("Header \"{n}\" tidak sah."));
        }
        cmd.arg("-H").arg(format!("{n}: {v}"));
    }
    if badan.is_some() {
        cmd.args(["--data-binary", "@-"]).stdin(Stdio::piped());
    } else {
        cmd.stdin(Stdio::null());
    }
    cmd.args(["--url", url])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    crate::core::tanpa_jendela(&mut cmd);

    let mut anak = cmd.spawn().map_err(|e| format!("HTTP gagal: {e}"))?;
    if let (Some(b), Some(mut masuk)) = (badan, anak.stdin.take()) {
        let _ = masuk.write_all(b.as_bytes());
    }
    let out = anak
        .wait_with_output()
        .map_err(|e| format!("HTTP gagal: {e}"))?;
    if !out.status.success() {
        let galat = String::from_utf8_lossy(&out.stderr);
        let galat = galat.trim();
        let galat = galat.split_once(") ").map_or(galat, |(_, s)| s);
        return Err(format!("Permintaan tidak sampai: {galat}"));
    }
    let kode = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if kode.starts_with(['2', '3']) {
        Ok(format!("Terkirim, server menjawab {kode}."))
    } else {
        Err(format!("Server menolak dengan kode {kode}."))
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn alamat_terlarang() {
        assert!(periksa("file:///c:/x", &[]).is_err());
        assert!(periksa("http://169.254.169.254/latest", &[]).is_err());
        assert!(periksa("http://a@127.0.0.1:4173/api/deck", &[4173]).is_err());
        assert!(periksa("http://localhost:4173/", &[4173, 4174]).is_err());
        assert!(periksa("http://127.0.0.1:8123/hook", &[4173]).is_ok());
    }
}
