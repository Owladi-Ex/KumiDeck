/* Memasang ponsel dan mengatur yang sudah terpasang. */

import { minta } from "../../inti/api.js";
import { el, galat, ikon, isikan, pesan, salin, tanya } from "../../inti/dom.js";
import { lalu } from "../../inti/label.js";
import { ruas } from "../isian.js";
import { kabari, toko } from "../toko.js";

let akar;
let info = null;
let aman = false;

export function buka(e) { akar = e; gambar(); muat(); }
export function tutup() {}
export function saat(apa) {
  if (apa !== "perangkat") return;
  gambarPerangkat();
  /* Mencabut ponsel ikut mengganti kode, jadi QR yang tampil harus ikut baru. */
  muat();
}

async function muat() {
  try { info = await minta("/api/pair-info"); gambarPasang(); } catch (e) { galat(e); }
}

function gambar() {
  isikan(akar, el("header.layar-kepala", null, el("h1", null, "Ponsel")), el("div.ponsel", null, el("section.pasang"), el("section.perangkat")));
  gambarPasang();
  gambarPerangkat();
}

function gambarPasang() {
  const s = akar.querySelector(".pasang");
  if (!s) return;
  const pakaiAman = aman && info?.urlHttps;
  const alamat = info && (pakaiAman ? info.urlHttps : info.url);
  const luring = info && /\/\/127\./.test(info.url);
  isikan(s,
    el("h2", null, "Pasang ponsel baru"),
    info ? [
      luring && el("p.catatan", null, ikon("kd-network"), "Komputer ini belum tersambung ke jaringan. Sambungkan ke Wi-Fi atau kabel yang sama dengan ponselmu."),
      el("div.pasang-isi", null,
        el("img.qr", { src: pakaiAman ? info.qrUrlHttps : info.qrUrl, width: "220", height: "220", alt: "Kode QR untuk memasang ponsel" }),
        el("ol", null,
          el("li", null, "Sambungkan ponsel ke Wi-Fi yang sama dengan komputer ini."),
          el("li", null, "Pindai kode ini dengan kamera ponsel."),
          el("li", null, "Kalau diminta, isi kode ", el("strong.kode", null, info.kode)))),
      el("div.alamat", null, el("span", null, "Atau buka ", el("b", null, alamat)),
        el("button.tbl.kecil", { type: "button", onclick: () => salin(alamat + "?kode=" + new URL(info.tautan).searchParams.get("kode"), "Tautan disalin.") }, "Salin tautan")),
      info.urlHttps && ruas("Sambungan", { biasa: "Biasa", aman: "HTTPS" }, pakaiAman ? "aman" : "biasa", (v) => { aman = v === "aman"; gambarPasang(); }),
      pakaiAman && el("p.redup", null, "HTTPS membuat papan bisa dipasang sebagai aplikasi di ponsel. Peringatan sertifikat muncul sekali, kecuali kamu memasang ", el("a", { href: "/sertifikat.cer", download: "" }, "sertifikat KumiDeck"), " di ponsel."),
      el("button.tautan", { type: "button", onclick: ganti }, "Buat kode baru"),
    ] : el("p.redup", null, "Menyiapkan kode…"));
}

async function ganti() {
  try { await minta("/api/pair/ganti", {}); await muat(); pesan("Kode diganti. Kode lama tidak berlaku lagi."); } catch (e) { galat(e); }
}

function gambarPerangkat() {
  const s = akar.querySelector(".perangkat");
  if (!s) return;
  const d = toko.perangkat;
  isikan(s, el("h2", null, "Terpasang"),
    d.length ? el("ul", null, d.map((p) => el("li", null,
      el("span.titik", { class: p.terhubung ? "nyala" : "" }),
      el("span.perangkat-isi", null, el("b", null, p.name), el("small", null, p.terhubung ? "Tersambung sekarang" : "Terakhir " + lalu(p.lastSeen))),
      el("button.tbl.kecil", { type: "button", onclick: () => cabut(p) }, "Cabut"))))
      : el("p.redup", null, "Belum ada ponsel yang terpasang."));
}

async function cabut(p) {
  if (!(await tanya({ judul: `Cabut ${p.name}?`, isi: "Ponsel ini langsung terputus dan harus memindai kode lagi untuk memakai papan.", setuju: "Cabut ponsel", bahaya: true }))) return;
  try { toko.perangkat = (await minta("/api/devices/revoke", { deviceId: p.id })).devices; kabari("perangkat"); pesan(`${p.name} dicabut.`); } catch (e) { galat(e); }
}
