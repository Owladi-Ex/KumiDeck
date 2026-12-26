/* Titik masuk desktop: menyambung ke server, memilih layar, dan pintasan. */

import { aliran, minta } from "../inti/api.js";
import { $, el, galat, ikon, isikan, muatIkon, pesan, tombolIkon } from "../inti/dom.js";
import { terapkanTema } from "../inti/tema.js";
import { gambarInspektur, pasangInspektur } from "./inspektur.js";
import { pasangJendela } from "./jendela.js";
import * as ponsel from "./layar/ponsel.js";
import * as proses from "./layar/proses.js";
import * as riwayat from "./layar/riwayat.js";
import * as setelan from "./layar/setelan.js";
import * as suara from "./layar/suara.js";
import { gambarPapan, kilatkan, mintaIzin, pasangPapan, segarkanHidup, tandaiMenyala } from "./papan.js";
import { bukaPerintah } from "./perintah.js";
import { pasangStatus, segarkanStatus } from "./status.js";
import {
  bisaUlang, bisaUrung, cariTombol, dengar, kabari, keHalaman, keLayar, keluarFolder, modeSunting, pasangDeck, pilihPetak,
  simpanSekarang, toko, ubahSetelan, ulangi, urungkan,
} from "./toko.js";

const LAYAR = {
  papan: { nama: "Papan", ikon: "k-grid" },
  suara: { nama: "Suara", ikon: "kd-music", modul: suara },
  riwayat: { nama: "Riwayat", ikon: "k-clock", modul: riwayat },
  proses: { nama: "Proses", ikon: "kd-process", modul: proses },
  ponsel: { nama: "Ponsel", ikon: "kd-phone", modul: ponsel },
  setelan: { nama: "Setelan", ikon: "k-settings", modul: setelan },
};

/* ------------------------------------------------------------ data server --- */

function terima(s) {
  toko.perangkat = s.devices || [];
  toko.aktivitas = s.activity || [];
  Object.assign(toko.hidup, { sinyal: s.sinyal || {}, monitor: s.monitor || {}, media: s.live?.media || {}, server: s.server || {} });
  pasangDeck(s.deck);
  gambarPemberitahuan(s.pemberitahuan);
  for (const a of ["hidup", "perangkat", "aktivitas"]) kabari(a);
}

const saat = {
  sync: terima,
  sinyal(d) { toko.hidup.sinyal = d; kabari("hidup"); },
  monitor(d) { toko.hidup.monitor = d; kabari("hidup"); },
  media(d) { toko.hidup.media = d; kabari("hidup"); },
  devices(d) { toko.perangkat = d.devices; kabari("perangkat"); },
  press(d) {
    toko.aktivitas = [d, ...toko.aktivitas].slice(0, 100);
    kilatkan(d.keyId, d.ok);
    if (d.perangkat && !d.ok) pesan(`${d.label || "Tombol"} gagal dari ${d.perangkat}: ${d.message}`, { jenis: "galat" });
    kabari("aktivitas");
  },
  profil(d) { if (!toko.sunting) keHalaman(d.pageId); },
  async izin(d) {
    /* Ponsel menekan tombol skrip yang belum disetujui di komputer ini. */
    const t = cariTombol(d.keyId);
    if (t) mintaIzin({ halaman: d.pageId, id: d.keyId, kedua: d.kedua, skrip: d.skrip || skripDi(t.kunci, d.kedua), dari: d.dari });
  },
};

function skripDi(k, kedua) {
  const hasil = [];
  const jalan = (a) => {
    if (!a) return;
    if (a.type === "skrip" && !a.izin) hasil.push({ target: a.target, args: a.args });
    for (const s of a.steps || []) jalan(s.action);
    jalan(a.aktif);
    jalan(a.tidakAktif);
  };
  jalan(kedua ? k.actionKedua : k.action);
  return hasil;
}

/* ----------------------------------------------------------------- bingkai --- */

let modulKini = null;

function gambarRel() {
  isikan($(".rel"), Object.entries(LAYAR).map(([id, l]) => el("button", {
    type: "button", class: id === "setelan" ? "bawah" : "", "aria-current": id === toko.layar ? "page" : null, onclick: () => keLayar(id),
  }, ikon(l.ikon + (id === toko.layar ? "-p" : "")), el("span", null, l.nama))));
}

function gambarLayar() {
  modulKini?.tutup();
  modulKini = LAYAR[toko.layar].modul || null;
  gambarRel();
  $(".papan").hidden = Boolean(modulKini);
  const l = $(".layar");
  l.hidden = !modulKini;
  l.dataset.layar = toko.layar;
  l.replaceChildren();
  if (modulKini) {
    if (toko.sunting) modeSunting(false);
    modulKini.buka(l);
    l.scrollTop = 0;
  }
}

function gambarAlat() {
  const alat = $(".papan-alat");
  const kunci = toko.deck.settings.terkunci;
  isikan(alat,
    toko.sunting && [
      el("span.simpan", { role: "status", data: { simpan: toko.simpan } }, { gagal: "Belum tersimpan, mencoba lagi", menyimpan: "Menyimpan…", menunggu: "Menyimpan…", beres: "Tersimpan" }[toko.simpan]),
      tombolIkon("k-undo", "Urungkan (Ctrl+Z)", urungkan, { disabled: !bisaUrung() }),
      tombolIkon("k-redo", "Ulangi (Ctrl+Y)", ulangi, { disabled: !bisaUlang() }),
    ],
    kunci
      ? el("button.tbl", { type: "button", onclick: () => ubahSetelan("terkunci", false) }, ikon("k-lock"), "Buka kunci")
      : el("button.tbl", { type: "button", class: toko.sunting ? "utama" : "", "aria-pressed": String(toko.sunting), title: "Ctrl+E", onclick: () => modeSunting(!toko.sunting) },
        ikon(toko.sunting ? "k-check" : "k-pencil"), toko.sunting ? "Selesai" : "Sunting"));
}

function gambarPemberitahuan(teks) {
  const p = $(".pemberitahuan");
  p.hidden = !teks;
  if (teks) isikan(p, ikon("k-info"), el("span", null, teks), tombolIkon("k-close", "Tutup pemberitahuan", () => { p.hidden = true; minta("/api/pemberitahuan/tutup", {}).catch(galat); }));
}

function perbarui(apa, sumber) {
  if (apa === "layar") gambarLayar();
  if (apa === "deck") terapkanTema(toko.deck.settings);
  if (apa === "deck" || apa === "pilih") { gambarPapan(); gambarAlat(); if (sumber !== "inspektur") gambarInspektur(); }
  if (apa === "simpan") gambarAlat();
  if (apa === "hidup") { segarkanHidup(); tandaiMenyala(); segarkanStatus(); }
  if (apa === "perangkat") segarkanStatus();
  modulKini?.saat(apa, sumber);
}

/* ---------------------------------------------------------------- pintasan --- */

const mengetik = (t) => t.closest?.("input:not([type=radio], [type=checkbox], [type=range]), textarea, select");

document.addEventListener("keydown", (e) => {
  if (!toko.deck || document.querySelector("dialog[open]")) return;
  const t = e.key.toLowerCase();
  const ctrl = e.ctrlKey && !e.altKey;
  if (ctrl && t === "k") { e.preventDefault(); bukaPerintah(); return; }
  if (ctrl && t === "e") { e.preventDefault(); keLayar("papan"); modeSunting(!toko.sunting); return; }
  if (ctrl && /^[1-9]$/.test(t)) {
    const h = toko.deck.pages[Number(t) - 1];
    if (h) { e.preventDefault(); keLayar("papan"); keHalaman(h.id); }
    return;
  }
  if (toko.layar !== "papan") return;
  if (e.key === "Escape") {
    if (document.querySelector(".menu:popover-open")) return;
    if (toko.sunting && toko.pilih >= 0) pilihPetak(-1);
    else if (toko.sunting) modeSunting(false);
    else if (toko.folder) keluarFolder();
    return;
  }
  if (!toko.sunting || mengetik(e.target)) return;
  if (ctrl && t === "z" && !e.shiftKey) { e.preventDefault(); urungkan(); }
  if (ctrl && (t === "y" || (t === "z" && e.shiftKey))) { e.preventDefault(); ulangi(); }
});

/* Menu bawaan browser tidak berguna di aplikasi, kecuali di kolom teks. */
document.addEventListener("contextmenu", (e) => { if (!mengetik(e.target)) e.preventDefault(); });

/* ------------------------------------------------------------------- mulai --- */

async function mulai() {
  try {
    const [s] = await Promise.all([minta("/api/state"), muatIkon()]);
    toko.deck = null;
    pasangPapan($(".papan-utama"));
    pasangInspektur($(".inspektur"));
    pasangStatus($(".status"));
    dengar(perbarui);
    terima(s);
    gambarLayar();
    pasangJendela($(".bilah"));
    $(".cari").addEventListener("click", bukaPerintah);
    document.body.classList.add("siap");
  } catch (e) {
    isikan($(".papan-utama"), el("div.kosong", null, el("h2", null, "KumiDeck belum bisa dibuka"), el("p", null, e.message), el("button.tbl.utama", { type: "button", onclick: () => location.reload() }, "Coba lagi")));
    document.body.classList.add("siap");
    if (!(e instanceof TypeError)) return;
    throw e;
  }
  aliran(saat, (st) => document.body.classList.toggle("terputus", st !== "tersambung"));
  /* Jam di label dan widget harus tepat di pergantian menit. */
  const detak = () => { kabari("hidup"); setTimeout(detak, 60050 - (Date.now() % 60000)); };
  setTimeout(detak, 60050 - (Date.now() % 60000));
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => terapkanTema(toko.deck.settings));
  addEventListener("pagehide", () => { simpanSekarang().catch(() => {}); });
  if (toko.deck.settings.periksaPembaruan) setTimeout(() => setelan.periksaRilis(false), 4000);
}
mulai();
