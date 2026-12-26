/* Gambar tombol papan. Dipakai desktop dan Remote, jadi keduanya selalu sama. */

import { el, ikon } from "./dom.js";
import { urai } from "./ikon.js";
import { berubah, gb, isiLabel, jam, kecepatan, persen, tanggal } from "./label.js";
import { WIDGET } from "./aksi.js";

/**
 * Susun petak. Tombol lebar hanya memakai petak kosong di sekitarnya, jadi
 * tidak pernah menutupi tombol lain.
 * Hasil: [{ slot, kunci|null, kol, bar, c, r }]
 */
export function tata(keys, kolom, baris) {
  const total = kolom * baris;
  const tertutup = new Set();
  const hasil = [];
  for (let slot = 0; slot < total; slot++) {
    const kunci = keys[slot] || null;
    if (!kunci && tertutup.has(slot)) continue;
    const kol = slot % kolom;
    const bar = Math.floor(slot / kolom);
    const muat = (c, r) => {
      if (kol + c > kolom || bar + r > baris) return false;
      for (let y = 0; y < r; y++) {
        for (let x = 0; x < c; x++) {
          const s = slot + y * kolom + x;
          if (s !== slot && (keys[s] || tertutup.has(s))) return false;
        }
      }
      return true;
    };
    let c = Math.min(kunci?.span?.c || 1, kolom - kol);
    let r = Math.min(kunci?.span?.r || 1, baris - bar);
    while ((c > 1 || r > 1) && !muat(c, r)) {
      if (r > 1) r--;
      else c--;
    }
    if (kunci) {
      for (let y = 0; y < r; y++) for (let x = 0; x < c; x++) if (x || y) tertutup.add(slot + y * kolom + x);
    }
    hasil.push({ slot, kunci, kol, bar, c, r });
  }
  /* Petak kosong yang baru tertutup oleh tombol di bawahnya tidak mungkin ada:
     tombol lebar selalu melebar ke kanan dan ke bawah. */
  return hasil;
}

/** Hitam atau putih, mana yang lebih terbaca di atas warna ini. */
export function tintaUntuk(hex) {
  const h = hex.length === 4 ? hex.replace(/#(.)(.)(.)/, "#$1$1$2$2$3$3") : hex;
  const [r, g, b] = [1, 3, 5].map((i) => {
    const v = parseInt(h.slice(i, i + 2), 16) / 255;
    return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.36 ? "#15171c" : "#ffffff";
}

export function gambarIkon(id, kelas) {
  const u = urai(id);
  return u.url
    ? el("img.ikon", { src: u.url, alt: "", draggable: "false", class: kelas })
    : ikon(u.sprite + "-p", kelas);
}

/** Isi widget: teks besar, keterangan kecil, dan batang 0–100 kalau ada. */
function nilaiWidget(tipe, hidup) {
  const { monitor = {}, media = {} } = hidup;
  /* Beberapa detik pertama belum ada sampel; jangan tampilkan nol palsu. */
  const ada = monitor.ramTotal > 0;
  switch (tipe) {
    case "jam": return { besar: jam(), kecil: tanggal() };
    case "cpu": return { besar: ada ? persen(monitor.cpu) : "–", kecil: "CPU", batang: monitor.cpu };
    case "gpu": return { besar: persen(monitor.gpu ?? NaN), kecil: "GPU", batang: monitor.gpu };
    case "ram": return {
      besar: ada ? gb(monitor.ram) : "–", kecil: ada ? "dari " + gb(monitor.ramTotal) : "Memori",
      batang: ada ? (monitor.ram / monitor.ramTotal) * 100 : undefined,
    };
    case "jaringan": return { besar: "↓ " + kecepatan(monitor.down), kecil: "↑ " + kecepatan(monitor.up) };
    case "media": return { besar: media.judul || "Tidak ada lagu", kecil: media.artis || (media.ada ? "" : "Putar sesuatu di komputer"), lagu: true };
    default: return { besar: "–", kecil: "" };
  }
}

/** Buat isi satu tombol. Elemen pembungkusnya dibuat pemanggil. */
export function isiUbin(k, hidup) {
  const bagian = [];
  if (k.widget) {
    const v = nilaiWidget(k.widget.type, hidup);
    bagian.push(el("span.w-besar", { class: v.lagu ? "w-lagu" : "" }, v.besar), el("span.w-kecil", null, v.kecil));
    if (v.batang !== undefined) bagian.push(el("span.w-batang", null, el("i", { style: { width: Math.min(100, v.batang || 0) + "%" } })));
    return bagian;
  }
  bagian.push(gambarIkon(k.icon));
  const teks = isiLabel(k.label, hidup);
  if (teks) bagian.push(el("span.u-label", null, teks));
  if (k.folder) bagian.push(el("span.u-tanda", null, ikon("k-chevron-right")));
  else if (k.actionKedua && k.actionKedua.type !== "kosong") bagian.push(el("span.u-tanda.u-lama", { title: "Ada aksi tekan lama" }));
  return bagian;
}

export function gayaUbin(k) {
  const bg = k.warna?.bg;
  return { "--u-bg": bg, "--u-tinta": bg && (k.warna.fg || tintaUntuk(bg)) };
}

export const namaUbin = (k, hidup) => {
  if (k.widget) {
    const v = nilaiWidget(k.widget.type, hidup);
    return [WIDGET[k.widget.type]?.nama, v.besar, v.kecil].filter(Boolean).join(", ");
  }
  return isiLabel(k.label, hidup) || "Tombol tanpa nama";
};

/** Apakah tombol ini perlu digambar ulang saat data hidup berubah? */
export const hidupkah = (k) => Boolean(k.widget) || berubah(k.label);

/** Perbarui data hidup di tombol yang sudah tampil tanpa menyentuh ikonnya. */
export function segarkanUbin(e, k, hidup) {
  const nama = namaUbin(k, hidup);
  if (e.getAttribute("aria-label") === nama && e.dataset.segar) return;
  e.dataset.segar = "1";
  e.setAttribute("aria-label", nama);
  const label = e.querySelector(".u-label");
  const teks = isiLabel(k.label, hidup);
  if (!k.widget && label && teks) label.textContent = teks;
  else e.replaceChildren(...isiUbin(k, hidup));
}

/** Kilat hasil tekan. */
export function kilat(e, ok) {
  if (!e) return;
  e.classList.remove("kilat-ok", "kilat-gagal");
  void e.offsetWidth;
  e.classList.add(ok ? "kilat-ok" : "kilat-gagal");
  setTimeout(() => e.classList.remove("kilat-ok", "kilat-gagal"), 450);
}
