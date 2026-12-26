/* Label hidup (%jam%, %volume%, …) dan penulisan angka serta waktu. */

export const VARIABEL = {
  "%jam%": "Jam sekarang",
  "%tanggal%": "Tanggal hari ini",
  "%volume%": "Volume komputer",
  "%mic%": "Keadaan mikrofon",
  "%lagu%": "Judul lagu",
  "%artis%": "Nama artis",
  "%cpu%": "Pemakaian CPU",
  "%ram%": "Memori terpakai",
  "%halaman%": "Nama halaman ini",
  "%komputer%": "Nama komputer",
};

const angka = new Intl.NumberFormat("id-ID", { maximumFractionDigits: 1 });
const fJam = new Intl.DateTimeFormat("id-ID", { hour: "2-digit", minute: "2-digit", hour12: false });
const fTanggal = new Intl.DateTimeFormat("id-ID", { weekday: "long", day: "numeric", month: "short" });
const fWaktu = new Intl.DateTimeFormat("id-ID", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit", hour12: false });

export const jam = (d = new Date()) => fJam.format(d).replace(".", ":");
export const tanggal = (d = new Date()) => fTanggal.format(d);
export const waktu = (ms) => fWaktu.format(new Date(ms)).replace(/\.(\d\d)$/, ":$1");
export const persen = (n) => (Number.isFinite(n) ? Math.round(n) + "%" : "–");
export const gb = (n) => angka.format(n || 0) + " GB";
export const kecepatan = (mbit) => (mbit >= 1 ? angka.format(mbit) + " Mb/s" : Math.round((mbit || 0) * 1000) + " kb/s");
export const ukuran = (b) => (b >= 1048576 ? angka.format(b / 1048576) + " MB" : Math.max(1, Math.round((b || 0) / 1024)) + " KB");

export function lalu(ms) {
  const d = Math.max(0, Date.now() - ms) / 1000;
  if (d < 10) return "baru saja";
  if (d < 60) return Math.floor(d) + " detik lalu";
  if (d < 3600) return Math.floor(d / 60) + " menit lalu";
  if (d < 86400) return Math.floor(d / 3600) + " jam lalu";
  return waktu(ms);
}

/** hidup: { sinyal, monitor, media, server, halaman } */
export function isiLabel(teks, hidup) {
  if (!teks || !teks.includes("%")) return teks || "";
  const { sinyal = {}, monitor = {}, media = {}, server = {}, halaman = "" } = hidup;
  const nilai = {
    "%jam%": () => jam(),
    "%tanggal%": () => tanggal(),
    "%volume%": () => (sinyal.volume ? (sinyal.volume.mute ? "Bisu" : persen(sinyal.volume.persen)) : "–"),
    "%mic%": () => (typeof sinyal.micSenyap === "boolean" ? (sinyal.micSenyap ? "Mic mati" : "Mic hidup") : "Tanpa mic"),
    "%lagu%": () => media.judul || "Tidak ada lagu",
    "%artis%": () => media.artis || "",
    "%cpu%": () => persen(monitor.cpu),
    "%ram%": () => gb(monitor.ram),
    "%halaman%": () => halaman,
    "%komputer%": () => server.komputer || "",
    "%clipboard%": () => "",
  };
  return teks.replace(/%[a-z]+%/g, (v) => (nilai[v] ? nilai[v]() : v));
}
export const berubah = (teks) => /%[a-z]+%/.test(teks || "");
