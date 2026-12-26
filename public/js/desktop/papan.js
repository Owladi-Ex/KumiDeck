/* Papan tombol: menekan saat dipakai, menyeret dan memilih saat menyunting. */

import { minta } from "../inti/api.js";
import { ringkasTombol } from "../inti/aksi.js";
import { $, dialog, el, galat, ikon, isikan, menu, pesan, tombolIkon } from "../inti/dom.js";
import { gayaUbin, hidupkah, isiUbin, kilat, namaUbin, segarkanUbin, tata } from "../inti/ubin.js";
import {
  baris, cariTombol, halamanKini, hapusTombol, kabari, keHalaman, keluarFolder, kolom, masukFolder, modeSunting, petakKosong,
  pilihPetak, pindahkan, salinan, simpanSekarang, taruh, tempat, toko, ubahTombol, wadah,
} from "./toko.js";
import { menuHalaman, tambahHalaman } from "./halaman.js";
import { bunyiKetuk } from "./bunyi.js";

let grid;
let tab;
let papanKlip = null;
let fokus = 0;

export function pasangPapan(akar) {
  tab = el("div.tab-daftar", { role: "tablist", "aria-label": "Halaman papan" });
  grid = el("div.papan-grid", { role: "group", "aria-label": "Tombol papan" });
  akar.append(
    el("div.papan-kepala", null, el("div.papan-jejak"), tab, el("div.papan-alat")),
    el("div.papan-ruang", null, grid),
  );
  grid.addEventListener("click", klik);
  grid.addEventListener("contextmenu", klikKanan);
  grid.addEventListener("keydown", papanKetik);
  grid.addEventListener("pointerdown", mulaiSeret);
}

/* ------------------------------------------------------------------ gambar --- */

export function gambarPapan() {
  const w = wadah();
  const diFolder = Boolean(toko.folder);
  gambarTab(diFolder);
  const h = halamanKini();
  const ruang = grid.parentElement;
  ruang.style.setProperty("--kolom", kolom());
  ruang.style.setProperty("--baris", baris());
  ruang.style.setProperty("--skala", h.skala / 100);
  ruang.style.setProperty("--warna-halaman", h.warna || "transparent");
  ruang.classList.toggle("berwarna", Boolean(h.warna));
  document.body.classList.toggle("menyunting", toko.sunting);
  const petak = tata(w.keys, kolom(), baris());
  if (!petak.some((p) => p.slot === fokus)) fokus = 0;
  const adaFokus = grid.contains(document.activeElement);
  isikan(grid, petak.map(buatPetak));
  tandaiMenyala();
  if (adaFokus) $(`[data-slot="${fokus}"]`, grid)?.focus({ preventScroll: true });
  if (!toko.sunting && !w.keys.some(Boolean)) {
    grid.append(el("div.papan-kosong", null,
      el("p", null, diFolder ? "Folder ini masih kosong." : "Halaman ini masih kosong."),
      el("button.tbl.utama", { type: "button", onclick: () => modeSunting(true, 0) }, "Isi tombol pertama")));
  }
}

function buatPetak({ slot, kunci, kol, bar, c, r }) {
  const letak = { "grid-column": `${kol + 1} / span ${c}`, "grid-row": `${bar + 1} / span ${r}` };
  const dipilih = toko.sunting && toko.pilih === slot;
  const umum = {
    type: "button", tabindex: slot === fokus ? "0" : "-1",
    "aria-pressed": toko.sunting ? String(dipilih) : null,
  };
  if (!kunci) {
    return el("button.petak", {
      ...umum, data: { slot }, style: letak,
      "aria-label": `Petak kosong, baris ${bar + 1} kolom ${kol + 1}`,
      class: dipilih ? "dipilih" : "",
    }, ikon("k-plus"));
  }
  const e = el("button.ubin", {
    ...umum,
    data: { slot, id: kunci.id, varian: kunci.variant, ...(kunci.widget ? { widget: kunci.widget.type } : {}) },
    style: { ...letak, ...gayaUbin(kunci) },
    class: [dipilih && "dipilih", kunci.folder && "folder", kunci.warna && "berwarna"].filter(Boolean).join(" "),
    title: ringkasTombol(kunci, toko.deck),
    "aria-label": namaUbin(kunci, toko.hidup),
  }, isiUbin(kunci, toko.hidup));
  return e;
}

/** Perbarui hanya tombol yang memuat data hidup. */
export function segarkanHidup() {
  for (const k of wadah().keys) {
    if (!k || !hidupkah(k)) continue;
    const e = ubin(k.id);
    if (e) segarkanUbin(e, k, toko.hidup);
  }
}
export function tandaiMenyala() {
  const m = new Set(toko.hidup.sinyal.menyala || []);
  for (const e of grid.querySelectorAll(".ubin")) e.classList.toggle("menyala", m.has(e.dataset.id));
}
const ubin = (id) => grid.querySelector(`[data-id="${CSS.escape(id)}"]`);
export const kilatkan = (id, ok) => kilat(ubin(id), ok);

function gambarTab(diFolder) {
  const jejak = $(".papan-jejak");
  jejak.hidden = !diFolder;
  tab.hidden = diFolder;
  if (diFolder) {
    isikan(jejak, tombolIkon("k-arrow-left", "Kembali", keluarFolder),
      el("span", null, halamanKini().name), ikon("k-chevron-right"), el("strong", null, wadah().label || "Folder"));
  }
  isikan(tab, toko.deck.pages.map((h) => el("button.tab", {
    type: "button", role: "tab", "aria-selected": String(h.id === halamanKini().id),
    data: { halaman: h.id },
    tabindex: h.id === halamanKini().id ? "0" : "-1",
    onclick: () => keHalaman(h.id),
    ondblclick: () => menuHalaman(h, {}),
    oncontextmenu: (e) => { e.preventDefault(); menuHalaman(h, { x: e.clientX, y: e.clientY }); },
    onkeydown: tabKetik,
  }, h.name, h.id === toko.deck.settings.home && el("span.tab-awal", { title: "Halaman awal" }, ikon("k-home")))),
  el("button.tab.tab-tambah", { type: "button", title: "Tambah halaman", "aria-label": "Tambah halaman", onclick: tambahHalaman }, ikon("k-plus")));
  tab.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest", inline: "nearest" });
}
function tabKetik(e) {
  const d = toko.deck.pages;
  const i = d.findIndex((h) => h.id === halamanKini().id);
  const ke = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: d.length - 1 }[e.key];
  if (ke === undefined) return;
  e.preventDefault();
  keHalaman(d[(ke + d.length) % d.length].id);
  tab.querySelector('[aria-selected="true"]')?.focus();
}

/* ------------------------------------------------------------------- tekan --- */

function klik(e) {
  if (baruSeret) return;
  const p = e.target.closest("[data-slot]");
  if (!p) return;
  const slot = Number(p.dataset.slot);
  fokus = slot;
  const k = wadah().keys[slot];
  if (toko.sunting) { pilihPetak(slot); return; }
  if (!k) { modeSunting(true, slot); return; }
  tekan(k.id);
}

/** Tekan tombol di halaman mana pun. `kedua` untuk aksi tekan lama. */
export async function tekan(id, kedua = false) {
  const t = cariTombol(id);
  if (!t) return;
  const { kunci: k, halaman } = t;
  if (k.folder && !kedua) { keHalaman(halaman.id, k.id); return; }
  bunyiKetuk();
  const e = ubin(id);
  e?.classList.add("jalan");
  try {
    await simpanSekarang();
    const j = k.widget?.type === "media" && k.action.type === "kosong"
      ? await minta("/api/aksi", { type: "media", cmd: "playpause" })
      : await minta("/api/press", { pageId: halaman.id, keyId: id, kedua });
    selesaiTekan(j);
  } catch (g) {
    if (g.kode === "butuh-izin") mintaIzin({ halaman: halaman.id, id, kedua, skrip: g.data.skrip });
    else galat(g);
  } finally {
    ubin(id)?.classList.remove("jalan");
  }
}

function selesaiTekan(j) {
  if (j.navigate) keHalaman(j.navigate);
  if (j.volume) {
    toko.hidup.sinyal = { ...toko.hidup.sinyal, volume: j.volume };
    kabari("hidup");
  }
  if (!j.ok) pesan(j.message, { jenis: "galat" });
}

/** Tunjukkan persis berkas yang akan dijalankan sebelum meminta persetujuan. */
export function mintaIzin({ halaman, id, kedua, skrip, dari }) {
  if ($(`dialog[data-izin="${CSS.escape(id)}"]`)) return;
  const k = cariTombol(id)?.kunci;
  const d = dialog({
    judul: "Izinkan skrip ini?",
    kelas: "dialog-kecil",
    isi: () => [
      el("p", null, dari ? `${dari} menekan “${k?.label || "tombol"}”, yang menjalankan:` : `“${k?.label || "Tombol ini"}” akan menjalankan:`),
      el("ul.daftar-skrip", null, skrip.map((s) => el("li", null, el("code", null, [s.target || s.nama, s.args].filter(Boolean).join(" "))))),
      el("p.redup", null, "Skrip bisa mengubah apa pun di komputer ini. Izinkan hanya kalau kamu tahu isinya. KumiDeck akan mengingat pilihanmu sampai berkasnya diganti."),
    ],
    kaki: (tutup) => [
      el("button.tbl", { type: "button", onclick: tutup }, "Jangan jalankan"),
      el("button.tbl.utama", {
        type: "button",
        onclick: async () => {
          tutup();
          try { selesaiTekan(await minta("/api/press/izinkan", { pageId: halaman, keyId: id, kedua })); } catch (g) { galat(g); }
        },
      }, "Izinkan dan jalankan"),
    ],
  });
  d.dataset.izin = id;
}

/* -------------------------------------------------------------------- menu --- */

function klikKanan(e) {
  const p = e.target.closest("[data-slot]");
  if (!p) return;
  e.preventDefault();
  const r = p.getBoundingClientRect();
  const lewatPapanKetik = !e.clientX && !e.clientY;
  menuPetak(Number(p.dataset.slot), lewatPapanKetik ? { x: r.left + 12, y: r.top + 12 } : { x: e.clientX, y: e.clientY });
}

export function menuPetak(slot, letak) {
  const k = wadah().keys[slot];
  const terkunci = toko.deck.settings.terkunci;
  const t = tempat(slot);
  if (!k) {
    menu([
      { teks: "Isi petak ini", ikon: "k-plus", mati: terkunci, aksi: () => modeSunting(true, slot) },
      { teks: "Tempel tombol", ikon: "k-upload", pintasan: "Ctrl V", mati: terkunci || !papanKlip, aksi: () => tempel(slot) },
    ], { ...letak, nama: "Petak kosong" });
    return;
  }
  menu([
    k.folder
      ? { teks: "Buka folder", ikon: "k-folder", aksi: () => keHalaman(toko.halaman, k.id) }
      : { teks: "Tekan sekarang", ikon: "k-play", aksi: () => tekan(k.id) },
    k.actionKedua && k.actionKedua.type !== "kosong" && { teks: "Jalankan aksi tekan lama", ikon: "k-clock", aksi: () => tekan(k.id, true) },
    "-",
    { teks: "Sunting", ikon: "k-pencil", mati: terkunci, aksi: () => modeSunting(true, slot) },
    { teks: "Duplikat", ikon: "k-layers", pintasan: "Ctrl D", mati: terkunci, aksi: () => duplikat(slot) },
    { teks: "Salin", ikon: "k-copy", pintasan: "Ctrl C", aksi: () => salinTombol(slot) },
    { teks: "Tempel di sini", ikon: "k-upload", pintasan: "Ctrl V", mati: terkunci || !papanKlip, aksi: () => tempel(slot) },
    !k.folder && !toko.folder && { teks: "Pindah ke folder…", ikon: "k-folder", mati: terkunci || !wadah().keys.some((x) => x?.folder), aksi: () => menuFolder(k.id, letak) },
    toko.deck.pages.length > 1 && { teks: "Pindah ke halaman…", ikon: "k-book", mati: terkunci, aksi: () => menuPindahHalaman(t, letak) },
    "-",
    { teks: "Hapus", ikon: "k-trash", pintasan: "Del", bahaya: true, mati: terkunci, aksi: () => hapusTombol(k.id) },
  ], { ...letak, nama: k.label || "Tombol" });
}
function menuFolder(id, letak) {
  menu(wadah().keys.filter((x) => x?.folder).map((f) => ({ teks: f.label || "Folder", ikon: "k-folder", aksi: () => masukFolder(id, f.id) })), { ...letak, nama: "Pilih folder" });
}
function menuPindahHalaman(asal, letak) {
  menu(toko.deck.pages.filter((h) => h.id !== asal.halaman).map((h) => {
    const slot = petakKosong(h);
    return { teks: h.name + (slot < 0 ? " (penuh)" : ""), ikon: "k-book", mati: slot < 0, aksi: () => { pindahkan(asal, { halaman: h.id, folder: "", slot }); pesan("Dipindah ke " + h.name + "."); } };
  }), { ...letak, nama: "Pilih halaman" });
}

/* --------------------------------------------------- salin, tempel, hapus --- */

function salinTombol(slot) {
  const k = wadah().keys[slot];
  if (!k) return;
  papanKlip = structuredClone(k);
  pesan("Tombol disalin.");
}
function tempel(slot) {
  if (!papanKlip) return;
  if (papanKlip.folder && toko.folder) { pesan("Folder tidak bisa ditaruh di dalam folder lain.", { jenis: "galat" }); return; }
  const tuju = wadah().keys[slot] ? petakKosong() : slot;
  if (tuju < 0) { pesan("Tidak ada petak kosong di halaman ini.", { jenis: "galat" }); return; }
  taruh(tempat(tuju), salinan(papanKlip));
  if (toko.sunting) pilihPetak(tuju);
}
function duplikat(slot) {
  const k = wadah().keys[slot];
  const tuju = petakKosong();
  if (!k) return;
  if (tuju < 0) { pesan("Tidak ada petak kosong di halaman ini.", { jenis: "galat" }); return; }
  taruh(tempat(tuju), salinan(k));
  if (toko.sunting) pilihPetak(tuju);
}

/* ------------------------------------------------------------- papan ketik --- */

function papanKetik(e) {
  const p = e.target.closest("[data-slot]");
  if (!p) return;
  const slot = Number(p.dataset.slot);
  const arah = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
  if (arah) {
    e.preventDefault();
    const petak = tata(wadah().keys, kolom(), baris());
    const kini = petak.find((x) => x.slot === slot);
    const x = arah[0] > 0 ? kini.kol + kini.c : kini.kol + arah[0];
    const y = arah[1] > 0 ? kini.bar + kini.r : kini.bar + arah[1];
    const tuju = petak.find((q) => x >= q.kol && x < q.kol + q.c && y >= q.bar && y < q.bar + q.r);
    if (!tuju) return;
    if (e.altKey && toko.sunting && wadah().keys[slot]) {
      if (pindahkan(tempat(slot), tempat(tuju.slot))) { fokus = tuju.slot; pilihPetak(tuju.slot); }
    } else {
      fokus = tuju.slot;
      if (toko.sunting) pilihPetak(tuju.slot);
    }
    grid.querySelectorAll("[data-slot]").forEach((q) => { q.tabIndex = Number(q.dataset.slot) === fokus ? 0 : -1; });
    $(`[data-slot="${fokus}"]`, grid)?.focus();
    return;
  }
  const bisa = !toko.deck.settings.terkunci;
  const tbl = e.key.toLowerCase();
  if (e.ctrlKey && tbl === "c") { e.preventDefault(); salinTombol(slot); }
  else if (e.ctrlKey && tbl === "v" && bisa) { e.preventDefault(); tempel(slot); }
  else if (e.ctrlKey && tbl === "d" && bisa) { e.preventDefault(); duplikat(slot); }
  else if (e.key === "Delete" && toko.sunting && wadah().keys[slot]) { e.preventDefault(); hapusTombol(wadah().keys[slot].id); }
  else if (e.shiftKey && e.key === "Enter" && !toko.sunting && wadah().keys[slot]?.actionKedua) { e.preventDefault(); tekan(wadah().keys[slot].id, true); }
}

/* ------------------------------------------------------- tekan lama & seret --- */

let baruSeret = false;

/** Tahan 500 ms menjalankan aksi kedua; di mode sunting, geser memindahkan. */
function mulaiSeret(e) {
  const p = e.target.closest(".ubin");
  if (!p || e.button !== 0) return;
  baruSeret = false;
  const slot = Number(p.dataset.slot);
  const k = wadah().keys[slot];
  if (!toko.sunting) {
    if (!k.actionKedua || k.actionKedua.type === "kosong") return;
    const batal = () => { clearTimeout(tahan); p.classList.remove("ditahan"); lepas(); };
    const gerak = (g) => { if (Math.hypot(g.clientX - e.clientX, g.clientY - e.clientY) > 8) batal(); };
    const lepas = dengarkan({ pointerup: batal, pointercancel: batal, pointermove: gerak });
    p.classList.add("ditahan");
    const tahan = setTimeout(() => { batal(); baruSeret = true; tekan(k.id, true); lupakanSeret(); }, 500);
    return;
  }

  const asal = tempat(slot);
  const kotak = p.getBoundingClientRect();
  let bayang = null;
  let tujuan = null;
  let jedaTab = 0;
  let tabKini = null;

  const gerak = (g) => {
    if (g.pointerId !== e.pointerId) return;
    if (!bayang) {
      if (Math.hypot(g.clientX - e.clientX, g.clientY - e.clientY) < 6) return;
      bayang = p.cloneNode(true);
      bayang.removeAttribute("data-slot");
      bayang.setAttribute("aria-hidden", "true");
      bayang.classList.add("bayang-seret");
      Object.assign(bayang.style, { width: kotak.width + "px", height: kotak.height + "px", left: kotak.left + "px", top: kotak.top + "px" });
      document.body.append(bayang);
      document.documentElement.classList.add("menyeret");
      p.classList.add("diangkat");
    }
    bayang.style.translate = `${g.clientX - e.clientX}px ${g.clientY - e.clientY}px`;
    const bawah = document.elementFromPoint(g.clientX, g.clientY);
    const petak = bawah?.closest?.(".papan-grid [data-slot]") || null;
    if (petak !== tujuan) {
      tujuan?.classList.remove("tujuan");
      tujuan = petak;
      tujuan?.classList.add("tujuan");
    }
    /* Berhenti sejenak di atas tab memindahkan papan ke halaman itu. */
    const t = bawah?.closest?.(".tab[data-halaman]") || null;
    if (t !== tabKini) {
      clearTimeout(jedaTab);
      tabKini = t;
      if (t && t.dataset.halaman !== toko.halaman) jedaTab = setTimeout(() => { keHalaman(t.dataset.halaman); tujuan = null; }, 450);
    }
  };
  const bersihkan = () => {
    lepas();
    clearTimeout(jedaTab);
    bayang?.remove();
    document.documentElement.classList.remove("menyeret");
    tujuan?.classList.remove("tujuan");
    p.classList.remove("diangkat");
  };
  const selesai = (g) => {
    if (g.pointerId !== e.pointerId) return;
    const ke = tujuan && Number(tujuan.dataset.slot);
    const jalan = Boolean(bayang);
    bersihkan();
    if (!jalan) return;
    baruSeret = true;
    lupakanSeret();
    if (ke === null || ke === undefined || Number.isNaN(ke)) return;
    const isi = wadah().keys[ke];
    if (isi?.folder && isi.id !== k.id && !k.folder && !asal.folder) { masukFolder(k.id, isi.id); return; }
    if (pindahkan(asal, tempat(ke))) { fokus = ke; pilihPetak(ke); }
  };
  const batalSeret = (g) => {
    if (g.key !== "Escape" || !bayang) return;
    g.preventDefault();
    g.stopPropagation();
    bersihkan();
    baruSeret = true;
    lupakanSeret();
    if (toko.halaman !== asal.halaman) keHalaman(asal.halaman, asal.folder);
  };
  const lepas = dengarkan({ pointermove: gerak, pointerup: selesai, pointercancel: bersihkan, keydown: batalSeret });
}
/* Klik yang menyusul sesudah seretan bukan ketukan. */
const lupakanSeret = () => setTimeout(() => { baruSeret = false; }, 0);

function dengarkan(peta) {
  for (const [n, f] of Object.entries(peta)) document.addEventListener(n, f, true);
  return () => { for (const [n, f] of Object.entries(peta)) document.removeEventListener(n, f, true); };
}

/** Dipakai tombol "Lebar" di panel sunting. */
export const setSpan = (id, c, r) => ubahTombol(id, (k) => { k.span = c > 1 || r > 1 ? { c, r } : undefined; });
