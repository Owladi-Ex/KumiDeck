/* Dialog pilih aplikasi dan pilih ikon. */

import { minta } from "../inti/api.js";
import { $, dialog, el, galat, ikon, isikan, pesan, pilihBerkas, tombolIkon, tunda } from "../inti/dom.js";
import { IKON, urai } from "../inti/ikon.js";

let aplikasi = null;

export async function daftarAplikasi(ulang = false) {
  if (!aplikasi || ulang) {
    const j = await minta("/api/apps" + (ulang ? "?ulang=1" : ""));
    aplikasi = j.aplikasi || [];
  }
  return aplikasi;
}

/** Ikon asli aplikasi; kalau tidak ada, pakai ikon garis bawaannya. */
export function ikonAplikasi(app) {
  const g = el("img.ikon-app", { loading: "lazy", decoding: "async", alt: "", src: "/api/appicon?target=" + encodeURIComponent(app.target) });
  g.addEventListener("error", () => g.replaceWith(ikon(urai(app.icon).sprite || "k-grid", "ikon-app")), { once: true });
  return g;
}

export function pilihAplikasi(saatPilih) {
  const daftar = el("div.app-daftar", { role: "list" }, el("p.redup", null, "Mencari aplikasi…"));
  let semua = [];
  let tutup;
  const cari = el("input", { type: "search", placeholder: "Cari aplikasi", "aria-label": "Cari aplikasi", autofocus: true, oninput: () => gambar() });
  const gambar = () => {
    const q = cari.value.trim().toLowerCase();
    const cocok = semua.filter((a) => a.name.toLowerCase().includes(q));
    isikan(daftar, cocok.length
      ? cocok.map((a) => el("button.app", { type: "button", role: "listitem", onclick: () => { tutup(); saatPilih(a); } }, ikonAplikasi(a), el("span", null, a.name)))
      : el("p.redup", null, q ? `Tidak ada aplikasi bernama “${cari.value.trim()}”.` : "Tidak ada aplikasi yang ditemukan."));
  };
  const muat = async (ulang) => {
    try { semua = await daftarAplikasi(ulang); gambar(); } catch (e) { isikan(daftar, el("p.redup", null, e.message)); }
  };
  dialog({
    judul: "Pilih aplikasi",
    isi: (t) => { tutup = t; return [el("div.cari-baris", null, cari, tombolIkon("k-refresh", "Cari ulang aplikasi", () => { isikan(daftar, el("p.redup", null, "Mencari ulang…")); muat(true); })), daftar]; },
  });
  muat(false);
}

/** Simpan ikon aplikasi sebagai ikon tombol. Kosong kalau tidak ada. */
export async function simpanIkonAplikasi(target) {
  try { return (await minta("/api/appicon", { target })).id; } catch { return ""; }
}

/* -------------------------------------------------------------------- ikon --- */

/** Foto besar dan format lain dikecilkan ke PNG 256 px sebelum diunggah. */
async function siapkanGambar(berkas) {
  if (berkas.type === "image/svg+xml" || berkas.name.toLowerCase().endsWith(".svg")) return berkas;
  const g = await createImageBitmap(berkas).catch(() => { throw new Error(`${berkas.name} bukan gambar yang bisa dibaca.`); });
  const skala = Math.min(1, 256 / Math.max(g.width, g.height));
  if (skala === 1 && berkas.type === "image/png" && berkas.size < 200000) return berkas;
  const c = new OffscreenCanvas(Math.max(1, Math.round(g.width * skala)), Math.max(1, Math.round(g.height * skala)));
  const x = c.getContext("2d");
  x.imageSmoothingQuality = "high";
  x.drawImage(g, 0, 0, c.width, c.height);
  return c.convertToBlob({ type: "image/png" });
}

export function pilihIkon({ kini, target, saatPilih }) {
  let tutup;
  const pakai = (id) => { tutup(); saatPilih(id); };
  const kisi = el("div.ikon-kisi");
  const milik = el("div.ikon-kisi");
  const cari = el("input", { type: "search", placeholder: "Cari ikon, misalnya musik", "aria-label": "Cari ikon", autofocus: true, oninput: tunda(80, () => gambar()) });
  const kiniId = urai(kini).sprite;

  const gambar = () => {
    const q = cari.value.trim().toLowerCase();
    const cocok = Object.entries(IKON).filter(([id, kata]) => !q || kata.includes(q) || id.includes(q));
    isikan(kisi, cocok.length
      ? cocok.map(([id, kata]) => el("button.ikon-pilih", { type: "button", title: kata.split(" ")[0], "aria-label": kata, "aria-pressed": String(id === kiniId), onclick: () => pakai(id) }, ikon(id + "-p")))
      : el("p.redup", null, "Tidak ada ikon yang cocok. Kamu bisa mengunggah gambar sendiri."));
  };
  const gambarMilik = (daftar) => isikan(milik,
    el("button.ikon-pilih.unggah", { type: "button", title: "Unggah gambar", "aria-label": "Unggah gambar", onclick: unggah }, ikon("k-upload")),
    daftar.map((i) => el("span.ikon-milik", null,
      el("button.ikon-pilih", { type: "button", "aria-label": "Gambar unggahan", "aria-pressed": String(i.id === kini), onclick: () => pakai(i.id) }, el("img", { src: i.url, alt: "" })),
      el("button.ikon-hapus", { type: "button", title: "Hapus gambar", "aria-label": "Hapus gambar", onclick: () => minta("/api/icons/hapus", { id: i.id }).then((j) => gambarMilik(j.ikon), galat) }, ikon("k-close")))));
  const unggah = async () => {
    const [b] = await pilihBerkas({ terima: "image/*" });
    if (!b) return;
    try { pakai((await minta("/api/icons", await siapkanGambar(b))).id); } catch (e) { galat(e); }
  };

  dialog({
    judul: "Pilih ikon",
    isi: (t) => {
      tutup = t;
      return [
        cari,
        target && el("button.tbl", { type: "button", onclick: async () => { const id = await simpanIkonAplikasi(target); id ? pakai(id) : pesan("Tujuan tombol ini tidak punya ikon.", { jenis: "galat" }); } },
          el("img.ikon-app", { src: "/api/appicon?target=" + encodeURIComponent(target), alt: "", onerror: (e) => e.target.remove() }), "Pakai ikon aplikasinya"),
        el("h3", null, "Gambar kamu"), milik,
        el("h3", null, "Ikon bawaan"), kisi,
      ];
    },
  });
  gambar();
  gambarMilik([]);
  minta("/api/icons").then((j) => gambarMilik(j.ikon), galat);
  $("input[type=search]")?.focus();
}
