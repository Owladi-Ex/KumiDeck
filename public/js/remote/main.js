/* Titik masuk Remote: memasang ponsel, menyambung, dan menggambar layar. */

import { aliran, minta, pakaiKunci } from "../inti/api.js";
import { $, bacaLokal, el, galat, ikon, isikan, menu, muatIkon, pesan, simpanLokal, tanya, tombolIkon } from "../inti/dom.js";
import { terapkanTema } from "../inti/tema.js";
import { gambarSuara, pasangBawah, segarkanBawah, tandaiSuara } from "./bawah.js";
import { folder, halaman, kini, pilihanLokal, ubahPilihan } from "./keadaan.js";
import { gambarPapan, kepalaFolder, kilatkan, pasangPapan, segarkanHidup } from "./papan.js";

const KUNCI = "kumideck-token-remote";
const lapis = $("#lapis-pasangan");
let hentikanAliran = null;
let ajakan = null;

/* ---------------------------------------------------------------- memasang --- */

function idPerangkat() {
  let id = bacaLokal("kumideck-perangkat");
  if (!id) {
    id = "hp_" + [...crypto.getRandomValues(new Uint8Array(8))].map((n) => n.toString(16).padStart(2, "0")).join("");
    simpanLokal("kumideck-perangkat", id);
  }
  return id;
}

async function namaPerangkat() {
  const ua = navigator.userAgent;
  try {
    const { model } = await navigator.userAgentData.getHighEntropyValues(["model"]);
    if (model) return model;
  } catch { /* hanya ada di koneksi aman */ }
  if (/iPhone|iPad/.test(ua)) return /iPad/.test(ua) ? "iPad" : "iPhone";
  const m = /Android [\d.]+; ([^;)]+?)(?: Build|[;)])/.exec(ua)?.[1];
  if (m && m !== "K") return m;
  return /Android/.test(ua) ? "Ponsel Android" : "Peramban lain";
}

/** Tukar kode pasangan dengan kunci milik ponsel ini. */
async function pasangkan(kode) {
  const j = await minta("/api/pair", {
    kode: kode.replace(/[^0-9a-z]/gi, ""), deviceId: idPerangkat(), name: await namaPerangkat(),
    platform: /iPhone|iPad/.test(navigator.userAgent) ? "ios" : /Android/.test(navigator.userAgent) ? "android" : "web",
  });
  simpanLokal(KUNCI, j.token);
  pakaiKunci(j.token);
  return j.state;
}

function mintaKode(teks = "") {
  hentikanAliran?.();
  hentikanAliran = null;
  $("#galat-kode").textContent = teks;
  lapis.hidden = false;
}

$("#form-kode").addEventListener("submit", async (e) => {
  e.preventDefault();
  const isi = $("#kode").value.trim();
  if (isi.replace(/[^0-9a-z]/gi, "").length !== 8) { $("#galat-kode").textContent = "Kodenya 8 karakter, misalnya AB12-CD34."; return; }
  const t = $("#form-kode button");
  t.disabled = true;
  try { masuk(await pasangkan(isi)); } catch (g) { $("#galat-kode").textContent = g.message; } finally { t.disabled = false; }
});

async function mulai() {
  const url = new URL(location.href);
  const kode = url.searchParams.get("kode");
  if (kode) {
    /* Kode pasangan tidak perlu tertinggal di riwayat browser. */
    url.searchParams.delete("kode");
    history.replaceState(null, "", url);
    try { masuk(await pasangkan(kode)); return; } catch (g) {
      if (!bacaLokal(KUNCI)) { mintaKode(g.message); return; }
    }
  }
  const token = bacaLokal(KUNCI);
  if (!token) { mintaKode(); return; }
  /* Versi 2 menyimpan kode pasangannya sebagai kunci. Tukar diam-diam supaya
     ponsel yang sudah terpasang tidak perlu memindai ulang. */
  if (/^[0-9a-f]{8}$/i.test(token)) {
    try { masuk(await pasangkan(token)); } catch (g) {
      if (g.status === 401) { simpanLokal(KUNCI, null); mintaKode("Pasangan lama sudah tidak berlaku. Masukkan kode yang baru."); } else cobaLagi(g);
    }
    return;
  }
  pakaiKunci(token);
  try { masuk(await minta("/api/state")); } catch (g) {
    if (g.status === 401) ditolak(); else cobaLagi(g);
  }
}

function ditolak() {
  simpanLokal(KUNCI, null);
  pakaiKunci("");
  mintaKode("Ponsel ini belum terpasang atau sudah dicabut dari komputer.");
}
function cobaLagi(g) {
  isikan($(".tunggu"), el("p", null, g.message), el("button.tbl", { type: "button", onclick: () => location.reload() }, "Coba lagi"));
}

/* ------------------------------------------------------------------ layar --- */

let terpasang = false;

function masuk(s) {
  lapis.hidden = true;
  if (!terpasang) {
    terpasang = true;
    pasangPapan($(".papan"), (tab, f) => keTab(tab, f));
    pasangBawah($(".bawah"));
  }
  terima(s);
  document.body.classList.add("siap");
  hentikanAliran = aliran(saat, (st) => {
    document.body.classList.toggle("terputus", st === "putus");
    if (st === "ditolak") ditolak();
  });
}

function terima(s) {
  const berubah = !kini.deck || s.deck.rev !== kini.deck.rev;
  kini.deck = s.deck;
  Object.assign(kini.hidup, { sinyal: s.sinyal || {}, monitor: s.monitor || {}, media: s.live?.media || {}, server: s.server || {} });
  if (berubah) {
    terapkanTema(s.deck.settings);
    const ada = (id) => (id === "suara" ? s.deck.soundboard.length > 0 : s.deck.pages.some((h) => h.id === id)) && id;
    kini.tab = ada(kini.tab) || ada(s.deck.settings.home) || ada(bacaLokal("kumideck-halaman-remote")) || s.deck.pages[0].id;
    if (kini.folder && !folder()) kini.folder = "";
    gambar();
  } else segar();
}

const saat = {
  sync: terima,
  sinyal(d) { kini.hidup.sinyal = d; segar(); },
  monitor(d) { kini.hidup.monitor = d; segarkanHidup(); },
  media(d) { kini.hidup.media = d; segar(); },
  press(d) { kilatkan(d.keyId, d.ok); },
  profil(d) { if (kini.tab !== "suara") keTab(d.pageId); },
};

function segar() {
  segarkanHidup();
  segarkanBawah();
  tandaiSuara($(".suara-kisi"));
}

function keTab(tab, f = "") {
  if (tab !== "suara" && !kini.deck.pages.some((h) => h.id === tab)) return;
  /* Tombol kembali Android menutup folder, bukan aplikasinya. */
  if (f && f !== kini.folder) history.pushState({ folder: f }, "");
  else if (!f && kini.folder && history.state?.folder) { kini.tab = tab; history.back(); return; }
  kini.tab = tab;
  kini.folder = f;
  simpanLokal("kumideck-halaman-remote", tab);
  gambar();
}
addEventListener("popstate", (e) => {
  if (!kini.deck) return;
  kini.folder = e.state?.folder || "";
  if (!folder()) kini.folder = "";
  gambar();
});

function gambar() {
  const diSuara = kini.tab === "suara";
  kini.hidup.halaman = halaman()?.name || "";
  const f = kepalaFolder(() => keTab(kini.tab));
  $(".jejak").hidden = !f;
  $(".tab-daftar").hidden = Boolean(f);
  if (f) isikan($(".jejak"), f);
  const satu = (id, isi) => el("button.tab", { type: "button", role: "tab", "aria-selected": String(id === kini.tab), onclick: () => keTab(id) }, isi);
  isikan($(".tab-daftar"), kini.deck.pages.map((h) => satu(h.id, h.name)), kini.deck.soundboard.length > 0 && satu("suara", [ikon("kd-music"), "Suara"]));
  $('.tab[aria-selected="true"]')?.scrollIntoView({ block: "nearest", inline: "center" });
  $(".papan").hidden = diSuara;
  $(".suara-kisi").hidden = !diSuara;
  if (diSuara) gambarSuara($(".suara-kisi"));
  else gambarPapan();
  segarkanBawah();
}

/* ------------------------------------------------------------------- menu --- */

const penuh = () => Boolean(document.fullscreenElement);
$(".menu-buka").addEventListener("click", (e) => {
  const cek = (ya) => (ya ? "k-check" : "k-circle-dashed");
  menu([
    document.documentElement.requestFullscreen && { teks: penuh() ? "Keluar dari layar penuh" : "Layar penuh", ikon: penuh() ? "k-minimize" : "k-maximize", aksi: () => (penuh() ? document.exitFullscreen() : document.documentElement.requestFullscreen()).catch(galat) },
    ajakan && { teks: "Pasang di layar utama", ikon: "k-download", aksi: () => { ajakan.prompt(); ajakan = null; } },
    "-",
    navigator.vibrate && { teks: "Getar saat ditekan", ikon: cek(pilihanLokal.getar), aksi: () => ubahPilihan("getar", !pilihanLokal.getar) },
    { teks: "Susunan sama persis dengan komputer", ikon: cek(pilihanLokal.asli), aksi: () => { ubahPilihan("asli", !pilihanLokal.asli); gambar(); } },
    "wakeLock" in navigator && { teks: "Layar tetap menyala", ikon: cek(pilihanLokal.nyala), aksi: () => { ubahPilihan("nyala", !pilihanLokal.nyala); tahanLayar(); } },
    "-",
    { teks: "Putuskan dari komputer ini", ikon: "k-close", bahaya: true, aksi: putuskan },
  ], { pemicu: e.currentTarget, nama: "Pilihan" });
});

async function putuskan() {
  if (!(await tanya({ judul: "Putuskan ponsel ini?", isi: "Untuk memakainya lagi, pindai kode di layar Ponsel pada KumiDeck.", setuju: "Putuskan", bahaya: true }))) return;
  simpanLokal(KUNCI, null);
  pakaiKunci("");
  kini.deck = null;
  mintaKode();
}

let kunciLayar = null;
async function tahanLayar() {
  await kunciLayar?.release().catch(() => {});
  kunciLayar = null;
  if (!pilihanLokal.nyala || document.hidden) return;
  try { kunciLayar = await navigator.wakeLock.request("screen"); } catch { /* baterai lemah atau tidak diizinkan */ }
}
document.addEventListener("visibilitychange", () => { if ("wakeLock" in navigator) tahanLayar(); });
if ("wakeLock" in navigator) tahanLayar();

addEventListener("beforeinstallprompt", (e) => { e.preventDefault(); ajakan = e; });
if ("serviceWorker" in navigator) navigator.serviceWorker.register("/sw.js").catch(() => {});

/* Jam di label dan widget. */
const detak = () => { segarkanHidup(); setTimeout(detak, 60050 - (Date.now() % 60000)); };
setTimeout(detak, 60050 - (Date.now() % 60000));

muatIkon().then(mulai);
