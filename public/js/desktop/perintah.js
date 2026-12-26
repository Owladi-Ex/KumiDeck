/* Ctrl+K: cari dan jalankan tombol, halaman, atau perintah apa pun. */

import { minta } from "../inti/api.js";
import { ringkasTombol } from "../inti/aksi.js";
import { dialog, el, galat, ikon, isikan } from "../inti/dom.js";
import { gambarIkon, namaUbin } from "../inti/ubin.js";
import { semuaTombol } from "../inti/telusur.js";
import { tambahHalaman } from "./halaman.js";
import { tekan } from "./papan.js";
import { keLayar, lihatDiPapan, modeSunting, toko, ubahSetelan } from "./toko.js";

function semua() {
  const hasil = [];
  const d = toko.deck;
  for (const h of d.pages) {
    const isi = semuaTombol(h);
    for (const k of isi) {
      const nama = namaUbin(k, toko.hidup);
      hasil.push({ nama, ket: `${ringkasTombol(k, d)}, di ${h.name}`, gambar: () => gambarIkon(k.icon), aksi: () => { if (k.folder) lihatDiPapan(h.id, k.id); else tekan(k.id); } });
    }
  }
  for (const h of d.pages) hasil.push({ nama: "Buka halaman " + h.name, ikon: "k-book", aksi: () => lihatDiPapan(h.id) });
  for (const s of d.soundboard) hasil.push({ nama: "Putar " + s.name, ikon: "kd-music", aksi: () => minta("/api/audio/mainkan", { id: s.id }).catch(galat) });
  hasil.push(
    { nama: toko.sunting ? "Selesai menyunting" : "Sunting papan", ikon: "k-pencil", aksi: () => { keLayar("papan"); modeSunting(!toko.sunting); } },
    { nama: "Tambah halaman", ikon: "k-plus", aksi: () => { keLayar("papan"); tambahHalaman(); } },
    { nama: d.settings.terkunci ? "Buka kunci papan" : "Kunci papan", ikon: "k-lock", aksi: () => ubahSetelan("terkunci", !d.settings.terkunci) },
    { nama: d.settings.tema === "gelap" ? "Pakai tema terang" : "Pakai tema gelap", ikon: "k-moon", aksi: () => ubahSetelan("tema", d.settings.tema === "gelap" ? "terang" : "gelap") },
    { nama: "Pasang ponsel", ikon: "kd-phone", aksi: () => keLayar("ponsel") },
    { nama: "Buka soundboard", ikon: "kd-music", aksi: () => keLayar("suara") },
    { nama: "Lihat riwayat", ikon: "k-clock", aksi: () => keLayar("riwayat") },
    { nama: "Lihat proses dan port", ikon: "kd-process", aksi: () => keLayar("proses") },
    { nama: "Buka setelan", ikon: "k-settings", aksi: () => keLayar("setelan") },
  );
  return hasil;
}

/** Cocok di awal kata lebih dulu, lalu di mana saja. */
function nilai(h, q) {
  const n = h.nama.toLowerCase();
  if (n.startsWith(q)) return 3;
  if (n.includes(" " + q)) return 2;
  if (n.includes(q)) return 1;
  return h.ket?.toLowerCase().includes(q) ? 0.5 : 0;
}

export function bukaPerintah() {
  if (document.querySelector("dialog.perintah")) return;
  const data = semua();
  let cocok = [];
  let pilih = 0;
  let tutup;
  const daftar = el("div.perintah-daftar", { role: "listbox", id: "perintah-daftar", "aria-label": "Hasil" });
  const cari = el("input", {
    type: "text", placeholder: "Cari tombol, halaman, suara, atau setelan", "aria-label": "Cari", role: "combobox",
    "aria-expanded": "true", "aria-controls": "perintah-daftar", autofocus: true, autocomplete: "off",
    oninput: () => { pilih = 0; gambar(); },
    onkeydown: (e) => {
      const n = { ArrowDown: 1, ArrowUp: -1 }[e.key];
      if (n && cocok.length) { e.preventDefault(); pilih = (pilih + n + cocok.length) % cocok.length; tandai(); }
      if (e.key === "Enter" && cocok[pilih]) { e.preventDefault(); jalankan(cocok[pilih]); }
    },
  });
  const jalankan = (h) => { tutup(); h.aksi(); };
  const tandai = () => [...daftar.children].forEach((e, i) => {
    const ya = i === pilih;
    e.setAttribute("aria-selected", String(ya));
    if (ya) { cari.setAttribute("aria-activedescendant", e.id); e.scrollIntoView({ block: "nearest" }); }
  });
  const gambar = () => {
    const q = cari.value.trim().toLowerCase();
    cocok = q
      ? data.map((h) => [nilai(h, q), h]).filter(([n]) => n > 0).sort((a, b) => b[0] - a[0]).slice(0, 40).map(([, h]) => h)
      : data.slice(-9);
    if (!cocok.length) { isikan(daftar, el("p.redup", null, `Tidak ada hasil untuk “${cari.value.trim()}”.`)); return; }
    isikan(daftar, cocok.map((h, i) => el("div.perintah-item", {
      role: "option", id: "perintah-" + i, onclick: () => jalankan(h), onpointermove: () => { if (pilih !== i) { pilih = i; tandai(); } },
    }, h.gambar ? h.gambar() : ikon(h.ikon), el("span", null, el("b", null, h.nama), h.ket && el("small", null, h.ket)))));
    tandai();
  };
  dialog({ judul: "Cari", kelas: "perintah", isi: (t) => { tutup = t; return [cari, daftar]; } });
  gambar();
}
