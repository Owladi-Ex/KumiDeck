//! Uji API lewat router asli, tanpa membuka port. Alamat pengirim dipalsukan
//! langsung di ekstensi permintaan, jadi jalur ponsel ikut teruji.

use std::io::{Cursor, Write};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

use super::router::router;
use super::state::App;
use crate::core::paths::Paths;
use crate::data::store::Store;

const DESKTOP: &str = "127.0.0.1:50000";
const PONSEL: &str = "192.168.1.20:50000";

struct Uji {
    app: Arc<App>,
    dir: PathBuf,
}

impl Drop for Uji {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

struct Jawaban {
    status: StatusCode,
    isi: Vec<u8>,
}

impl Jawaban {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.isi).unwrap_or(Value::Null)
    }
}

impl Uji {
    fn baru() -> Self {
        Self::dengan(|_| {})
    }

    fn dengan(siapkan: impl FnOnce(&Paths)) -> Self {
        let dir = std::env::temp_dir().join(format!("kd-uji-{}", uuid::Uuid::new_v4().simple()));
        let paths = Paths::di(dir.clone());
        siapkan(&paths);
        Self {
            app: App::new(Store::open(paths), 4173, 4174, false),
            dir,
        }
    }

    async fn kirim(&self, dari: &str, req: Request<Body>) -> Jawaban {
        let mut req = req;
        req.extensions_mut()
            .insert(ConnectInfo(dari.parse::<SocketAddr>().unwrap()));
        let r = router(self.app.clone()).oneshot(req).await.unwrap();
        let status = r.status();
        let isi = r.into_body().collect().await.unwrap().to_bytes().to_vec();
        Jawaban { status, isi }
    }

    async fn get(&self, dari: &str, jalur: &str, kunci: &str) -> Jawaban {
        let req = Request::get(jalur)
            .header("host", "192.168.1.5:4173")
            .header("x-kumi-token", kunci)
            .body(Body::empty())
            .unwrap();
        self.kirim(dari, req).await
    }

    async fn post(&self, dari: &str, jalur: &str, kunci: &str, isi: Value) -> Jawaban {
        let req = Request::post(jalur)
            .header("host", "192.168.1.5:4173")
            .header("content-type", "application/json")
            .header("x-kumi-token", kunci)
            .body(Body::from(isi.to_string()))
            .unwrap();
        self.kirim(dari, req).await
    }

    async fn desktop(&self, jalur: &str, isi: Value) -> Jawaban {
        self.post(DESKTOP, jalur, "", isi).await
    }

    async fn pasang(&self, id: &str) -> String {
        let kode = self.app.store.pasangan.kode();
        let r = self
            .post(
                PONSEL,
                "/api/pair",
                "",
                json!({"kode": kode, "deviceId": id, "name": id}),
            )
            .await;
        assert_eq!(r.status, StatusCode::OK);
        r.json()["token"].as_str().unwrap().to_string()
    }

    async fn simpan(&self, keys: Value) -> Jawaban {
        self.desktop("/api/deck", json!({"deck": papan(keys)}))
            .await
    }

    /// Berkas batch yang menulis penanda kalau sempat jalan.
    fn skrip(&self) -> (String, PathBuf) {
        let bat = self.dir.join("uji.bat");
        let penanda = self.dir.join("jalan.txt");
        std::fs::write(&bat, "@echo x>\"%~dp0jalan.txt\"\r\n").unwrap();
        (bat.to_string_lossy().to_string(), penanda)
    }
}

fn papan(keys: Value) -> Value {
    json!({
        "profile": {"name": "Uji", "columns": 3, "rows": 2},
        "pages": [{"id": "p", "name": "Utama", "keys": keys}]
    })
}

async fn muncul(berkas: &std::path::Path) -> bool {
    for _ in 0..200 {
        if berkas.exists() {
            return true;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    false
}

fn zip(isi: &[(&str, &[u8])]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (n, b) in isi {
        z.start_file(*n, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(b).unwrap();
    }
    z.finish().unwrap().into_inner()
}

/* ---------------------------------------------------------------- keamanan --- */

#[tokio::test]
async fn situs_lain_ditolak() {
    let u = Uji::baru();
    for (kepala, nilai) in [
        ("sec-fetch-site", "cross-site"),
        ("sec-fetch-site", "same-site"),
        ("origin", "https://jahat.example"),
        ("origin", "null"),
        ("origin", "http://127.0.0.1:3000"),
    ] {
        for jalur in [
            "/api/cadangan/arsip",
            "/api/tekan/p/0",
            "/api/aksi/hentikan",
        ] {
            let req = Request::post(jalur)
                .header("host", "127.0.0.1:4173")
                .header("content-type", "text/plain")
                .header(kepala, nilai)
                .body(Body::from("x"))
                .unwrap();
            let r = u.kirim(DESKTOP, req).await;
            assert_eq!(r.status, StatusCode::FORBIDDEN, "{kepala}: {nilai} {jalur}");
        }
    }
    let req = Request::post("/api/aksi/hentikan")
        .header("host", "127.0.0.1:4173")
        .header("origin", "http://127.0.0.1:4173")
        .header("sec-fetch-site", "same-origin")
        .body(Body::empty())
        .unwrap();
    assert_eq!(u.kirim(DESKTOP, req).await.status, StatusCode::OK);
}

#[tokio::test]
async fn host_asing_tidak_mendapat_kode() {
    let u = Uji::baru();
    let req = Request::get("/api/pair-info")
        .header("host", "jahat.example:4173")
        .body(Body::empty())
        .unwrap();
    let r = u.kirim(DESKTOP, req).await;
    assert_eq!(r.status, StatusCode::MISDIRECTED_REQUEST);
    assert!(!String::from_utf8_lossy(&r.isi).contains(&u.app.store.pasangan.kode()));
}

#[tokio::test]
async fn ponsel_hanya_bisa_rute_remote() {
    let u = Uji::baru();
    let t = u.pasang("hp").await;
    assert_eq!(u.get(PONSEL, "/api/state", &t).await.status, StatusCode::OK);
    for jalur in [
        "/api/pair-info",
        "/api/deck",
        "/api/log/unduh",
        "/api/ports",
        "/api/cadangan/arsip",
        "/api/apps",
    ] {
        let r = u.get(PONSEL, jalur, &t).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{jalur}");
    }
    for jalur in [
        "/api/deck",
        "/api/deck/import",
        "/api/press/izinkan",
        "/api/proc/end",
        "/api/devices/revoke",
        "/api/pilih",
        "/api/soundboard/hapus",
    ] {
        let r = u.post(PONSEL, jalur, &t, json!({})).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{jalur}");
    }
    let (bat, penanda) = u.skrip();
    let r = u
        .post(
            PONSEL,
            "/api/aksi",
            &t,
            json!({"type":"skrip","target":bat,"izin":true}),
        )
        .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert!(!penanda.exists());
}

#[tokio::test]
async fn ponsel_tidak_menerima_isi_aksi() {
    let u = Uji::baru();
    u.simpan(
        json!([{"id":"k","label":"L","action":{"type":"http","url":"https://x.example",
        "headers":[{"name":"Authorization","value":"rahasia-123"}]}}]),
    )
    .await;
    let t = u.pasang("hp").await;
    let teks = String::from_utf8(u.get(PONSEL, "/api/state", &t).await.isi).unwrap();
    assert!(teks.contains("\"http\""));
    assert!(!teks.contains("rahasia-123") && !teks.contains("x.example"));
}

#[tokio::test]
async fn cabut_satu_perangkat_saja() {
    let u = Uji::baru();
    let a = u.pasang("a").await;
    let b = u.pasang("b").await;
    assert_ne!(a, b);
    let kode_lama = u.app.store.pasangan.kode();
    let r = u
        .desktop("/api/devices/revoke", json!({"deviceId":"a"}))
        .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(
        u.get(PONSEL, "/api/state", &a).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(u.get(PONSEL, "/api/state", &b).await.status, StatusCode::OK);
    let r = u
        .post(
            PONSEL,
            "/api/pair",
            "",
            json!({"kode":kode_lama,"deviceId":"a"}),
        )
        .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    /* Tetap berlaku sesudah aplikasi dibuka ulang. */
    let ulang = Store::open(u.app.paths.clone());
    assert!(ulang.pasangan.kenali(&a).is_none());
    assert_eq!(ulang.pasangan.kenali(&b).as_deref(), Some("b"));
}

#[tokio::test]
async fn tebakan_kunci_dibatasi() {
    let u = Uji::baru();
    let baik = u.pasang("hp").await;
    let mut terakhir = StatusCode::OK;
    for i in 0..15 {
        terakhir = u
            .get("192.168.1.66:1", "/api/state", &format!("{i:032x}"))
            .await
            .status;
    }
    assert_eq!(terakhir, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        u.get(PONSEL, "/api/state", &baik).await.status,
        StatusCode::OK
    );
    /* Kode pasangan bukan kunci akses. */
    let kode = u.app.store.pasangan.kode();
    assert_eq!(
        u.get(PONSEL, "/api/state", &kode).await.status,
        StatusCode::UNAUTHORIZED
    );
}

/* ------------------------------------------------------------------- papan --- */

#[tokio::test]
async fn nilai_teks_dan_editor_lama_diterima() {
    let u = Uji::baru();
    let r = u
        .simpan(json!([
            {"id":"a","action":{"type":"volume","mode":"set","nilai":"50"}},
            {"id":"b","action":{"type":"urutan","steps":[{"delay":"250","action":{"type":"tunggu","ms":700}}]}},
            {"id":"c","action":{"type":"mic","cmd":"mati","nilai":null}},
            {"id":"d","kondisi":{"jenis":"jam","nilai":"08:00-17:00"}}
        ]))
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
    let d = u.app.store.deck();
    let k = |i: usize| d.pages[0].keys[i].as_ref().unwrap();
    assert_eq!(k(0).action.nilai, Some(50));
    let l = &k(1).action.steps.as_ref().unwrap()[0];
    assert_eq!((l.delay, l.action.nilai), (250, Some(700)));
    assert_eq!(k(2).action.mode.as_deref(), Some("senyap"));
    assert_eq!(k(3).kondisi.as_ref().unwrap().nilai, "08:00-17:00");
}

#[tokio::test]
async fn id_tombol_selalu_unik() {
    let u = Uji::baru();
    u.simpan(json!([
        {"id":"x","label":"satu"},
        {"id":"x","label":"dua"},
        {"id":"f","folder":true,"keys":[{"label":"anak 1"},{"label":"anak 2"},{"id":"x","label":"anak 3"}]}
    ]))
    .await;
    let d = u.app.store.deck();
    let mut id = Vec::new();
    (*d).clone()
        .semua_tombol_ubah(&mut |k| id.push(k.id.clone()));
    let n = id.len();
    id.sort();
    id.dedup();
    assert_eq!((n, id.len()), (6, 6));
    assert!(id.iter().all(|i| !i.is_empty()));
}

#[tokio::test]
async fn layar_basi_tidak_menimpa() {
    let u = Uji::baru();
    u.simpan(json!([{"id":"a","label":"baru"}])).await;
    let rev = u.app.store.deck().rev;
    let isi = |r: i64, l: &str| json!({"rev": r, "deck": papan(json!([{"id":"a","label":l}]))});
    assert_eq!(
        u.desktop("/api/deck", isi(rev, "satu")).await.status,
        StatusCode::OK
    );
    let r = u.desktop("/api/deck", isi(rev, "dua")).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.json()["code"], "basi");
    assert_eq!(r.json()["deck"]["pages"][0]["keys"][0]["label"], "satu");
}

#[tokio::test]
async fn papan_terkunci() {
    let u = Uji::baru();
    let mut d = papan(json!([{"id":"a","label":"A"}]));
    d["settings"] = json!({"terkunci": true});
    u.desktop("/api/deck", json!({"deck": d})).await;
    let mut ubah = json!(*u.app.store.deck());
    ubah["pages"][0]["keys"][0]["label"] = json!("B");
    assert_eq!(
        u.desktop("/api/deck", json!({"deck": ubah})).await.status,
        StatusCode::LOCKED
    );
    let mut buka = json!(*u.app.store.deck());
    buka["settings"]["terkunci"] = json!(false);
    assert_eq!(
        u.desktop("/api/deck", json!({"deck": buka})).await.status,
        StatusCode::OK
    );
}

#[tokio::test]
async fn impor_dibersihkan() {
    let u = Uji::baru();
    let mut d = papan(json!([{"id":"a","warna":{"bg":"red;background:url(//x)"},
        "action":{"type":"urutan","steps":[{"action":{"type":"skrip","target":"C:\\x.bat","izin":true}}]}}]));
    d["pages"][0]["warna"] = json!("\"><script>");
    let r = u.desktop("/api/deck/import", d).await;
    assert_eq!(r.status, StatusCode::OK);
    let d = u.app.store.deck();
    let k = d.pages[0].keys[0].as_ref().unwrap();
    assert!(k.warna.is_none() && d.pages[0].warna.is_empty());
    assert_eq!(k.action.skrip_belum_diizinkan().len(), 1);
    let r = u.desktop("/api/deck/import", json!({"aneh": 1})).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn deck_rusak_dipulihkan_dari_cadangan() {
    let u = Uji::dengan(|p| {
        std::fs::write(p.deck_berkas(), "{ rusak").unwrap();
        std::fs::write(
            p.cadangan().join("deck-20260101-000000-000.json"),
            papan(json!([{"id":"a","label":"Dari cadangan"}])).to_string(),
        )
        .unwrap();
    });
    let d = u.app.store.deck();
    assert_eq!(d.pages[0].keys[0].as_ref().unwrap().label, "Dari cadangan");
    let s = u.get(DESKTOP, "/api/state", "").await.json();
    assert!(s["pemberitahuan"].as_str().unwrap().contains("cadangan"));
    let rusak = std::fs::read_dir(&u.dir)
        .unwrap()
        .flatten()
        .find(|e| e.file_name().to_string_lossy().starts_with("deck-rusak-"))
        .expect("berkas asli disisihkan");
    assert_eq!(std::fs::read_to_string(rusak.path()).unwrap(), "{ rusak");
}

#[tokio::test]
async fn cadangan_tidak_tergilas_simpanan_beruntun() {
    let u = Uji::baru();
    for i in 0..15 {
        u.simpan(json!([{"id":"a","label": i.to_string()}])).await;
    }
    let r = u.get(DESKTOP, "/api/cadangan", "").await.json();
    assert_eq!(r["cadangan"].as_array().unwrap().len(), 1);
}

/* ------------------------------------------------------------------- tekan --- */

#[tokio::test(flavor = "multi_thread")]
async fn skrip_butuh_izin_lalu_jalan() {
    let u = Uji::baru();
    let (bat, penanda) = u.skrip();
    /* Di dalam folder dan di dalam urutan sekaligus. */
    u.simpan(json!([{"id":"f","folder":true,"keys":[{"id":"s","label":"S","action":
        {"type":"urutan","steps":[{"action":{"type":"kosong"}},{"action":{"type":"skrip","target":bat}}]}}]}]))
        .await;
    let t = u.pasang("hp").await;
    let tekan = json!({"pageId":"p","keyId":"s"});
    let r = u.post(PONSEL, "/api/press", &t, tekan.clone()).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.json()["code"], "butuh-izin");
    assert!(r.json()["skrip"][0].get("target").is_none());
    let r = u.desktop("/api/press", tekan.clone()).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.json()["skrip"][0]["target"], bat);
    assert!(!penanda.exists());

    let r = u.desktop("/api/press/izinkan", tekan.clone()).await;
    assert_eq!(r.json()["ok"], true, "{}", r.json());
    assert!(muncul(&penanda).await);
    let r = u.post(PONSEL, "/api/press", &t, tekan).await;
    assert_eq!(r.json()["ok"], true);
}

#[tokio::test(flavor = "multi_thread")]
async fn hasil_tekan() {
    let u = Uji::baru();
    u.simpan(json!([
        {"id":"a","label":"Ke P","action":{"type":"halaman","pageId":"p"}},
        {"id":"b","label":"Kosong"},
        {"id":"c","action":{"type":"kosong"},"kondisi":{"jenis":"proses","nilai":"tidak-ada-proses-ini"}}
    ]))
    .await;
    let r = u.desktop("/api/tekan/p/0", json!({})).await.json();
    assert_eq!(r["navigate"], "p");
    let r = u
        .desktop("/api/press", json!({"pageId":"p","keyId":"c"}))
        .await
        .json();
    assert_eq!(r["ok"], false);
    let r = u
        .desktop("/api/press", json!({"pageId":"p","keyId":"b","kedua":true}))
        .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let a = u.get(DESKTOP, "/api/state", "").await.json();
    assert_eq!(a["activity"].as_array().unwrap().len(), 2);
}

/* ------------------------------------------------------------------ berkas --- */

#[tokio::test]
async fn unggahan_besar_dan_arsip() {
    let u = Uji::baru();
    let besar = vec![7u8; 5 * 1024 * 1024];
    let req = Request::post("/api/suara/unggah?nama=lagu.mp3")
        .header("host", "127.0.0.1")
        .header("content-type", "audio/mpeg")
        .body(Body::from(besar.clone()))
        .unwrap();
    let r = u.kirim(DESKTOP, req).await;
    assert_eq!(r.status, StatusCode::OK);
    let sumber = r.json()["sumber"].as_str().unwrap().to_string();
    let r = u
        .desktop(
            "/api/soundboard/simpan",
            json!({"item":{"name":"Lagu","sumber":sumber}}),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
    let arsip = u.get(DESKTOP, "/api/cadangan/arsip", "").await.isi;

    /* Pulihkan di "komputer" lain: jalur suara harus menunjuk ke sana. */
    let v = Uji::baru();
    let req = Request::post("/api/cadangan/arsip")
        .header("host", "127.0.0.1")
        .body(Body::from(arsip))
        .unwrap();
    let r = v.kirim(DESKTOP, req).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
    let s = &v.app.store.deck().soundboard[0];
    assert!(
        s.sumber.starts_with(&*v.dir.to_string_lossy()),
        "{}",
        s.sumber
    );
    assert_eq!(std::fs::read(&s.sumber).unwrap().len(), besar.len());
}

#[tokio::test]
async fn arsip_rusak_tidak_mengubah_apa_pun() {
    let u = Uji::baru();
    let sebelum = u.app.store.deck().rev;
    let deck = papan(json!([])).to_string();
    for isi in [
        zip(&[("ikon/kst_a.png", b"x"), ("deck.json", b"{ rusak")]),
        zip(&[("ikon/kst_a.png", b"x")]),
        b"bukan zip".to_vec(),
    ] {
        let req = Request::post("/api/cadangan/arsip")
            .header("host", "127.0.0.1")
            .body(Body::from(isi))
            .unwrap();
        let r = u.kirim(DESKTOP, req).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    assert_eq!(u.app.store.deck().rev, sebelum);
    assert_eq!(std::fs::read_dir(u.app.paths.ikon()).unwrap().count(), 0);

    let req = Request::post("/api/cadangan/arsip")
        .header("host", "127.0.0.1")
        .body(Body::from(zip(&[
            ("deck.json", deck.as_bytes()),
            ("ikon/../../kabur.png", b"x"),
            ("suara/virus.exe", b"x"),
        ])))
        .unwrap();
    assert_eq!(u.kirim(DESKTOP, req).await.status, StatusCode::OK);
    assert_eq!(std::fs::read_dir(u.app.paths.suara()).unwrap().count(), 0);
}

#[tokio::test]
async fn ikon_unggahan() {
    let u = Uji::baru();
    let kirim = |b: &'static [u8]| {
        Request::post("/api/icons")
            .header("host", "127.0.0.1")
            .body(Body::from(b))
            .unwrap()
    };
    let r = u.kirim(DESKTOP, kirim(b"<svg xmlns='x'/>")).await;
    let id = r.json()["id"].as_str().unwrap().to_string();
    let mut req = Request::get(format!("/ikon/{id}"))
        .header("host", "127.0.0.1")
        .body(Body::empty())
        .unwrap();
    req.extensions_mut()
        .insert(ConnectInfo(DESKTOP.parse::<SocketAddr>().unwrap()));
    let r = router(u.app.clone()).oneshot(req).await.unwrap();
    assert_eq!(r.headers()["content-type"], "image/svg+xml");
    assert!(r.headers()["content-security-policy"]
        .to_str()
        .unwrap()
        .contains("sandbox"));
    let r = u.kirim(DESKTOP, kirim(b"MZ bukan gambar")).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);

    u.simpan(json!([{"id":"a","icon": id}])).await;
    let r = u.desktop("/api/icons/hapus", json!({"id": id})).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    u.simpan(json!([])).await;
    let r = u.desktop("/api/icons/hapus", json!({"id": id})).await;
    assert_eq!(r.json()["ikon"], json!([]));
}

/// Jabat tangan TLS sungguhan lewat port acak di komputer ini.
#[tokio::test]
async fn https_melayani_dan_sertifikatnya_tetap() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let u = Uji::baru();
    let materi = super::tls::siapkan(&u.app.paths).expect("sertifikat dibuat");
    let sertifikat = std::fs::read(u.app.paths.tls().join("kumideck.cer")).unwrap();
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    l.set_nonblocking(true).unwrap();
    let alamat = l.local_addr().unwrap();
    let server = tokio::spawn(super::serve_https(u.app.clone(), l, materi));

    let klien = native_tls::TlsConnector::builder()
        .danger_accept_invalid_certs(true)
        .build()
        .unwrap();
    let tcp = tokio::net::TcpStream::connect(alamat).await.unwrap();
    let mut tls = tokio_native_tls::TlsConnector::from(klien)
        .connect("localhost", tcp)
        .await
        .expect("jabat tangan TLS");
    let disajikan = tls.get_ref().peer_certificate().unwrap().unwrap();
    assert_eq!(disajikan.to_der().unwrap(), sertifikat);

    tls.write_all(b"GET /remote HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .await
        .unwrap();
    let mut isi = Vec::new();
    let _ = tls.read_to_end(&mut isi).await;
    let isi = String::from_utf8_lossy(&isi);
    assert!(isi.starts_with("HTTP/1.1 200"), "{isi}");
    assert!(isi.contains("lapis-pasangan"));

    // Dibuka lagi: sertifikat yang sama, supaya ponsel tidak perlu mengulang.
    super::tls::siapkan(&u.app.paths).unwrap();
    let lagi = std::fs::read(u.app.paths.tls().join("kumideck.cer")).unwrap();
    assert_eq!(lagi, sertifikat);
    server.abort();
}
