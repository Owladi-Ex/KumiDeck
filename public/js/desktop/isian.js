/* Bagian-bagian formulir yang dipakai berulang. */

import { minta } from "../inti/api.js";
import { el, galat, ikon } from "../inti/dom.js";

export function isian(label, kontrol, bantuan) {
  return el("label.isian", null, el("span", null, label), kontrol, bantuan && el("small", null, bantuan));
}

/** Seperti isian, untuk kontrol yang sudah punya label sendiri di dalamnya. */
export const kelompok = (label, kontrol, bantuan) => el("div.isian", null, el("span", null, label), kontrol, bantuan && el("small", null, bantuan));

export const teks = (nilai, oninput, atribut = {}) => el("input", {
  type: "text", value: nilai || "", spellcheck: "false", autocomplete: "off", ...atribut,
  oninput: (e) => oninput(e.target.value),
});

export function pilihan(isi, nilai, onchange, atribut = {}) {
  const s = el("select", { ...atribut, onchange: (e) => onchange(e.target.value) },
    (Array.isArray(isi) ? isi : Object.entries(isi)).map(([v, n]) => el("option", { value: v, selected: v === nilai }, n)));
  return el("span.pilih", null, s, ikon("k-chevron-down"));
}

/** Sakelar hidup/mati dengan keterangan di sampingnya. */
export function sakelar(label, nilai, onchange, bantuan) {
  return el("label.sakelar", null,
    el("span", null, el("b", null, label), bantuan && el("small", null, bantuan)),
    el("input", { type: "checkbox", role: "switch", checked: nilai, onchange: (e) => onchange(e.target.checked, e.target) }));
}

/** Pilihan pendek berjejer. */
export function ruas(nama, isi, nilai, onchange) {
  return el("div.ruas", { role: "radiogroup", "aria-label": nama }, Object.entries(isi).map(([v, n]) => el("label", null,
    el("input", { type: "radio", name: "ruas-" + nama, value: v, checked: v === nilai, onchange: () => onchange(v) }), el("span", null, n))));
}

/** Angka dengan tombol kurang dan tambah. */
export function langkah(label, nilai, min, max, onubah) {
  const out = el("output", null, String(nilai));
  const set = (n) => {
    const v = Math.max(min, Math.min(max, n));
    if (v === nilai) return;
    /* Pemanggil boleh menolak, mis. karena tombolnya tidak muat. */
    if (onubah(v) === false) return;
    nilai = v;
    out.textContent = v;
    perbarui();
  };
  const kurang = el("button", { type: "button", "aria-label": `Kurangi ${label.toLowerCase()}`, onclick: () => set(nilai - 1) }, ikon("k-minus"));
  const tambah = el("button", { type: "button", "aria-label": `Tambah ${label.toLowerCase()}`, onclick: () => set(nilai + 1) }, ikon("k-plus"));
  const perbarui = () => { kurang.disabled = nilai <= min; tambah.disabled = nilai >= max; };
  perbarui();
  return el("div.langkah", { role: "group", "aria-label": label }, el("span", null, label), kurang, out, tambah);
}

/** Kotak pilih berkas Windows. Kosong kalau dibatalkan. */
export async function pilihJalur(jenis) {
  try {
    return (await minta("/api/pilih", { jenis })).jalur || "";
  } catch (e) {
    galat(e);
    return "";
  }
}

export async function jendelaKini() {
  try {
    return (await minta("/api/sinyal")).jendela || null;
  } catch (e) {
    galat(e);
    return null;
  }
}

/** Isian nama aplikasi dengan tombol "pakai yang sedang dibuka". */
export function isianProses(label, nilai, onubah, bantuan) {
  const i = teks(nilai, onubah, { placeholder: "chrome.exe" });
  return el("div.isian", null, el("label", null, el("span", null, label), i),
    el("button.tbl.kecil", {
      type: "button",
      onclick: async () => {
        const j = await jendelaKini();
        if (!j) return;
        i.value = j.proses;
        onubah(j.proses);
      },
    }, "Pakai aplikasi yang terakhir dibuka"),
    bantuan && el("small", null, bantuan));
}

/* ----------------------------------------------------------- rekam pintasan --- */

const KODE = {
  Escape: "esc", Enter: "enter", Tab: "tab", Space: "space", Backspace: "backspace", Delete: "delete", Insert: "insert",
  Home: "home", End: "end", PageUp: "pageup", PageDown: "pagedown", ArrowLeft: "left", ArrowRight: "right", ArrowUp: "up", ArrowDown: "down",
  PrintScreen: "printscreen", Pause: "pause", ScrollLock: "scrolllock", CapsLock: "capslock", ContextMenu: "menu",
  Equal: "plus", Minus: "minus", Comma: "koma", Period: "titik", NumpadAdd: "num+", NumpadSubtract: "num-", NumpadMultiply: "num*",
  NumpadDivide: "num/", NumpadDecimal: "num.", MediaPlayPause: "playpause", MediaTrackNext: "next", MediaTrackPrevious: "prev",
};

export function comboDari(e) {
  const m = [e.ctrlKey && "ctrl", e.altKey && "alt", e.shiftKey && "shift", e.metaKey && "win"].filter(Boolean);
  if (/^(Control|Alt|Shift|Meta|OS)/.test(e.code)) return { combo: m.join("+"), lengkap: false };
  let k = KODE[e.code];
  if (!k) {
    const huruf = /^(?:Key|Digit)(.)$/.exec(e.code);
    const num = /^Numpad(\d)$/.exec(e.code);
    if (huruf) k = huruf[1].toLowerCase();
    else if (num) k = "num" + num[1];
    else if (/^F\d+$/.test(e.code)) k = e.code.toLowerCase();
    else if (e.key.length === 1) k = e.key.toLowerCase();
    else return { combo: m.join("+"), lengkap: false };
  }
  return { combo: [...m, k].join("+"), lengkap: true };
}

/** Kolom pintasan: tekan Rekam lalu tekan kombinasinya, atau ketik sendiri. */
export function isianPintasan(label, nilai, onubah, bantuan) {
  let rekam = false;
  const i = teks(nilai, (v) => onubah(v.trim().toLowerCase()), { placeholder: "ctrl+shift+s" });
  const stop = () => {
    if (!rekam) return;
    rekam = false;
    b.textContent = "Rekam";
    b.classList.remove("merekam");
    i.placeholder = "ctrl+shift+s";
    document.removeEventListener("keydown", tangkap, true);
  };
  const tangkap = (e) => {
    e.preventDefault();
    e.stopPropagation();
    const { combo, lengkap } = comboDari(e);
    i.value = combo;
    if (lengkap) { onubah(combo); stop(); }
  };
  const b = el("button.tbl.kecil", {
    type: "button",
    onclick: () => {
      if (rekam) { stop(); return; }
      rekam = true;
      i.value = "";
      i.placeholder = "Tekan kombinasinya sekarang";
      b.textContent = "Batal";
      b.classList.add("merekam");
      document.addEventListener("keydown", tangkap, true);
    },
    onblur: () => { if (rekam) { stop(); i.value = nilai || ""; } },
  }, "Rekam");
  return el("div.isian", null, el("label", null, el("span", null, label), el("span.isian-gabung", null, i, b)), bantuan && el("small", null, bantuan));
}
