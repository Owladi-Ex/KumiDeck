/* Riwayat tombol yang ditekan, dari komputer maupun ponsel. */

import { el, ikon, isikan } from "../../inti/dom.js";
import { lalu, waktu } from "../../inti/label.js";
import { gambarIkon } from "../../inti/ubin.js";
import { ruas } from "../isian.js";
import { cariTombol, lihatDiPapan, toko } from "../toko.js";

let akar;
let saring = "semua";
let detik;

export function buka(e) { akar = e; gambar(); detik = setInterval(gambarDaftar, 30000); }
export function tutup() { clearInterval(detik); }
export function saat(apa) { if (apa === "aktivitas") gambarDaftar(); }

function gambar() {
  isikan(akar, el("header.layar-kepala", null, el("h1", null, "Riwayat"),
    ruas("Tampilkan", { semua: "Semua", ponsel: "Dari ponsel", gagal: "Gagal" }, saring, (v) => { saring = v; gambarDaftar(); })),
  el("div.riwayat"));
  gambarDaftar();
}

function gambarDaftar() {
  const a = toko.aktivitas.filter((x) => saring === "semua" || (saring === "gagal" ? !x.ok : x.perangkat));
  isikan(akar.querySelector(".riwayat"), a.length ? el("ol", null, a.map(satu)) : el("div.kosong", null, ikon("k-clock"),
    el("h2", null, saring === "gagal" ? "Tidak ada yang gagal" : "Belum ada riwayat"),
    el("p", null, saring === "gagal" ? "Kalau sebuah tombol gagal, sebabnya muncul di sini." : "Tombol yang ditekan sejak KumiDeck dibuka akan tercatat di sini.")));
}

function satu(x) {
  const t = cariTombol(x.keyId);
  return el("li", { class: x.ok ? "" : "gagal" },
    el("span.riwayat-ikon", null, gambarIkon(x.icon)),
    el("span.riwayat-isi", null,
      t ? el("button.tautan", { type: "button", title: "Tunjukkan di papan", onclick: () => lihatDiPapan(t.halaman.id, t.wadah === t.halaman ? "" : t.wadah.id) }, x.label || "Tanpa nama") : el("span", null, x.label || "Tanpa nama"),
      el("small", null, x.message)),
    x.perangkat && el("span.riwayat-asal", null, ikon("kd-phone"), x.perangkat),
    el("time", { title: waktu(x.time), datetime: new Date(x.time).toISOString() }, lalu(x.time)));
}
