//! Bentuk jawaban JSON yang seragam.

use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use serde_json::{json, Value};

pub fn json_ok(v: impl Serialize) -> Response {
    Json(v).into_response()
}

pub fn galat(status: StatusCode, pesan: impl AsRef<str>) -> Response {
    (
        status,
        Json(json!({ "ok": false, "message": pesan.as_ref() })),
    )
        .into_response()
}

/// Galat yang perlu dibedakan UI, bukan hanya ditampilkan.
pub fn galat_kode(status: StatusCode, kode: &str, pesan: &str, tambahan: Value) -> Response {
    let mut v = json!({ "ok": false, "code": kode, "message": pesan });
    if let (Some(v), Value::Object(t)) = (v.as_object_mut(), tambahan) {
        v.extend(t);
    }
    (status, Json(v)).into_response()
}

pub fn unduhan(tipe: &str, nama: &str, isi: impl Into<axum::body::Body>) -> Response {
    (
        [
            (header::CONTENT_TYPE, tipe.to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{nama}\""),
            ),
        ],
        isi.into(),
    )
        .into_response()
}

/// Jalankan pekerjaan yang memblokir tanpa menahan server.
pub async fn latar<T: Send + 'static>(
    kerja: impl FnOnce() -> T + Send + 'static,
) -> Result<T, Response> {
    tokio::task::spawn_blocking(kerja).await.map_err(|e| {
        crate::core::log::error(&format!("pekerjaan gagal: {e}"));
        galat(
            StatusCode::INTERNAL_SERVER_ERROR,
            "KumiDeck gagal mengerjakan permintaan ini.",
        )
    })
}

pub fn ambil<'a>(v: &'a Value, kunci: &str) -> &'a str {
    v.get(kunci).and_then(Value::as_str).unwrap_or("").trim()
}

/// `true`, `"1"`, dan `"true"` dianggap ya.
pub fn ya(v: &Value, kunci: &str) -> bool {
    match v.get(kunci) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => s == "1" || s == "true",
        _ => false,
    }
}
