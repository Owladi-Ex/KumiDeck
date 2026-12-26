/* Sambungan ke server KumiDeck: permintaan JSON dan aliran peristiwa. */

let kunci = "";
export const pakaiKunci = (k) => { kunci = k || ""; };

export class GalatApi extends Error {
  constructor(teks, status = 0, data = {}) {
    super(teks);
    this.status = status;
    this.data = data;
    this.kode = data.code || "";
  }
}

/**
 * minta("/api/press", { pageId, keyId })     POST JSON
 * minta("/api/apps")                         GET
 * minta("/api/icons", berkas)                POST isi mentah
 */
export async function minta(jalur, isi) {
  const kepala = {};
  if (kunci) kepala["x-kumi-token"] = kunci;
  const opsi = { headers: kepala };
  if (isi !== undefined) {
    opsi.method = "POST";
    if (isi instanceof Blob) {
      kepala["content-type"] = isi.type || "application/octet-stream";
      opsi.body = isi;
    } else {
      kepala["content-type"] = "application/json";
      opsi.body = JSON.stringify(isi);
    }
  }
  let r;
  try {
    r = await fetch(jalur, opsi);
  } catch {
    throw new GalatApi("KumiDeck tidak menjawab. Pastikan aplikasinya terbuka di komputer.");
  }
  let data = {};
  try {
    data = await r.json();
  } catch { /* jawaban tanpa isi */ }
  if (!r.ok) throw new GalatApi(data.message || `Permintaan gagal (${r.status}).`, r.status, data);
  return data;
}

/**
 * Aliran peristiwa yang menyambung ulang sendiri.
 * saat: { sync(d), sinyal(d), … }, status: "tersambung" | "putus" | "ditolak"
 */
export function aliran(saat, status) {
  let es;
  let percobaan = 0;
  let jeda;
  let berhenti = false;

  const buka = () => {
    clearTimeout(jeda);
    es?.close();
    if (berhenti) return;
    es = new EventSource("/api/events" + (kunci ? "?kode=" + encodeURIComponent(kunci) : ""));
    es.onopen = () => { percobaan = 0; status("tersambung"); };
    es.onerror = () => {
      status("putus");
      if (es.readyState !== EventSource.CLOSED) return;
      /* EventSource berhenti total kalau server menolak; cari tahu sebabnya. */
      minta("/api/hello").then(ulang, (e) => {
        if (e.status === 401) { berhenti = true; status("ditolak"); } else ulang();
      });
    };
    for (const [nama, fn] of Object.entries(saat)) {
      es.addEventListener(nama, (e) => fn(JSON.parse(e.data)));
    }
  };
  const ulang = () => {
    if (berhenti) return;
    clearTimeout(jeda);
    jeda = setTimeout(buka, Math.min(10000, 500 * 2 ** percobaan++));
  };
  const bangun = () => {
    /* Ponsel yang baru dibuka kuncinya sering punya sambungan yang sudah mati. */
    if (!document.hidden && es?.readyState !== EventSource.OPEN) { percobaan = 0; buka(); }
  };
  document.addEventListener("visibilitychange", bangun);
  addEventListener("online", bangun);
  buka();
  return () => {
    berhenti = true;
    clearTimeout(jeda);
    es?.close();
    document.removeEventListener("visibilitychange", bangun);
    removeEventListener("online", bangun);
  };
}
