/* Papan di ponsel: ketuk, tahan untuk aksi kedua, usap untuk ganti halaman. */

import { minta } from "../inti/api.js";
import { $, el, galat, ikon, isikan, pesan, tombolIkon } from "../inti/dom.js";
import { gayaUbin, hidupkah, isiUbin, kilat, namaUbin, segarkanUbin, tata } from "../inti/ubin.js";
import { folder, getar, halaman, kini, pilihanLokal } from "./keadaan.js";

let grid;
let ruang;
let pindah;

export function pasangPapan(akar, saatPindah) {
  pindah = saatPindah;
  grid = el("div.papan-grid", { role: "group", "aria-label": "Tombol papan" });
  ruang = el("div.papan-ruang", null, grid);
  akar.append(ruang);
  grid.addEventListener("pointerdown", sentuh);
  grid.addEventListener("contextmenu", (e) => e.preventDefault());
  /* Papan ketik dan pembaca layar tidak mengirim pointer. */
  grid.addEventListener("click", (e) => { if (e.detail === 0) tekan(cari(e.target.closest(".ubin")?.dataset.id)); });
  new ResizeObserver(() => { if (kini.deck && tegak() !== terakhirTegak) gambarPapan(); }).observe(ruang);
}

const tegak = () => ruang.clientHeight > ruang.clientWidth;
let terakhirTegak;

/**
 * Papan lebar di layar tegak disusun ulang dengan urutan yang sama, supaya
 * tombolnya tetap cukup besar untuk jempol.
 */
function susun(keys) {
  const { columns, rows } = kini.deck.profile;
  const petak = tata(keys, columns, rows);
  terakhirTegak = tegak();
  if (pilihanLokal.asli) return { petak, kolom: columns, baris: rows };
  if (terakhirTegak === rows > columns || columns === rows) {
    /* Baris kosong di bawah hanya mengecilkan tombol lain. */
    return { petak, kolom: columns, baris: Math.max(1, ...petak.filter((p) => p.kunci).map((p) => p.bar + p.r)) };
  }
  const kolom = rows;
  while (petak.length && !petak.at(-1).kunci) petak.pop();
  const isi = new Set();
  let baris = 1;
  for (const p of petak) {
    const [c, r] = [Math.min(p.c, kolom), p.r];
    for (let s = 0; ; s++) {
      const [x, y] = [s % kolom, Math.floor(s / kolom)];
      const sel = Array.from({ length: c * r }, (_, i) => (y + Math.floor(i / c)) * kolom + x + (i % c));
      if (x + c > kolom || sel.some((n) => isi.has(n))) continue;
      sel.forEach((n) => isi.add(n));
      Object.assign(p, { kol: x, bar: y, c, r });
      baris = Math.max(baris, y + r);
      break;
    }
  }
  return { petak, kolom, baris };
}

export function gambarPapan() {
  const h = halaman();
  if (!h) return;
  const f = folder();
  const { petak, kolom, baris } = susun((f || h).keys);
  ruang.style.setProperty("--kolom", kolom);
  ruang.style.setProperty("--baris", baris);
  ruang.style.setProperty("--skala", h.skala / 100);
  ruang.style.setProperty("--warna-halaman", h.warna || "transparent");
  ruang.classList.toggle("berwarna", Boolean(h.warna));
  isikan(grid, petak.filter((p) => p.kunci).map((p) => el("button.ubin", {
    type: "button",
    data: { id: p.kunci.id, varian: p.kunci.variant, ...(p.kunci.widget ? { widget: p.kunci.widget.type } : {}) },
    style: { "grid-column": `${p.kol + 1} / span ${p.c}`, "grid-row": `${p.bar + 1} / span ${p.r}`, ...gayaUbin(p.kunci) },
    class: p.kunci.warna ? "berwarna" : "",
    "aria-label": namaUbin(p.kunci, kini.hidup),
  }, isiUbin(p.kunci, kini.hidup))));
  if (!grid.childElementCount) grid.append(el("p.papan-kosong", null, f ? "Folder ini masih kosong." : "Halaman ini masih kosong. Isi tombolnya di komputer."));
  tandaiMenyala();
}

export function kepalaFolder(kembali) {
  const f = folder();
  return f && [tombolIkon("k-arrow-left", "Kembali", kembali), el("strong", null, f.label || "Folder")];
}

const cari = (id) => {
  for (const k of (folder() || halaman())?.keys || []) if (k?.id === id) return k;
  return null;
};
const ubin = (id) => grid.querySelector(`[data-id="${CSS.escape(id)}"]`);
export const kilatkan = (id, ok) => { const e = ubin(id); if (e) kilat(e, ok); };

export function segarkanHidup() {
  if (!kini.deck || !halaman()) return;
  for (const k of (folder() || halaman()).keys) {
    if (!k || !hidupkah(k)) continue;
    const e = ubin(k.id);
    if (e) segarkanUbin(e, k, kini.hidup);
  }
  tandaiMenyala();
}
function tandaiMenyala() {
  const m = new Set(kini.hidup.sinyal.menyala || []);
  for (const e of grid.querySelectorAll(".ubin")) e.classList.toggle("menyala", m.has(e.dataset.id));
}

/* ----------------------------------------------------------------- sentuh --- */

function sentuh(e) {
  if (e.button > 0 || !e.isPrimary) return;
  const p = e.target.closest(".ubin");
  const k = p && cari(p.dataset.id);
  const lama = k?.actionKedua && k.actionKedua.type !== "kosong";
  let habis = false;
  if (k) getar();
  if (lama) p.classList.add("ditahan");
  const tahan = lama && setTimeout(() => { habis = true; bersih(); getar([10, 40, 18]); tekan(k, true); }, 500);
  const gerak = (g) => {
    if (g.pointerId !== e.pointerId || habis) return;
    if (Math.hypot(g.clientX - e.clientX, g.clientY - e.clientY) > 12) { clearTimeout(tahan); p?.classList.remove("ditahan"); }
  };
  const lepas = (g) => {
    if (g.pointerId !== e.pointerId) return;
    bersih();
    if (habis || g.type === "pointercancel") return;
    const [dx, dy] = [g.clientX - e.clientX, g.clientY - e.clientY];
    if (Math.abs(dx) > 56 && Math.abs(dx) > 2 * Math.abs(dy)) { if (!kini.folder) usap(dx < 0 ? 1 : -1); return; }
    if (k && Math.hypot(dx, dy) < 24) tekan(k);
  };
  const bersih = () => {
    clearTimeout(tahan);
    p?.classList.remove("ditahan");
    removeEventListener("pointermove", gerak);
    removeEventListener("pointerup", lepas);
    removeEventListener("pointercancel", lepas);
  };
  addEventListener("pointermove", gerak);
  addEventListener("pointerup", lepas);
  addEventListener("pointercancel", lepas);
}

function usap(n) {
  const d = kini.deck.pages;
  const i = d.findIndex((h) => h.id === kini.tab) + n;
  if (d[i]) { getar(8); pindah(d[i].id); }
}

async function tekan(k, kedua = false) {
  if (!k) return;
  if (k.folder && !kedua) { pindah(kini.tab, k.id); return; }
  const halamanId = kini.tab;
  ubin(k.id)?.classList.add("jalan");
  try {
    const j = k.widget?.type === "media" && k.action.type === "kosong"
      ? await minta("/api/aksi", { type: "media", cmd: "playpause" })
      : await minta("/api/press", { pageId: halamanId, keyId: k.id, kedua });
    if (j.navigate) pindah(j.navigate);
    if (!j.ok) { getar([30, 50, 30]); pesan(j.message, { jenis: "galat" }); }
  } catch (g) {
    getar([30, 50, 30]);
    if (g.kode === "butuh-izin") pesan(g.message);
    else galat(g);
  } finally {
    ubin(k.id)?.classList.remove("jalan");
  }
}
