/* Setelan. Setiap perubahan langsung berlaku dan tersimpan. */

import { GalatApi, minta } from "../../inti/api.js";
import { dialog, el, galat, ikon, isikan, pesan, pilihBerkas, tanya, tombolIkon } from "../../inti/dom.js";
import { waktu } from "../../inti/label.js";
import { AKSEN_BAWAAN } from "../../inti/tema.js";
import { isian, isianPintasan, isianProses, kelompok, pilihan, ruas, sakelar, teks } from "../isian.js";
import { pasangDeck, simpanSekarang, toko, ubah, ubahSetelan } from "../toko.js";

const AKSEN = { [AKSEN_BAWAAN]: "Nila", "#17697A": "Laut", "#2F6B4F": "Hutan", "#96601A": "Kunyit", "#A63C55": "Delima", "#6B4BB8": "Anggur", "#3B4252": "Arang" };

let akar;
let digambar = "";

export function buka(e) { akar = e; digambar = ""; gambar(); }
export function tutup() { digambar = ""; }
export function saat(apa, sumber) {
  if (apa === "deck" && sumber !== "setelan" && inti() !== digambar) gambar();
  if (apa === "hidup") galatPintasan();
}

const inti = () => JSON.stringify([toko.deck.settings, toko.deck.otomatis, toko.deck.pages.map((h) => [h.id, h.name])]);
/** Ubah setelan tanpa menggambar ulang isian yang sedang dipakai. */
const set = (kunci, nilai) => { ubahSetelan(kunci, nilai); digambar = inti(); };

const bagian = (judul, ...isi) => el("section.setelan-bagian", null, el("h2", null, judul), el("div", null, isi));

function gambar() {
  const s = toko.deck.settings;
  const gulir = akar.scrollTop;
  digambar = inti();
  isikan(akar,
    el("header.layar-kepala", null, el("h1", null, "Setelan")),
    el("div.setelan", null,
      bagian("Tampilan",
        kelompok("Tema", ruas("Tema", { terang: "Terang", gelap: "Gelap", sistem: "Ikut Windows" }, s.tema, (v) => set("tema", v))),
        pilihWarna(s)),
      bagian("Papan",
        isian("Halaman awal", pilihan([["", "Halaman terakhir dibuka"], ...toko.deck.pages.map((h) => [h.id, h.name])], s.home, (v) => set("home", v)), "Ditampilkan saat KumiDeck atau ponsel dibuka."),
        sakelar("Kunci papan", s.terkunci, (v) => set("terkunci", v), "Tombol tetap bisa ditekan, tetapi tidak bisa diubah."),
        sakelar("Bunyi ketuk", s.sound, (v) => set("sound", v))),
      bagian("Suara", perangkatSuara(s)),
      bagian("Ganti halaman otomatis",
        sakelar("Ikuti aplikasi yang sedang dipakai", s.autoProfil, (v) => { set("autoProfil", v); gambar(); }, "Papan pindah halaman sendiri saat kamu membuka aplikasi tertentu."),
        s.autoProfil && aturan()),
      bagian("Jendela",
        isianPintasan("Pintasan untuk menampilkan KumiDeck", s.pintasan, (v) => set("pintasan", v), "Berlaku di aplikasi mana pun, misalnya Ctrl+Alt+K. Kosongkan untuk mematikan."),
        el("p.catatan.galat-pintasan", { hidden: true }),
        sakelar("Selalu di atas jendela lain", s.teratas, (v) => set("teratas", v)),
        sakelar("Tetap jalan di baki sistem saat ditutup", s.tutupKeBaki, (v) => set("tutupKeBaki", v), "Ponsel tetap bisa menekan tombol walau jendelanya ditutup."),
        sakelar("Buka saat Windows menyala", s.mulaiOtomatis, mulaiOtomatis)),
      bagian("Sambungan ponsel",
        sakelar("Sediakan HTTPS", s.https, (v) => { set("https", v); pesan("Berlaku setelah KumiDeck dibuka ulang."); }, "Diperlukan agar papan bisa dipasang sebagai aplikasi lewat browser ponsel.")),
      bagian("Cadangan dan pindahan",
        el("p.redup", null, "Papan dicadangkan sendiri selama kamu mengubahnya."),
        el("div.tbl-baris", null,
          el("button.tbl", { type: "button", onclick: daftarCadangan }, ikon("k-clock"), "Lihat cadangan"),
          el("button.tbl", { type: "button", onclick: arsipUnduh }, ikon("k-download"), "Unduh semua data"),
          el("button.tbl", { type: "button", onclick: pulihkanBerkas }, ikon("k-upload"), "Pulihkan dari berkas")),
        el("p.redup", null, "Unduhan berisi papan, gambar ikon, dan berkas suara. Pakai untuk pindah ke komputer lain.")),
      bagian("Tentang",
        el("p", null, `KumiDeck ${toko.hidup.server.versi || ""} di ${toko.hidup.server.komputer || "komputer ini"}`),
        sakelar("Beri tahu kalau ada versi baru", s.periksaPembaruan, (v) => set("periksaPembaruan", v), "Memeriksa halaman rilis di GitHub saat KumiDeck dibuka."),
        el("div.tbl-baris", null,
          el("button.tbl", { type: "button", onclick: () => periksaRilis(true) }, "Periksa sekarang"),
          el("a.tbl", { href: "/api/log/unduh", download: "" }, "Unduh catatan galat")))));
  galatPintasan();
  akar.scrollTop = gulir;
}

function galatPintasan() {
  const g = akar.querySelector(".galat-pintasan");
  if (!g) return;
  const t = toko.hidup.server.pintasanGalat || "";
  g.textContent = t;
  g.hidden = !t;
}

function pilihWarna(s) {
  const kini = (s.aksen || AKSEN_BAWAAN).toUpperCase();
  const ada = Object.keys(AKSEN).some((w) => w.toUpperCase() === kini);
  const sendiri = el("input", { type: "color", value: s.aksen || AKSEN_BAWAAN, "aria-label": "Warna sendiri", oninput: (e) => { set("aksen", e.target.value.toUpperCase()); lain.checked = true; } });
  const lain = el("input", { type: "radio", name: "aksen", checked: !ada, onchange: () => set("aksen", sendiri.value.toUpperCase()) });
  return el("fieldset.isian", null, el("legend", null, "Warna aksen"), el("div.warna-baris", null,
    Object.entries(AKSEN).map(([w, n]) => el("label.warna", { title: n },
      el("input", { type: "radio", name: "aksen", value: w, "aria-label": n, checked: w.toUpperCase() === kini, onchange: () => set("aksen", w) }),
      el("i", { style: { background: w } }))),
    el("label.warna.sendiri", { title: "Warna sendiri" }, lain, sendiri)));
}

/** Dua pilihan perangkat. Daftarnya menyusul karena harus ditanyakan ke Windows. */
function perangkatSuara(s) {
  const wadah = el("div.setelan-grup", null, el("p.redup", null, "Membaca perangkat suara…"));
  minta("/api/audio/perangkat").then(({ daftar, volume, suara }) => {
    const pilih = (nama, kunci, otomatis, ket) => {
      const hilang = s[kunci] && !daftar.some((d) => d.id === s[kunci]);
      return isian(nama, pilihan([
        ["", otomatis ? `Otomatis (${otomatis})` : "Otomatis"],
        ...daftar.map((d) => [d.id, d.nama]),
        ...(hilang ? [[s[kunci], "Perangkat yang sedang tidak tersambung"]] : []),
      ], s[kunci], (v) => set(kunci, v)), ket);
    };
    isikan(wadah,
      pilih("Penggeser volume mengatur", "perangkatVolume", volume, "Otomatis berarti perangkat utama Windows."),
      pilih("Soundboard diputar di", "perangkatSuara", suara, "Otomatis mengikuti Windows. Kalau suaranya diarahkan ke Wave Link yang sedang tertutup, dipakai perangkat utama."));
  }).catch((e) => isikan(wadah, el("p.redup", null, e.message)));
  return wadah;
}

async function mulaiOtomatis(ya, kotak) {
  try {
    await simpanSekarang();
    const j = await minta("/api/otomatis", { aktif: ya });
    kotak.checked = j.aktif;
    if (j.aktif !== ya) pesan("Windows menolak perubahan ini.", { jenis: "galat" });
  } catch (e) { kotak.checked = !ya; galat(e); }
}

/* ------------------------------------------------- ganti halaman otomatis --- */

function aturan() {
  const d = toko.deck.otomatis;
  const u = (fn, gabung) => { ubah((x) => fn(x.otomatis), { gabung: gabung && "oto" + gabung, sumber: "setelan" }); digambar = inti(); };
  return el("div.aturan", null,
    d.map((a, i) => el("div.aturan-satu", null,
      isianProses("Saat memakai", a.proses, (v) => u((o) => { o[i].proses = v; }, "p" + i)),
      isian("Judul jendela memuat", teks(a.jendela, (v) => u((o) => { o[i].jendela = v; }, "j" + i), { placeholder: "Boleh dikosongkan" })),
      isian("Buka halaman", pilihan(toko.deck.pages.map((h) => [h.id, h.name]), a.pageId, (v) => u((o) => { o[i].pageId = v; }))),
      tombolIkon("k-trash", "Hapus aturan", () => { u((o) => o.splice(i, 1)); gambar(); }))),
    el("button.tbl", { type: "button", onclick: () => { u((o) => o.push({ proses: "", jendela: "", pageId: toko.deck.pages[0].id, aktif: true })); gambar(); } }, ikon("k-plus"), "Tambah aturan"));
}

/* -------------------------------------------------------------- cadangan --- */

function daftarCadangan() {
  const isi = el("div.cadangan", null, el("p.redup", null, "Membaca cadangan…"));
  let tutup;
  const muat = async () => {
    try {
      const { cadangan } = await minta("/api/cadangan");
      isikan(isi, cadangan.length ? el("ul", null, cadangan.map((c) => el("li", null,
        el("span", null, el("b", null, waktu(c.waktu)), el("small", null, c.tombol === null ? "Tidak bisa dibaca" : `${c.halaman} halaman, ${c.tombol} tombol`)),
        el("button.tbl.kecil", { type: "button", disabled: c.tombol === null, onclick: () => pulihkan(c, tutup) }, "Pulihkan")))) : el("p.redup", null, "Belum ada cadangan."));
    } catch (e) { isikan(isi, el("p.redup", null, e.message)); }
  };
  dialog({
    judul: "Cadangan papan",
    isi: (t) => { tutup = t; return isi; },
    kaki: () => el("button.tbl", { type: "button", onclick: async () => { try { await simpanSekarang(); await minta("/api/cadangan", {}); pesan("Papan dicadangkan."); muat(); } catch (e) { galat(e); } } }, "Cadangkan sekarang"),
  });
  muat();
}

async function pulihkan(c, tutup) {
  if (!(await tanya({ judul: "Pulihkan cadangan ini?", isi: `Papan kembali ke keadaan ${waktu(c.waktu)}. Papan yang sekarang ikut dicadangkan dulu.`, setuju: "Pulihkan" }))) return;
  try {
    await simpanSekarang();
    pasangDeck((await minta("/api/cadangan/pulihkan", { nama: c.nama })).deck);
    tutup();
    pesan("Papan dipulihkan.");
  } catch (e) { galat(e); }
}

async function arsipUnduh() {
  try { await simpanSekarang(); } catch { return; }
  el("a", { href: "/api/cadangan/arsip", download: "" }).click();
}

async function pulihkanBerkas() {
  const [b] = await pilihBerkas({ terima: ".zip,.json" });
  if (!b) return;
  if (!(await tanya({ judul: `Pulihkan dari ${b.name}?`, isi: "Papan yang sekarang diganti dengan isi berkas ini. Papan yang sekarang dicadangkan dulu, jadi bisa dikembalikan.", setuju: "Ganti papan" }))) return;
  try {
    await simpanSekarang();
    let j;
    if (b.name.toLowerCase().endsWith(".json")) {
      let deck;
      try { deck = JSON.parse(await b.text()); } catch { throw new GalatApi("Berkas ini bukan papan KumiDeck."); }
      j = await minta("/api/deck/import", deck);
    } else j = await minta("/api/cadangan/arsip", new Blob([b], { type: "application/zip" }));
    if (j.deck) pasangDeck(j.deck);
    pesan("Papan diganti.");
  } catch (e) { galat(e); }
}

/* ----------------------------------------------------------------- rilis --- */

const angkaVersi = (v) => String(v).replace(/^v/, "").split(/[.-]/).map((n) => parseInt(n, 10) || 0);
export function lebihBaru(a, b) {
  const [x, y] = [angkaVersi(a), angkaVersi(b)];
  for (let i = 0; i < 3; i++) if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) > (y[i] || 0);
  return false;
}

export async function periksaRilis(diminta) {
  try {
    const r = await fetch("https://api.github.com/repos/Owladi-Ex/KumiDeck/releases/latest", { headers: { accept: "application/vnd.github+json" } });
    if (!r.ok) throw new Error();
    const j = await r.json();
    if (lebihBaru(j.tag_name, toko.hidup.server.versi)) {
      pesan(`KumiDeck ${j.tag_name.replace(/^v/, "")} sudah tersedia.`, { aksi: ["Lihat", () => window.open(j.html_url, "_blank", "noopener")], lama: 15000 });
    } else if (diminta) pesan("KumiDeck sudah versi terbaru.");
  } catch {
    if (diminta) pesan("GitHub tidak bisa dihubungi. Periksa sambungan internetmu.", { jenis: "galat" });
  }
}
