/* Pembuat elemen, dialog, menu, dan pesan singkat. Semua teks masuk lewat
   textContent, jadi nama tombol dari papan impor tidak pernah menjadi HTML. */

const SVG = "http://www.w3.org/2000/svg";

/* data-ketik menyala selama pengguna berpindah dengan keyboard. */
const NAVIGASI = /^(Tab|Enter| |Escape|Arrow\w+|Home|End|Page\w+)$/;
addEventListener("keydown", (e) => {
  if (!e.ctrlKey && !e.altKey && !e.metaKey && NAVIGASI.test(e.key)) document.documentElement.dataset.ketik = "";
}, true);
addEventListener("pointerdown", () => { delete document.documentElement.dataset.ketik; }, true);

/**
 * el("button.utama", { onclick, "aria-label": "…" }, "Simpan")
 * Nilai null/undefined/false tidak dipasang; true dipasang sebagai atribut kosong.
 */
export function el(nama, atribut, ...isi) {
  const [tag, ...kelas] = nama.split(".");
  const e = document.createElement(tag || "div");
  if (kelas.length) e.className = kelas.join(" ");
  for (const [k, v] of Object.entries(atribut || {})) {
    if (v === null || v === undefined || v === false) continue;
    if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else if (k === "class") e.classList.add(...String(v).split(" ").filter(Boolean));
    else if (k === "style") {
      for (const [p, n] of Object.entries(v)) {
        if (n !== null && n !== undefined && n !== "") e.style.setProperty(p, n);
      }
    } else if (k === "data") Object.assign(e.dataset, v);
    else if (k === "value") e.value = v;
    else e.setAttribute(k, v === true ? "" : v);
  }
  pasang(e, isi);
  return e;
}

function pasang(e, isi) {
  for (const a of isi.flat(Infinity)) {
    if (a === null || a === undefined || a === false) continue;
    e.append(a);
  }
}

export function isikan(e, ...isi) {
  e.replaceChildren();
  pasang(e, isi);
  return e;
}

export const $ = (s, dalam = document) => dalam.querySelector(s);

/* Sprite ditaruh di dalam dokumen: acuan ke berkas luar dimuat menyusul, jadi
   ikon berkedip setiap kali papan digambar ulang. */
let asalIkon = "/assets/sprite.svg";
export async function muatIkon() {
  try {
    const r = await fetch("/assets/sprite.svg");
    const svg = new DOMParser().parseFromString(await r.text(), "image/svg+xml").documentElement;
    if (svg.nodeName !== "svg") return;
    svg.setAttribute("hidden", "");
    svg.setAttribute("aria-hidden", "true");
    document.body.prepend(document.importNode(svg, true));
    asalIkon = "";
  } catch { /* tetap memakai berkas luar */ }
}

export function ikon(id, kelas = "") {
  const s = document.createElementNS(SVG, "svg");
  s.setAttribute("class", ("ikon " + kelas).trim());
  s.setAttribute("aria-hidden", "true");
  const u = document.createElementNS(SVG, "use");
  u.setAttribute("href", asalIkon + "#" + id);
  s.append(u);
  return s;
}

/** Ganti isi hanya kalau `kunci` berubah. Ikon dimuat dari berkas sprite, jadi
    menggambar ulang ikon yang sama membuatnya berkedip. */
export function isikanBila(e, kunci, isi) {
  if (e.dataset.isi === String(kunci)) return;
  e.dataset.isi = kunci;
  isikan(e, isi());
}

/** Tombol ikon tanpa teks; namanya muncul sebagai tooltip dan untuk pembaca layar. */
export function tombolIkon(id, nama, onclick, atribut = {}) {
  return el("button.tbl-ikon", { type: "button", title: nama, "aria-label": nama, onclick, ...atribut }, ikon(id));
}

/* ------------------------------------------------------------ pesan singkat --- */

let wadahPesan;

/** pesan("Tombol dihapus.", { aksi: ["Urungkan", fn], jenis: "galat" }) */
export function pesan(teks, { aksi, jenis = "", lama } = {}) {
  if (!wadahPesan) {
    wadahPesan = el("div.pesan-wadah", { popover: "manual", role: "status", "aria-live": "polite" });
    document.body.append(wadahPesan);
  }
  const p = el("div.pesan", { data: { jenis } }, el("span", null, teks));
  const tutup = () => {
    p.remove();
    if (!wadahPesan.childElementCount) wadahPesan.hidePopover?.();
  };
  if (aksi) {
    p.append(el("button.pesan-aksi", { type: "button", onclick: () => { tutup(); aksi[1](); } }, aksi[0]));
  }
  while (wadahPesan.childElementCount >= 3) wadahPesan.firstElementChild.remove();
  wadahPesan.append(p);
  /* Tampilkan ulang supaya selalu di atas dialog yang sedang terbuka. */
  if (wadahPesan.showPopover) {
    if (wadahPesan.matches(":popover-open")) wadahPesan.hidePopover();
    wadahPesan.showPopover();
  }
  setTimeout(tutup, lama || (aksi ? 7000 : jenis === "galat" ? 6000 : 3000));
  return tutup;
}

export const galat = (e) => pesan(e?.message || String(e), { jenis: "galat" });

/* ------------------------------------------------------------------- dialog --- */

/**
 * Dialog modal. `isi` menerima fungsi tutup. Mengembalikan elemen dialognya.
 * Bisa ditutup dengan Esc, klik di luar, atau tombol silang.
 */
export function dialog({ judul, isi, kaki, kelas = "", saatTutup }) {
  const id = "dlg-" + Math.random().toString(36).slice(2, 8);
  const d = el("dialog.dialog", { "aria-labelledby": id, closedby: "any", class: kelas });
  const tutup = () => d.close();
  isikan(
    d,
    el("header.dialog-kepala", null, el("h2", { id }, judul), tombolIkon("k-close", "Tutup", tutup)),
    el("div.dialog-isi", null, isi(tutup)),
    kaki && el("footer.dialog-kaki", null, kaki(tutup)),
  );
  if (!("closedBy" in HTMLDialogElement.prototype)) {
    d.addEventListener("click", (e) => {
      if (e.target !== d) return;
      const r = d.getBoundingClientRect();
      const dalam = e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom;
      if (!dalam) d.close();
    });
  }
  d.addEventListener("close", () => {
    d.remove();
    saatTutup?.();
  });
  document.body.append(d);
  d.showModal();
  return d;
}

/** Tanya ya/tidak. Tombol setuju menyebut apa yang akan terjadi. */
export function tanya({ judul, isi, setuju, bahaya = false }) {
  return new Promise((jawab) => {
    let hasil = false;
    dialog({
      judul,
      kelas: "dialog-kecil",
      isi: () => (Array.isArray(isi) ? isi : el("p", null, isi)),
      kaki: (tutup) => [
        el("button.tbl", { type: "button", autofocus: bahaya, onclick: tutup }, "Batal"),
        el("button.tbl", {
          type: "button",
          class: bahaya ? "bahaya" : "utama",
          autofocus: !bahaya,
          onclick: () => { hasil = true; tutup(); },
        }, setuju),
      ],
      saatTutup: () => jawab(hasil),
    });
  });
}

/* --------------------------------------------------------------------- menu --- */

/**
 * Menu di titik (x, y) atau di bawah elemen pemicu.
 * item: { teks, ikon, aksi, pintasan, bahaya, mati } atau "-" untuk pemisah.
 */
export function menu(item, { x, y, pemicu, nama = "Menu" }) {
  const m = el("div.menu", { popover: "auto", role: "menu", "aria-label": nama });
  for (const i of item) {
    if (!i) continue;
    if (i === "-") {
      if (m.lastElementChild?.getAttribute("role") === "menuitem") m.append(el("div.menu-garis", { role: "separator" }));
      continue;
    }
    m.append(el("button.menu-item", {
      type: "button", role: "menuitem", tabindex: "-1", disabled: i.mati, class: i.bahaya ? "bahaya" : "",
      onclick: () => { m.hidePopover(); i.aksi(); },
    }, ikon(i.ikon || "k-chevron-right"), el("span", null, i.teks), i.pintasan && el("kbd", null, i.pintasan)));
  }
  const tombol = () => [...m.querySelectorAll("button:not(:disabled)")];
  m.addEventListener("keydown", (e) => {
    const t = tombol();
    const n = t.indexOf(document.activeElement);
    const ke = { ArrowDown: n + 1, ArrowUp: n - 1, Home: 0, End: t.length - 1 }[e.key];
    if (e.key === "Tab") { e.preventDefault(); m.hidePopover(); return; }
    if (ke === undefined) return;
    e.preventDefault();
    t[(ke + t.length) % t.length]?.focus();
  });
  const semula = document.activeElement;
  pemicu?.setAttribute("aria-expanded", "true");
  m.addEventListener("toggle", (e) => {
    if (e.newState !== "closed") return;
    pemicu?.setAttribute("aria-expanded", "false");
    const didalam = m.contains(document.activeElement) || document.activeElement === document.body;
    m.remove();
    if (didalam) semula?.focus?.({ preventScroll: true });
  });
  document.body.append(m);
  m.showPopover();
  if (pemicu && x === undefined) {
    const r = pemicu.getBoundingClientRect();
    x = r.left;
    y = r.bottom + 4;
    if (x + m.offsetWidth > innerWidth - 8) x = r.right - m.offsetWidth;
  }
  m.style.left = Math.max(8, Math.min(x, innerWidth - m.offsetWidth - 8)) + "px";
  m.style.top = Math.max(8, Math.min(y, innerHeight - m.offsetHeight - 8)) + "px";
  tombol()[0]?.focus({ preventScroll: true });
}

/** Penggeser yang bagian terisinya ikut warna aksen. */
export function penggeser(atribut) {
  const i = el("input", { type: "range", min: "0", max: "100", ...atribut });
  const isi = () => i.style.setProperty("--isi", ((i.value - i.min) / (i.max - i.min)) * 100 + "%");
  i.addEventListener("input", isi);
  i.setel = (v) => { i.value = v; isi(); };
  i.setel(atribut.value ?? i.value);
  return i;
}

/* -------------------------------------------------------------------- lain --- */

export function tunda(ms, fn) {
  let t;
  const f = (...a) => { clearTimeout(t); t = setTimeout(() => fn(...a), ms); };
  f.batal = () => clearTimeout(t);
  return f;
}

export async function salin(teks, kabar = "Disalin.") {
  try {
    await navigator.clipboard.writeText(teks);
  } catch {
    /* Clipboard API butuh koneksi aman; cara lama masih jalan di HTTP. */
    const t = el("textarea", { style: { position: "fixed", opacity: "0" } });
    t.value = teks;
    document.body.append(t);
    t.select();
    document.execCommand("copy");
    t.remove();
  }
  pesan(kabar);
}

export const simpanLokal = (k, v) => { try { v === null ? localStorage.removeItem(k) : localStorage.setItem(k, v); } catch { /* mode privat */ } };
export const bacaLokal = (k) => { try { return localStorage.getItem(k) || ""; } catch { return ""; } };

/** Pilih berkas lewat browser. Kosong kalau dibatalkan. */
export function pilihBerkas({ terima = "", banyak = false } = {}) {
  return new Promise((jawab) => {
    const i = el("input", { type: "file", accept: terima, multiple: banyak });
    i.addEventListener("change", () => jawab([...i.files]));
    i.addEventListener("cancel", () => jawab([]));
    i.click();
  });
}
