/* Panel kanan di mode sunting. Semua perubahan langsung terlihat di papan dan
   tersimpan sendiri; Ctrl+Z mengurungkannya. */

import { AKSI, aksiBaru, WIDGET } from "../inti/aksi.js";
import { minta } from "../inti/api.js";
import { el, ikon, isikan, menu, tanya, tombolIkon, tunda } from "../inti/dom.js";
import { VARIABEL } from "../inti/label.js";
import { gambarIkon } from "../inti/ubin.js";
import { editorAksi } from "./editor-aksi.js";
import { isian, isianProses, langkah, pilihan, ruas, teks } from "./isian.js";
import { setSpan, tekan } from "./papan.js";
import { daftarAplikasi, ikonAplikasi, pilihIkon, simpanIkonAplikasi } from "./pemilih.js";
import { baris, hapusTombol, kanonik, keHalaman, kolom, modeSunting, pilihPetak, taruh, tempat, terpilih, toko, tombolBaru, ubahTombol, ukuranBaru } from "./toko.js";

let akar;
let tergambar = "";

export function pasangInspektur(e) { akar = e; }

const kunciTampil = () => {
  const k = terpilih();
  return [toko.halaman, toko.folder, toko.pilih, k ? kanonik(k) : `${kolom()}x${baris()}`].join("|");
};

export function gambarInspektur() {
  akar.hidden = !toko.sunting;
  if (!toko.sunting) { tergambar = ""; return; }
  const kunci = kunciTampil();
  if (kunci === tergambar) return;
  const pindah = tergambar.split("|").slice(0, 3).join() !== kunci.split("|").slice(0, 3).join();
  tergambar = kunci;
  const gulir = akar.querySelector(".panel-isi")?.scrollTop || 0;
  const terbuka = new Set([...akar.querySelectorAll("details[open]")].map((d) => d.dataset.nama));
  const k = terpilih();
  isikan(akar, toko.pilih < 0 ? panelUmum() : k ? panelTombol(k, pindah ? null : terbuka) : panelIsi());
  if (!pindah) akar.querySelector(".panel-isi").scrollTop = gulir;
}

/** Ubah tombol dari panel ini tanpa menggambar ulang kolom yang sedang diketik. */
function set(id, fn, gabung, gambarUlang = false) {
  ubahTombol(id, fn, { gabung: gabung ? id + gabung : "", sumber: "inspektur" });
  if (gambarUlang) { tergambar = ""; gambarInspektur(); } else tergambar = kunciTampil();
}

const kepala = (judul, ...alat) => el("header.panel-kepala", null, el("h2", null, judul), alat,
  tombolIkon("k-close", "Selesai menyunting", () => modeSunting(false)));

/* -------------------------------------------------- tidak ada yang dipilih --- */

function panelUmum() {
  const ubahUkuran = (k, b) => {
    const hilang = ukuranBaru({ kolom: k, baris: b }, false);
    if (!hilang.length) { ukuranBaru({ kolom: k, baris: b }); return true; }
    const nama = hilang.map((h) => h.label || "tanpa nama");
    tanya({
      judul: `Perkecil papan ke ${k}×${b}?`,
      isi: [el("p", null, `${hilang.length} tombol tidak punya tempat lagi dan akan dihapus:`), el("p.redup", null, nama.slice(0, 12).join(", ") + (nama.length > 12 ? `, dan ${nama.length - 12} lainnya` : ""))],
      setuju: `Hapus ${hilang.length} tombol dan perkecil`,
      bahaya: true,
    }).then((ya) => { if (ya) ukuranBaru({ kolom: k, baris: b }); });
    return false;
  };
  return [
    kepala("Sunting papan"),
    el("div.panel-isi", null,
      el("p", null, "Klik tombol untuk mengubahnya, klik petak kosong untuk mengisinya, atau seret untuk memindahkan."),
      el("section", null, el("h3", null, "Ukuran papan"),
        langkah("Kolom", kolom(), 1, 8, (n) => ubahUkuran(n, baris())),
        langkah("Baris", baris(), 1, 6, (n) => ubahUkuran(kolom(), n)),
        el("p.redup", null, "Berlaku untuk semua halaman.")),
      el("section", null, el("h3", null, "Pintasan"),
        el("dl.pintasan", null, [["Ctrl Z", "Urungkan"], ["Ctrl Y", "Ulangi"], ["Alt + panah", "Pindahkan tombol"], ["Ctrl C, Ctrl V", "Salin dan tempel"], ["Del", "Hapus tombol"], ["Esc", "Selesai"]]
          .map(([a, b]) => [el("dt", null, el("kbd", null, a)), el("dd", null, b)])))),
  ];
}

/* ------------------------------------------------------------ petak kosong --- */

const SERING = [
  { label: "Putar / jeda", icon: "k-play", action: { type: "media", cmd: "playpause" } },
  { label: "Lagu berikut", icon: "k-next", action: { type: "media", cmd: "next" } },
  { label: "Volume naik", icon: "k-volume", action: { type: "volume", mode: "naik" } },
  { label: "Volume turun", icon: "k-volume-low", action: { type: "volume", mode: "turun" } },
  { label: "%mic%", icon: "kd-mic", action: { type: "mic", mode: "togel" }, nama: "Bisukan mikrofon" },
  { label: "Tangkapan layar", icon: "k-screenshot", action: { type: "hotkey", combo: "win+shift+s" } },
  { label: "Kunci layar", icon: "k-lock", action: { type: "daya", cmd: "kunci" } },
  { label: "Tampilkan desktop", icon: "k-desktop", action: { type: "jendela", cmd: "tampilkan-desktop" } },
];

function panelIsi() {
  const slot = toko.pilih;
  const pakai = (isi) => {
    taruh(tempat(slot), tombolBaru(isi));
    pilihPetak(slot);
  };
  const hasil = el("div.pustaka");
  const cari = el("input", { type: "search", placeholder: "Cari aksi atau aplikasi", "aria-label": "Cari aksi atau aplikasi", oninput: tunda(80, () => gambar()) });
  let app = null;

  const baris = (gambarnya, nama, isi) => el("button.pustaka-item", { type: "button", onclick: () => (typeof isi === "function" ? isi() : pakai(isi)) }, gambarnya, el("span", null, nama));
  const bagian = (judul, isi) => isi.length > 0 && el("section", null, el("h3", null, judul), isi);
  const gambar = () => {
    const q = cari.value.trim().toLowerCase();
    const cocok = (n) => n.toLowerCase().includes(q);
    const sering = SERING.filter((s) => cocok(s.nama || s.label)).map((s) => baris(ikon(s.icon), s.nama || s.label, s));
    const jenis = Object.entries(AKSI).filter(([t, a]) => t !== "kosong" && t !== "tunggu" && cocok(a.nama))
      .map(([t, a]) => baris(ikon(a.ikon), a.nama, { label: "", icon: a.ikon, action: aksiBaru(t) }));
    if (!toko.folder && cocok("Folder berisi tombol")) jenis.push(baris(ikon("k-folder"), "Folder berisi tombol", { label: "Folder", icon: "k-folder", folder: true }));
    const data = Object.entries(WIDGET).filter(([, w]) => cocok(w.nama)).map(([t, w]) => baris(ikon(w.ikon), w.nama, { label: w.nama, icon: w.ikon, variant: "dark", widget: { type: t } }));
    const daftar = (app || []).filter((a) => cocok(a.name)).slice(0, q ? 30 : 8).map((a) => baris(ikonAplikasi(a), a.name, () => pakaiAplikasi(slot, a)));
    isikan(hasil,
      bagian("Sering dipakai", sering), bagian("Jenis aksi", jenis), bagian("Menampilkan data", data),
      app === null ? bagian("Aplikasi", [el("p.redup", null, "Mencari aplikasi…")]) : bagian("Aplikasi di komputer ini", daftar),
      !(sering.length + jenis.length + data.length + daftar.length) && app && el("p.redup", null, `Tidak ada yang cocok dengan “${cari.value.trim()}”.`));
  };
  gambar();
  daftarAplikasi().then((d) => { app = d; }, () => { app = []; }).then(gambar);
  return [kepala("Isi petak"), el("div.panel-isi", null, cari, hasil)];
}

async function pakaiAplikasi(slot, a) {
  const k = tombolBaru({ label: a.name, icon: a.icon, action: { type: "buka", target: a.target } });
  taruh(tempat(slot), k);
  pilihPetak(slot);
  const id = await simpanIkonAplikasi(a.target);
  if (id) ubahTombol(k.id, (x) => { x.icon = id; }, { jejak: false });
}

/* ---------------------------------------------------------- tombol terpilih --- */

const VARIAN = { default: "Polos", tint: "Lembut", accent: "Aksen", lime: "Hijau", dark: "Gelap" };

const KONDISI = {
  "": ["Selalu jalan"],
  jam: ["Pada jam tertentu", "08:00-17:00", "Tulis rentangnya, misalnya 08:00-17:00 atau 22:00-06:00."],
  hari: ["Pada hari tertentu", "hari-kerja", "Tulis hari-kerja, akhir-pekan, senin-jumat, atau senin, rabu."],
  proses: ["Saat aplikasi terbuka", "obs64.exe", "Nama proses aplikasinya."],
  mikrofon: ["Tergantung mikrofon", "hidup", "Tulis hidup atau mati."],
  jaringan: ["Di jaringan tertentu", "Wi-Fi Rumah", "Nama Wi-Fi, atau kabel."],
};

function panelTombol(k, terbuka) {
  const id = k.id;
  const jenis = k.folder ? "folder" : k.widget ? "data" : "aksi";
  const lipat = (nama, judul, isi, awal) => el("details", { data: { nama }, open: terbuka ? terbuka.has(nama) : awal }, el("summary", null, judul, ikon("k-chevron-down")), el("div", null, isi));

  const label = teks(k.label, (v) => set(id, (x) => { x.label = v; }, "label"), { placeholder: "Boleh dikosongkan", maxlength: "60", "aria-label": "Nama tombol" });
  const sisip = tombolIkon("k-plus", "Sisipkan data hidup", (e) => menu(Object.entries(VARIABEL).map(([v, n]) => ({
    teks: n, ikon: "k-refresh",
    aksi: () => { label.setRangeText(v, label.selectionStart, label.selectionEnd, "end"); set(id, (x) => { x.label = label.value; }); label.focus(); },
  })), { pemicu: e.currentTarget, nama: "Data hidup" }), { "aria-haspopup": "menu" });

  const gantiJenis = async (j) => {
    if (j === jenis) return;
    const isi = k.folder ? k.keys.filter(Boolean).length : 0;
    if (isi && !(await tanya({ judul: "Ubah folder jadi tombol biasa?", isi: `${isi} tombol di dalamnya ikut terhapus.`, setuju: "Ubah dan hapus isinya", bahaya: true }))) {
      tergambar = "";
      gambarInspektur();
      return;
    }
    set(id, (x) => {
      x.folder = j === "folder";
      x.widget = j === "data" ? { type: "jam" } : undefined;
      if (j === "folder") { x.action = { type: "kosong" }; x.actionKedua = undefined; if (x.icon === "k-grid") x.icon = "k-folder"; }
      if (j !== "folder") x.keys = [];
    }, "", true);
  };

  const target = k.action?.type === "buka" ? k.action.target : "";
  return [
    kepala(k.label || (k.widget ? WIDGET[k.widget.type]?.nama : "Tombol"),
      !k.folder && tombolIkon("k-play", "Coba tekan", () => tekan(id)),
      tombolIkon("k-trash", "Hapus tombol", () => hapusTombol(id))),
    el("div.panel-isi", null,
      el("div.identitas", null,
        el("button.ikon-besar", {
          type: "button", title: "Ganti ikon", "aria-label": "Ganti ikon",
          onclick: () => pilihIkon({ kini: k.icon, target, saatPilih: (i) => set(id, (x) => { x.icon = i; }, "", true) }),
        }, gambarIkon(k.icon)),
        el("div.isian", null, el("span", null, "Nama"), el("span.isian-gabung", null, label, sisip))),
      ruas("Isi tombol", toko.folder && !k.folder ? { aksi: "Aksi", data: "Data" } : { aksi: "Aksi", folder: "Folder", data: "Data" }, jenis, gantiJenis),
      k.folder && el("button.tbl", { type: "button", onclick: () => { keHalaman(toko.halaman, id); } }, ikon("k-folder"), "Buka folder dan isi tombolnya"),
      k.widget && isian("Data yang ditampilkan", pilihan(Object.entries(WIDGET).map(([v, w]) => [v, w.nama]), k.widget.type, (v) => set(id, (x) => { x.widget = { type: v }; }, "", true))),
      !k.folder && el("section", null, el("h3", null, k.widget ? "Saat ditekan" : "Aksi"), editorAksi({
        ambil: () => terpilih()?.action,
        ubah: (fn, g) => set(id, (x) => fn(x.action ||= { type: "kosong" }), g && "a." + g),
        saatAplikasi: (app) => pakaiIdentitas(id, app),
      })),
      !k.folder && lipat("lama", "Saat ditekan lama", editorAksi({
        ambil: () => terpilih()?.actionKedua || { type: "kosong" },
        ubah: (fn, g) => set(id, (x) => fn(x.actionKedua ||= { type: "kosong" }), g && "b." + g),
        nama: "Jenis aksi tekan lama",
      }), Boolean(k.actionKedua && k.actionKedua.type !== "kosong")),
      lipat("tampilan", "Tampilan", bagianTampilan(k), true),
      !k.folder && lipat("lanjutan", "Kapan menyala dan kapan boleh jalan", bagianLanjutan(k), Boolean(k.kondisi || k.tandaiAktif))),
  ];
}

/** Nama dan ikon ikut aplikasi, kecuali pengguna sudah mengisinya sendiri. */
async function pakaiIdentitas(id, app) {
  const k = terpilih();
  const polos = !k.icon.startsWith("kst_") && (k.icon === "k-grid" || k.icon === AKSI.buka.ikon);
  if (!k.label) set(id, (x) => { x.label = app.name; }, "", true);
  if (!polos) return;
  const ikonBaru = await simpanIkonAplikasi(app.target);
  if (ikonBaru) set(id, (x) => { x.icon = ikonBaru; }, "", true);
}

function bagianTampilan(k) {
  const id = k.id;
  const kustom = Boolean(k.warna?.bg);
  const warna = el("input", { type: "color", value: kustom && k.warna.bg.length === 7 ? k.warna.bg : "#4f5fdb", "aria-label": "Warna sendiri", oninput: (e) => { set(id, (x) => { x.warna = { bg: e.target.value, fg: "" }; }, "warna"); warna.closest("label").querySelector("input[type=radio]").checked = true; } });
  return [
    el("fieldset.isian", null, el("legend", null, "Warna"), el("div.varian-baris", null,
      Object.entries(VARIAN).map(([v, n]) => el("label.varian", { title: n },
        el("input", { type: "radio", name: "varian", value: v, checked: !kustom && k.variant === v, onchange: () => set(id, (x) => { x.variant = v; x.warna = undefined; }) }),
        el("i", { data: { varian: v } }), el("span", null, n))),
      el("label.varian.sendiri", { title: "Warna sendiri" },
        el("input", { type: "radio", name: "varian", value: "kustom", checked: kustom, onchange: () => set(id, (x) => { x.warna = { bg: warna.value, fg: "" }; }) }),
        warna, el("span", null, "Sendiri")))),
    el("div.isian-dua", null,
      langkah("Lebar", k.span?.c || 1, 1, kolom(), (n) => ukuranTombol(id, n, terpilih()?.span?.r || 1)),
      langkah("Tinggi", k.span?.r || 1, 1, baris(), (n) => ukuranTombol(id, terpilih()?.span?.c || 1, n))),
    el("p.redup", null, "Tombol hanya bisa melebar ke petak kosong di kanan dan bawahnya."),
  ];
}
function ukuranTombol(id, c, r) {
  const slot = toko.pilih;
  const w = kolom();
  const keys = document.querySelector(".papan-grid") && toko;
  if (!keys || (slot % w) + c > w || Math.floor(slot / w) + r > baris()) return false;
  setSpan(id, c, r);
  tergambar = kunciTampil();
  return true;
}

function bagianLanjutan(k) {
  const id = k.id;
  const t = k.tandaiAktif || {};
  const setT = (f) => (v) => set(id, (x) => {
    const n = { proses: "", jendela: "", ...x.tandaiAktif, [f]: v };
    x.tandaiAktif = n.proses || n.jendela ? n : undefined;
  }, "t" + f);
  const j = k.kondisi?.jenis || "";
  const def = KONDISI[j] || [j];
  return [
    isianProses("Menyala saat aplikasi ini dipakai", t.proses, setT("proses")),
    isian("Dan judul jendelanya memuat", teks(t.jendela, setT("jendela"), { placeholder: "Boleh dikosongkan" })),
    isian("Kapan boleh dijalankan", pilihan(Object.entries(KONDISI).map(([v, d]) => [v, d[0]]), j, (v) => set(id, (x) => { x.kondisi = v ? { jenis: v, nilai: "" } : undefined; }, "", true))),
    j && isian("Rincian", teks(k.kondisi.nilai, (v) => set(id, (x) => { x.kondisi = { jenis: j, nilai: v }; }, "kn"), { placeholder: def[1] }), def[2]),
  ];
}

/* Muat daftar aplikasi lebih awal supaya panel pertama tidak menunggu. */
export const pemanasan = () => minta("/api/apps").catch(() => {});
