/* Proses yang membuka port di komputer ini. */

import { minta } from "../../inti/api.js";
import { el, galat, ikon, isikan, pesan, tanya, tombolIkon } from "../../inti/dom.js";
import { ukuran } from "../../inti/label.js";
import { ruas } from "../isian.js";

let akar;
let daftar = null;
let cari = "";
let saring = "dengar";
let ulang;

export function buka(e) { akar = e; gambar(); muat(); }
export function tutup() { clearTimeout(ulang); }
export function saat() {}

async function muat() {
  clearTimeout(ulang);
  try {
    daftar = (await minta("/api/ports")).daftar;
    gambarTabel();
  } catch (e) { galat(e); }
  if (akar.isConnected) ulang = setTimeout(muat, 5000);
}

function gambar() {
  isikan(akar,
    el("header.layar-kepala", null, el("h1", null, "Proses"),
      el("input", { type: "search", placeholder: "Cari port atau nama proses", "aria-label": "Cari port atau nama proses", value: cari, oninput: (e) => { cari = e.target.value; gambarTabel(); } }),
      ruas("Tampilkan", { dengar: "Port terbuka", semua: "Semua koneksi" }, saring, (v) => { saring = v; gambarTabel(); }),
      tombolIkon("k-refresh", "Muat ulang", muat)),
    el("p.layar-ket", null, "Aplikasi yang sedang memakai port jaringan. Berguna saat sebuah port “sudah dipakai”."),
    el("div.tabel"));
  gambarTabel();
}

function gambarTabel() {
  const wadah = akar.querySelector(".tabel");
  if (!wadah) return;
  if (!daftar) { isikan(wadah, el("p.redup", null, "Membaca daftar proses…")); return; }
  const q = cari.trim().toLowerCase();
  const d = daftar.filter((p) => (saring === "semua" || p.status === "Dengarkan") && (!q || String(p.port).includes(q) || p.proses.toLowerCase().includes(q)));
  if (!d.length) { isikan(wadah, el("p.redup", null, q ? `Tidak ada port atau proses “${cari.trim()}”.` : "Tidak ada port yang terbuka.")); return; }
  const gulir = wadah.scrollTop;
  isikan(wadah, el("table", null,
    el("thead", null, el("tr", null, ["Port", "Proses", "Status", "Memori", ""].map((t) => el("th", { scope: "col" }, t || el("span.sr", null, "Tindakan"))))),
    el("tbody", null, d.slice(0, 400).map((p) => el("tr", null,
      el("td.angka", null, String(p.port), el("small", null, p.protokol)),
      el("td", null, p.proses || "Tidak diketahui", el("small", null, "PID " + p.pid)),
      el("td", null, p.status),
      el("td.angka", null, p.memori ? ukuran(p.memori) : "–"),
      el("td", null, p.dilindungi
        ? el("span.redup", { title: "Dibutuhkan Windows atau KumiDeck" }, ikon("k-lock"), "Dilindungi")
        : el("button.tbl.kecil", { type: "button", onclick: () => akhiri(p) }, "Akhiri")))))));
  wadah.scrollTop = gulir;
}

async function akhiri(p) {
  if (!(await tanya({ judul: `Akhiri ${p.proses}?`, isi: `Proses PID ${p.pid} langsung ditutup. Pekerjaan yang belum disimpan di aplikasi itu akan hilang.`, setuju: "Akhiri proses", bahaya: true }))) return;
  try { await minta("/api/proc/end", { pid: p.pid }); pesan(`${p.proses} diakhiri.`); } catch (e) { galat(e); }
  muat();
}
