/* Halaman papan: tambah, ganti nama, urutkan, warna, templat, hapus. */

import { dialog, el, menu, penggeser, pesan, tanya } from "../inti/dom.js";
import { semuaTombol } from "../inti/telusur.js";
import { baris, idBaru, keHalaman, kolom, pesanUrung, tombolBaru, toko, ubah, urungkan } from "./toko.js";
import { TEMPLAT } from "./templat.js";

const WARNA = ["", "#4F5FDB", "#17697A", "#2F6B4F", "#96601A", "#A63C55", "#6B4BB8"];

const terkunci = () => {
  if (!toko.deck.settings.terkunci) return false;
  pesan("Papan terkunci. Buka kuncinya di Setelan.", { jenis: "galat" });
  return true;
};

export function tambahHalaman() {
  if (terkunci()) return;
  if (toko.deck.pages.length >= 24) { pesan("Papan sudah punya 24 halaman, batas maksimalnya.", { jenis: "galat" }); return; }
  dialog({
    judul: "Halaman baru",
    isi: (tutup) => el("div.templat", null, TEMPLAT.map((t) => el("button.templat-kartu", {
      type: "button",
      onclick: () => { tutup(); buat(t); },
    }, el("strong", null, t.nama), el("span", null, t.ket)))),
  });
}

function buat(t) {
  const id = idBaru("h");
  const total = kolom() * baris();
  const isi = t.tombol.slice(0, total).map((k) => k && tombolBaru(k));
  const nama = t.halaman || "Halaman " + (toko.deck.pages.length + 1);
  ubah((d) => d.pages.push({ id, name: nama, skala: 100, warna: "", keys: [...structuredClone(isi), ...Array(total - isi.length).fill(null)] }));
  keHalaman(id);
  const sisa = t.tombol.length - total;
  pesan(sisa > 0 ? `Halaman ${nama} dibuat. ${sisa} tombol tidak muat di papan ${kolom()}×${baris()}.` : `Halaman ${nama} dibuat.`);
}

export function menuHalaman(h, letak) {
  const d = toko.deck.pages;
  const i = d.findIndex((x) => x.id === h.id);
  const pindah = (n) => ubah((x) => {
    const a = x.pages.findIndex((p) => p.id === h.id);
    const [p] = x.pages.splice(a, 1);
    x.pages.splice(a + n, 0, p);
  });
  const kunci = toko.deck.settings.terkunci;
  menu([
    { teks: "Atur halaman", ikon: "k-settings", mati: kunci, aksi: () => aturHalaman(h.id) },
    { teks: "Jadikan halaman awal", ikon: "k-home", mati: toko.deck.settings.home === h.id, aksi: () => { ubah((x) => { x.settings.home = h.id; }); pesan(`${h.name} jadi halaman awal.`); } },
    "-",
    { teks: "Geser ke kiri", ikon: "k-arrow-left", mati: kunci || i === 0, aksi: () => pindah(-1) },
    { teks: "Geser ke kanan", ikon: "k-arrow-right", mati: kunci || i === d.length - 1, aksi: () => pindah(1) },
    { teks: "Duplikat", ikon: "k-layers", mati: kunci || d.length >= 24, aksi: () => duplikat(h.id) },
    "-",
    { teks: "Hapus halaman", ikon: "k-trash", bahaya: true, mati: kunci || d.length < 2, aksi: () => hapus(h.id) },
  ], letak.x === undefined ? { pemicu: document.querySelector(`.tab[data-halaman="${CSS.escape(h.id)}"]`), nama: h.name } : { ...letak, nama: h.name });
}

function duplikat(id) {
  const baru = idBaru("h");
  ubah((d) => {
    const i = d.pages.findIndex((p) => p.id === id);
    if (i < 0) return;
    const s = structuredClone(d.pages[i]);
    s.id = baru;
    s.name += " (salinan)";
    for (const k of semuaTombol(s)) k.id = idBaru("k");
    d.pages.splice(i + 1, 0, s);
  });
  keHalaman(baru);
}

export async function hapus(id) {
  const h = toko.deck.pages.find((p) => p.id === id);
  const n = h.keys.filter(Boolean).length;
  if (n && !(await tanya({ judul: `Hapus halaman ${h.name}?`, isi: `${n} tombol di dalamnya ikut terhapus. Kamu masih bisa mengurungkannya sesudah ini.`, setuju: "Hapus halaman", bahaya: true }))) return;
  ubah((d) => { d.pages = d.pages.filter((p) => p.id !== id); if (d.settings.home === id) d.settings.home = ""; });
  pesanUrung(`Halaman ${h.name} dihapus.`, () => { urungkan(); keHalaman(id); });
}

export function aturHalaman(id) {
  const cari = (d) => d.pages.find((p) => p.id === id);
  const h = cari(toko.deck);
  const set = (k, v) => ubah((d) => { const x = cari(d); if (x) x[k] = v; }, { gabung: "hal-" + k + id });
  dialog({
    judul: "Atur halaman",
    kelas: "dialog-kecil",
    isi: () => [
      el("label.isian", null, el("span", null, "Nama"), el("input", { type: "text", maxlength: "40", value: h.name, autofocus: true, oninput: (e) => { if (e.target.value.trim()) set("name", e.target.value.trim()); } })),
      el("label.isian", null, el("span", null, "Ukuran ikon dan tulisan"), penggeser({ min: "60", max: "160", step: "5", value: h.skala, oninput: (e) => set("skala", Number(e.target.value)) })),
      el("fieldset.isian", null, el("legend", null, "Warna latar papan"), el("div.warna-baris", null, WARNA.map((w) => el("label.warna", { title: w || "Tanpa warna" },
        el("input", { type: "radio", name: "warna-halaman", value: w, checked: (h.warna || "") === w, onchange: () => set("warna", w) }),
        el("i", { style: { background: w || "var(--dasar)" } }))))),
    ],
  });
}
