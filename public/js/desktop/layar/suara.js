/* Soundboard: putar, tambah, dan atur suara. */

import { minta } from "../../inti/api.js";
import { dialog, el, galat, ikon, isikan, menu, penggeser, pesan, pilihBerkas, tanya, tombolIkon, tunda } from "../../inti/dom.js";
import { isian, pilihJalur, teks } from "../isian.js";
import { cariTombol, simpanSekarang, taruh, tempat, tombolBaru, toko, petakKosong, lihatDiPapan } from "../toko.js";

const MAKS = 40;
let akar;
let cari = "";
let unduhan = {};
let cekUnduhan;

export function buka(e) { akar = e; gambar(); periksaUnduhan(); }
export function tutup() { clearTimeout(cekUnduhan); }
export function saat(apa) { if (apa === "deck") gambar(); else if (apa === "hidup") tandai(); }

const daftar = () => toko.deck.soundboard;
const terkunci = () => toko.deck.settings.terkunci;

function gambar() {
  if (akar.contains(document.activeElement) && document.activeElement.type === "search") { gambarKisi(); return; }
  isikan(akar,
    el("header.layar-kepala", null, el("h1", null, "Suara"),
      daftar().length > 6 && el("input", { type: "search", placeholder: "Cari suara", "aria-label": "Cari suara", value: cari, oninput: (e) => { cari = e.target.value; gambarKisi(); } }),
      el("button.tbl.hentikan-suara", { type: "button", hidden: true, onclick: () => minta("/api/audio/hentikan", {}).catch(galat) }, ikon("k-stop"), "Hentikan"),
      el("button.tbl.utama", { type: "button", disabled: terkunci() || daftar().length >= MAKS, onclick: (e) => menuTambah(e.currentTarget) }, ikon("k-plus"), "Tambah suara")),
    el("div.suara-kisi"));
  akar.ondragover = (e) => { if ([...e.dataTransfer.types].includes("Files")) { e.preventDefault(); akar.classList.add("jatuhkan"); } };
  akar.ondragleave = (e) => { if (!akar.contains(e.relatedTarget)) akar.classList.remove("jatuhkan"); };
  akar.ondrop = (e) => { e.preventDefault(); akar.classList.remove("jatuhkan"); unggah([...e.dataTransfer.files]); };
  gambarKisi();
}

function gambarKisi() {
  const kisi = akar.querySelector(".suara-kisi");
  if (!daftar().length) {
    isikan(kisi, el("div.kosong", null, ikon("kd-music"), el("h2", null, "Belum ada suara"),
      el("p", null, "Tambahkan berkas mp3 atau wav, atau seret langsung ke sini. Suara bisa diputar dari sini, dari tombol papan, dan dari ponsel."),
      el("button.tbl.utama", { type: "button", onclick: tambahBerkas }, "Pilih berkas")));
    return;
  }
  const q = cari.trim().toLowerCase();
  const cocok = daftar().filter((s) => s.name.toLowerCase().includes(q));
  isikan(kisi, cocok.length ? cocok.map(kartu) : el("p.redup", null, `Tidak ada suara bernama “${cari.trim()}”.`));
  tandai();
}

function kartu(s) {
  const u = unduhan[s.sumber];
  const ket = !u || u.status === "siap" ? "" : u.status === "gagal" ? "Gagal diunduh" : u.status === "belum" ? "Diunduh saat pertama diputar" : u.persen > 0 ? `Mengunduh ${u.persen}%` : "Mengunduh…";
  return el("div.suara", { data: { id: s.id } },
    el("button.suara-putar", { type: "button", onclick: () => putar(s) },
      el("span.suara-ikon", null, ikon("k-play"), ikon("k-stop")),
      el("span.suara-nama", null, s.name),
      ket && el("small", { title: u.pesan }, ket)),
    tombolIkon("k-more", `Pilihan untuk ${s.name}`, (e) => pilihan(s, { pemicu: e.currentTarget }), { "aria-haspopup": "menu" }));
}

function tandai() {
  const main = toko.hidup.sinyal.suara;
  for (const e of akar.querySelectorAll(".suara")) e.classList.toggle("memutar", e.dataset.id === main);
  const h = akar.querySelector(".hentikan-suara");
  if (h) h.hidden = !main;
}

async function putar(s) {
  try {
    if (toko.hidup.sinyal.suara === s.id) await minta("/api/audio/hentikan", {});
    else await minta("/api/audio/mainkan", { id: s.id });
  } catch (e) { galat(e); }
}

function pilihan(s, letak) {
  menu([
    { teks: "Atur", ikon: "k-pencil", mati: terkunci(), aksi: () => atur(s) },
    { teks: "Taruh di papan", ikon: "k-grid", mati: terkunci(), aksi: () => keTombol(s) },
    "-",
    { teks: "Hapus", ikon: "k-trash", bahaya: true, mati: terkunci(), aksi: () => hapus(s) },
  ], { ...letak, nama: s.name });
}

function keTombol(s) {
  const slot = petakKosong();
  if (slot < 0) { pesan("Tidak ada petak kosong di halaman yang sedang dibuka.", { jenis: "galat" }); return; }
  const k = tombolBaru({ label: s.name, icon: "kd-music", action: { type: "suara", soundId: s.id } });
  taruh(tempat(slot), k);
  const t = cariTombol(k.id);
  pesan(`${s.name} ditaruh di ${t.halaman.name}.`, { aksi: ["Lihat", () => lihatDiPapan(t.halaman.id, toko.folder)] });
}

async function hapus(s) {
  const dipakai = JSON.stringify(toko.deck.pages).split(`"soundId":"${s.id}"`).length - 1;
  if (!(await tanya({ judul: `Hapus ${s.name}?`, isi: dipakai ? `Suara ini dipakai ${dipakai} tombol. Tombolnya tetap ada, tetapi tidak berbunyi lagi.` : "Berkas aslinya di komputer tidak ikut terhapus.", setuju: "Hapus suara", bahaya: true }))) return;
  minta("/api/soundboard/hapus", { id: s.id }).catch(galat);
}

function menuTambah(pemicu) {
  menu([
    { teks: "Pilih berkas suara", ikon: "k-upload", aksi: tambahBerkas },
    { teks: "Dari tautan internet", ikon: "k-link", aksi: () => atur(null) },
  ], { pemicu, nama: "Tambah suara" });
}
const tambahBerkas = async () => unggah(await pilihBerkas({ terima: ".mp3,.wav,.m4a,.ogg,.flac,.aac,audio/*", banyak: true }));

async function unggah(berkas) {
  if (terkunci()) { pesan("Papan terkunci. Buka kuncinya di Setelan.", { jenis: "galat" }); return; }
  let masuk = 0;
  for (const b of berkas) {
    if (daftar().length >= MAKS) { pesan(`Soundboard sudah penuh, maksimal ${MAKS} suara.`, { jenis: "galat" }); break; }
    try {
      const { sumber } = await minta("/api/suara/unggah?nama=" + encodeURIComponent(b.name), new Blob([b]));
      await simpan({ name: b.name.replace(/\.[^.]+$/, "").slice(0, 40), sumber, volume: 100 });
      masuk++;
    } catch (e) { pesan(`${b.name}: ${e.message}`, { jenis: "galat" }); }
  }
  if (masuk) pesan(masuk === 1 ? "Suara ditambahkan." : `${masuk} suara ditambahkan.`);
}

async function simpan(item) {
  /* Papan disimpan dulu supaya revisinya tidak saling mendahului. */
  await simpanSekarang();
  await minta("/api/soundboard/simpan", { item });
  periksaUnduhan();
}

function atur(s) {
  const isi = s ? { ...s } : { name: "", sumber: "", volume: 100 };
  const nama = teks(isi.name, (v) => { isi.name = v; }, { maxlength: "40", autofocus: Boolean(s) });
  const sumber = teks(isi.sumber, (v) => { isi.sumber = v.trim(); }, { placeholder: "https://…/suara.mp3", autofocus: !s });
  const angka = el("output", null, isi.volume + "%");
  dialog({
    judul: s ? "Atur suara" : "Suara dari tautan",
    kelas: "dialog-kecil",
    isi: () => [
      isian("Nama", nama),
      isian(s ? "Berkas atau tautan" : "Tautan", sumber, s ? "" : "Tautan harus langsung ke berkas suaranya. KumiDeck mengunduhnya sekali."),
      s && el("div.tbl-baris", null, el("button.tbl.kecil", { type: "button", onclick: async () => { const j = await pilihJalur("suara"); if (j) { sumber.value = j; isi.sumber = j; } } }, "Ganti berkas")),
      isian(el("span", null, "Volume ", angka), penggeser({ step: "5", value: isi.volume, oninput: (e) => { isi.volume = Number(e.target.value); angka.textContent = isi.volume + "%"; } })),
    ],
    kaki: (tutup) => [
      el("button.tbl", { type: "button", onclick: tutup }, "Batal"),
      el("button.tbl.utama", {
        type: "button",
        onclick: async () => {
          if (!isi.name.trim()) isi.name = decodeURIComponent(isi.sumber.split(/[\\/]/).pop().replace(/\.[^.]*$/, "")).slice(0, 40) || "Suara";
          try { await simpan(isi); tutup(); pesan(s ? "Suara disimpan." : "Suara ditambahkan."); } catch (e) { galat(e); }
        },
      }, s ? "Simpan" : "Tambah"),
    ],
  });
}

/** Tautan diunduh di latar belakang; tampilkan kemajuannya sampai selesai. */
const gambarPelan = tunda(50, () => akar.isConnected && akar.querySelector(".suara-kisi") && gambarKisi());
async function periksaUnduhan() {
  clearTimeout(cekUnduhan);
  if (!daftar().some((s) => /^https?:/.test(s.sumber))) return;
  try {
    const j = await minta("/api/audio/unduhan");
    const baru = Object.fromEntries(j.unduhan.map((u) => [u.sumber, u]));
    if (JSON.stringify(baru) !== JSON.stringify(unduhan)) { unduhan = baru; gambarPelan(); }
    if (j.unduhan.some((u) => u.status !== "siap" && u.status !== "gagal" && u.status !== "belum")) cekUnduhan = setTimeout(periksaUnduhan, 1200);
  } catch { /* dicoba lagi saat layar dibuka */ }
}
