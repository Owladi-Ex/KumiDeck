/* Keadaan papan di desktop.
   Setiap perubahan adalah fungsi kecil yang bisa diulang. Kalau server bilang
   papan sudah berubah di tempat lain, fungsi yang belum tersimpan dijalankan
   lagi di atas papan terbaru, jadi tidak ada suntingan yang hilang. */

import { minta } from "../inti/api.js";
import { bacaLokal, galat, pesan, simpanLokal, tunda } from "../inti/dom.js";
import { telusur } from "../inti/telusur.js";

export const toko = {
  deck: null,
  /** papan | suara | riwayat | proses | ponsel | setelan */
  layar: "papan",
  halaman: "",
  folder: "",
  sunting: false,
  /** Petak terpilih di mode sunting: nomor petak, atau -1. */
  pilih: -1,
  hidup: { sinyal: {}, monitor: {}, media: {}, server: {}, halaman: "" },
  perangkat: [],
  aktivitas: [],
  simpan: "beres",
};

const pendengar = new Set();
/** dengar((apa) => …) dengan apa: "layar" | "deck" | "pilih" | "hidup" | "aktivitas" | "perangkat" | "simpan" */
export const dengar = (fn) => { pendengar.add(fn); return () => pendengar.delete(fn); };
export const kabari = (apa, sumber) => pendengar.forEach((fn) => fn(apa, sumber));

/* ------------------------------------------------------------------- bacaan --- */

export const kolom = () => toko.deck.profile.columns;
export const baris = () => toko.deck.profile.rows;
export const halamanKini = () => toko.deck.pages.find((h) => h.id === toko.halaman) || toko.deck.pages[0];

export function cariTombol(id, deck = toko.deck) {
  for (const h of deck.pages) {
    const t = telusur(h, id);
    if (t) return { halaman: h, ...t };
  }
  return null;
}

/** Wadah petak yang sedang tampil: halaman, atau folder yang dibuka. */
export function wadah(deck = toko.deck) {
  const h = deck.pages.find((x) => x.id === toko.halaman) || deck.pages[0];
  if (toko.folder) {
    const f = telusur(h, toko.folder)?.kunci;
    if (f?.folder) return f;
  }
  return h;
}
/** Satu tingkat ke atas: folder induk, atau halamannya. */
export function keluarFolder() {
  const luar = telusur(halamanKini(), toko.folder)?.wadah;
  keHalaman(toko.halaman, luar?.folder ? luar.id : "");
}
export const terpilih = () => (toko.pilih >= 0 ? wadah().keys[toko.pilih] || null : null);
export const idBaru = (awalan) => `${awalan}_${crypto.getRandomValues(new Uint32Array(1))[0].toString(16).padStart(8, "0")}`;

/* ------------------------------------------------------------------- pindah --- */

export function keHalaman(id, folder = "") {
  if (!toko.deck.pages.some((h) => h.id === id)) return;
  toko.halaman = id;
  toko.folder = folder;
  toko.pilih = -1;
  simpanLokal("kumideck-halaman", id);
  kabari("pilih");
}
export function keLayar(nama) {
  if (toko.layar === nama) return;
  toko.layar = nama;
  kabari("layar");
}
export function lihatDiPapan(halaman, folder = "") {
  keHalaman(halaman, folder);
  keLayar("papan");
}
export function pilihPetak(slot) {
  toko.pilih = slot;
  kabari("pilih");
}
export function modeSunting(ya, slot = -1) {
  if (ya && toko.deck.settings.terkunci) {
    pesan("Papan terkunci.", { aksi: ["Buka kunci", () => ubahSetelan("terkunci", false)] });
    return;
  }
  toko.sunting = ya;
  toko.pilih = ya ? slot : -1;
  putusGabung();
  kabari("pilih");
}

/* -------------------------------------------------------- ubah dan urungkan --- */

let antre = [];
let terkirim = 0;
const urung = [];
const ulang = [];
let gabungTerakhir = "";

const foto = (d) => structuredClone({ pages: d.pages, profile: d.profile, otomatis: d.otomatis, home: d.settings.home });
const pasangFoto = (f) => (d) => {
  const s = structuredClone(f);
  Object.assign(d, { pages: s.pages, profile: s.profile, otomatis: s.otomatis });
  d.settings.home = s.home;
};

/** Pesan "… Urungkan" hanya berlaku untuk perubahan terakhir, jadi pesannya
    hilang begitu ada perubahan lain. */
let tutupPesan = () => {};
export function pesanUrung(teks, lakukan = urungkan) {
  tutupPesan();
  tutupPesan = pesan(teks, { aksi: ["Urungkan", lakukan] });
}

function terapkan(fn, sumber) {
  tutupPesan();
  const d = structuredClone(toko.deck);
  fn(d);
  toko.deck = d;
  antre.push(fn);
  rapikanPilihan();
  kabari("deck", sumber);
  setSimpan("menunggu");
  simpanNanti();
}

/**
 * Ubah papan. `gabung` menyatukan ketikan beruntun di satu kolom menjadi satu
 * langkah urungkan; `sumber` memberi tahu panel mana yang tidak perlu
 * menggambar ulang dirinya.
 */
export function ubah(fn, { gabung = "", sumber = "", jejak = true } = {}) {
  if (jejak) {
    if (!gabung || gabung !== gabungTerakhir) {
      urung.push(foto(toko.deck));
      if (urung.length > 60) urung.shift();
    }
    gabungTerakhir = gabung;
    ulang.length = 0;
  }
  terapkan(fn, sumber);
}
export const putusGabung = () => { gabungTerakhir = ""; };

export const bisaUrung = () => urung.length > 0;
export const bisaUlang = () => ulang.length > 0;
export function urungkan() {
  const f = urung.pop();
  if (!f) return;
  ulang.push(foto(toko.deck));
  gabungTerakhir = "";
  terapkan(pasangFoto(f));
}
export function ulangi() {
  const f = ulang.pop();
  if (!f) return;
  urung.push(foto(toko.deck));
  gabungTerakhir = "";
  terapkan(pasangFoto(f));
}

export const ubahSetelan = (kunci, nilai) => ubah((d) => { d.settings[kunci] = nilai; }, { jejak: false });

function setSimpan(s) {
  if (toko.simpan === s) return;
  toko.simpan = s;
  kabari("simpan");
}

const simpanNanti = tunda(350, () => { simpanSekarang().catch(() => {}); });
let sedang = null;

/** Kirim semua yang belum tersimpan. Dipanggil juga sebelum menekan tombol. */
export function simpanSekarang() {
  simpanNanti.batal();
  if (sedang) return sedang.then(() => (antre.length ? simpanSekarang() : undefined));
  if (!antre.length) return Promise.resolve();
  sedang = kirim().finally(() => { sedang = null; });
  return sedang.then(() => (antre.length ? simpanSekarang() : undefined));
}

async function kirim() {
  setSimpan("menyimpan");
  for (let coba = 0; coba < 4; coba++) {
    terkirim = antre.length;
    try {
      const j = await minta("/api/deck", { deck: toko.deck, rev: toko.deck.rev });
      antre.splice(0, terkirim);
      terkirim = 0;
      pasangDeck(j.deck);
      setSimpan(antre.length ? "menunggu" : "beres");
      return;
    } catch (e) {
      terkirim = 0;
      if (e.kode === "basi") { pasangDeck(e.data.deck); continue; }
      if (e.status >= 400 && e.status < 500) {
        /* Ditolak: kembali ke papan yang benar-benar tersimpan. */
        antre = [];
        const j = e.data.deck ? e.data : await minta("/api/deck");
        pasangDeck(j.deck);
        setSimpan("beres");
      } else {
        setSimpan("gagal");
        setTimeout(() => simpanNanti(), 3000);
      }
      galat(e);
      throw e;
    }
  }
  setSimpan("gagal");
}

/** Bentuk teks yang sama untuk isi yang sama: urutan bidang dan bidang kosong
    tidak dihitung, karena server melengkapi dan membuang bidang bawaan. */
export function kanonik(v) {
  return JSON.stringify(v, (_, x) => {
    if (!x || typeof x !== "object" || Array.isArray(x)) return x;
    const rapi = {};
    for (const k of Object.keys(x).sort()) {
      const n = x[k];
      if (n === null || n === undefined || n === "" || n === false || (Array.isArray(n) && !n.length)) continue;
      rapi[k] = n;
    }
    return rapi;
  });
}

/** Terima papan dari server, lalu pasang lagi suntingan yang belum tersimpan. */
export function pasangDeck(baru, sumber = "server") {
  if (toko.deck && baru.rev < toko.deck.rev) return;
  const sisa = antre;
  const d = sisa.length ? structuredClone(baru) : baru;
  for (const fn of sisa) fn(d);
  const sama = toko.deck && kanonik({ ...toko.deck, rev: 0 }) === kanonik({ ...d, rev: 0 });
  toko.deck = d;
  rapikanPilihan();
  if (!sama) kabari("deck", sumber);
}

function rapikanPilihan() {
  const d = toko.deck;
  if (!d.pages.some((h) => h.id === toko.halaman)) {
    const simpan = bacaLokal("kumideck-halaman");
    const ada = (id) => d.pages.some((h) => h.id === id) && id;
    toko.halaman = (toko.halaman ? "" : ada(d.settings.home) || ada(simpan)) || d.pages[0].id;
    toko.folder = "";
    toko.pilih = -1;
  }
  if (toko.folder && wadah() === halamanKini()) { toko.folder = ""; toko.pilih = -1; }
  if (toko.pilih >= kolom() * baris()) toko.pilih = -1;
  if (d.settings.terkunci && toko.sunting) { toko.sunting = false; toko.pilih = -1; }
  toko.hidup.halaman = halamanKini().name;
}

/* -------------------------------------------------------- pekerjaan tombol --- */

const temukan = (d, t) => {
  const h = d.pages.find((x) => x.id === t.halaman);
  if (!h) return null;
  return t.folder ? telusur(h, t.folder)?.kunci || null : h;
};
export const tempat = (slot = toko.pilih) => ({ halaman: halamanKini().id, folder: toko.folder, slot });

export function tombolBaru(isi = {}) {
  return { id: idBaru("k"), label: "", icon: "k-grid", variant: "default", action: { type: "kosong" }, folder: false, keys: [], ...structuredClone(isi) };
}

/** Salinan dengan id baru di semua lapis. */
export function salinan(k) {
  return { ...structuredClone(k), id: idBaru("k"), keys: (k.keys || []).map((a) => a && salinan(a)) };
}

export function taruh(tujuan, k) {
  ubah((d) => {
    const w = temukan(d, tujuan);
    if (w) w.keys[tujuan.slot] = structuredClone(k);
  });
}

/** Ubah satu tombol berdasarkan id, di mana pun letaknya sekarang. */
export function ubahTombol(id, fn, opsi) {
  ubah((d) => { const t = cariTombol(id, d); if (t) fn(t.kunci); }, opsi);
}

export function hapusTombol(id) {
  const t = cariTombol(id);
  if (!t) return;
  ubah((d) => { const x = cariTombol(id, d); if (x) x.wadah.keys[x.slot] = null; });
  const isi = t.kunci.folder ? t.kunci.keys.filter(Boolean).length : 0;
  pesanUrung(isi ? `Folder dan ${isi} tombol di dalamnya dihapus.` : "Tombol dihapus.");
}

/** Tukar isi dua petak. Folder tidak bisa dimasukkan ke dalam folder. */
export function pindahkan(asal, tuju) {
  if (asal.halaman === tuju.halaman && asal.folder === tuju.folder && asal.slot === tuju.slot) return true;
  const a = temukan(toko.deck, asal)?.keys[asal.slot];
  const b = temukan(toko.deck, tuju)?.keys[tuju.slot];
  if (asal.folder !== tuju.folder && ((tuju.folder && a?.folder) || (asal.folder && b?.folder))) {
    pesan("Folder tidak bisa ditaruh di dalam folder lain.", { jenis: "galat" });
    return false;
  }
  ubah((d) => {
    const wa = temukan(d, asal);
    const wb = temukan(d, tuju);
    if (!wa || !wb) return;
    [wa.keys[asal.slot], wb.keys[tuju.slot]] = [wb.keys[tuju.slot] || null, wa.keys[asal.slot] || null];
  });
  return true;
}

/** Masukkan tombol ke petak kosong pertama sebuah folder. */
export function masukFolder(id, idFolder) {
  const f = cariTombol(idFolder)?.kunci;
  const slot = Array.from({ length: kolom() * baris() }).findIndex((_, i) => !f?.keys[i]);
  if (!f || slot < 0) { pesan("Folder ini sudah penuh.", { jenis: "galat" }); return; }
  ubah((d) => {
    const x = cariTombol(id, d);
    const tuju = cariTombol(idFolder, d)?.kunci;
    if (!x || !tuju || x.kunci.folder) return;
    tuju.keys[slot] = x.kunci;
    x.wadah.keys[x.slot] = null;
  });
  pesanUrung(`Dipindah ke ${f.label || "folder"}.`);
}

export const petakKosong = (w = wadah()) => Array.from({ length: kolom() * baris() }).findIndex((_, i) => !w.keys[i]);

/* ---------------------------------------------------------- ukuran papan --- */

/** Pindahkan isi ke ukuran baru; yang tidak muat dikembalikan sebagai sisa. */
export function muatUlangPetak(keys, dari, ke) {
  const hasil = Array(ke.kolom * ke.baris).fill(null);
  const luar = [];
  keys.forEach((k, i) => {
    if (!k) return;
    const x = i % dari.kolom;
    const y = Math.floor(i / dari.kolom);
    if (x < ke.kolom && y < ke.baris) hasil[y * ke.kolom + x] = k;
    else luar.push(k);
  });
  const sisa = luar.filter((k) => {
    const s = hasil.indexOf(null);
    if (s < 0) return true;
    hasil[s] = k;
    return false;
  });
  return { hasil, sisa };
}

export function ukuranBaru(ke, terapkanJuga = true) {
  const dari = { kolom: kolom(), baris: baris() };
  const hilang = [];
  const kerja = (d, catat) => {
    const lakukan = (w) => {
      for (const k of w.keys) if (k?.folder) lakukan(k);
      const r = muatUlangPetak(w.keys, dari, ke);
      w.keys = r.hasil;
      if (catat) hilang.push(...r.sisa);
    };
    d.pages.forEach(lakukan);
    d.profile.columns = ke.kolom;
    d.profile.rows = ke.baris;
  };
  if (!terapkanJuga) { kerja(structuredClone(toko.deck), true); return hilang; }
  ubah((d) => kerja(d, false));
  return hilang;
}
