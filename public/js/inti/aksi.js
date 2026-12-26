/* Semua jenis aksi: nama, ikon, isian bawaan, dan ringkasan satu baris. */

export const MEDIA = { playpause: "Putar atau jeda", next: "Lagu berikut", prev: "Lagu sebelumnya", stop: "Berhenti", volup: "Volume naik", voldown: "Volume turun", mute: "Bisukan" };
export const VOLUME = { naik: "Naikkan 5%", turun: "Turunkan 5%", mute: "Bisukan atau bunyikan", set: "Setel ke angka tertentu" };
export const MIC = { togel: "Matikan atau hidupkan", senyap: "Matikan semua", nyala: "Hidupkan" };
export const JENDELA = { minimize: "Kecilkan", maximize: "Penuhkan", restore: "Kembalikan ukuran", kiri: "Tempel ke kiri", kanan: "Tempel ke kanan", "monitor-berikut": "Pindah ke monitor lain", "tutup-jendela": "Tutup jendela", "task-view": "Lihat semua jendela", "tampilkan-desktop": "Tampilkan desktop" };
export const DAYA = { kunci: "Kunci layar", tidur: "Tidurkan komputer", restart: "Mulai ulang", matikan: "Matikan komputer", batal: "Batalkan matikan atau mulai ulang" };
export const METODE = ["GET", "POST", "PUT", "PATCH", "DELETE"];

/* `bawaan` selalu lengkap: isian yang tidak disentuh tetap punya nilai. */
export const AKSI = {
  buka: { nama: "Buka aplikasi atau alamat", ikon: "k-external-link", bawaan: { target: "" } },
  hotkey: { nama: "Tekan pintasan", ikon: "kd-keyboard", bawaan: { combo: "" } },
  teks: { nama: "Ketik teks", ikon: "k-pencil", bawaan: { text: "" } },
  suara: { nama: "Putar suara", ikon: "kd-music", bawaan: { soundId: "" } },
  halaman: { nama: "Pindah halaman", ikon: "k-book", bawaan: { pageId: "" } },
  media: { nama: "Kendalikan musik", ikon: "k-play", bawaan: { cmd: "playpause" } },
  volume: { nama: "Atur volume", ikon: "k-volume", bawaan: { mode: "naik" } },
  mic: { nama: "Atur mikrofon", ikon: "kd-mic", bawaan: { mode: "togel" } },
  jendela: { nama: "Atur jendela", ikon: "kd-window", bawaan: { cmd: "minimize" } },
  daya: { nama: "Daya komputer", ikon: "kd-power", bawaan: { cmd: "kunci" } },
  urutan: { nama: "Jalankan berurutan", ikon: "k-layers", bawaan: { steps: [] } },
  kondisional: { nama: "Tergantung aplikasi", ikon: "k-condition", bawaan: { syarat: { proses: "", jendela: "" }, aktif: { type: "kosong" }, tidakAktif: { type: "kosong" } } },
  skrip: { nama: "Jalankan skrip", ikon: "k-terminal", bawaan: { target: "", args: "", izin: false } },
  http: { nama: "Kirim permintaan HTTP", ikon: "k-globe", bawaan: { method: "GET", url: "", body: "", headers: [] } },
  tunggu: { nama: "Tunggu", ikon: "k-clock", bawaan: { nilai: 500 } },
  kosong: { nama: "Belum ada aksi", ikon: "k-circle-dashed", bawaan: {} },
};

export const aksiBaru = (type) => ({ type, ...structuredClone(AKSI[type]?.bawaan || {}) });

export const WIDGET = {
  jam: { nama: "Jam", ikon: "k-clock" },
  media: { nama: "Lagu yang diputar", ikon: "kd-music" },
  cpu: { nama: "CPU", ikon: "kd-cpu" },
  ram: { nama: "Memori", ikon: "kd-ram" },
  gpu: { nama: "GPU", ikon: "kd-gpu" },
  jaringan: { nama: "Jaringan", ikon: "kd-network" },
};

const potong = (t, n = 48) => (t.length > n ? t.slice(0, n - 1) + "…" : t);
const namaBerkas = (t) => String(t || "").split(/[\\/]/).pop();

export const tulisCombo = (c) => String(c || "").split("+").filter(Boolean)
  .map((b) => ({ ctrl: "Ctrl", win: "Win", alt: "Alt", shift: "Shift", esc: "Esc", printscreen: "PrtSc", plus: "+", minus: "-", koma: ",", titik: "." })[b] || b[0].toUpperCase() + b.slice(1))
  .join(" + ");

/** Satu baris yang menjelaskan apa yang terjadi kalau tombol ditekan. */
export function ringkas(a, deck) {
  if (!a) return "";
  switch (a.type) {
    case "buka": return a.target ? "Membuka " + potong(/^https?:/.test(a.target) ? a.target.replace(/^https?:\/\/(www\.)?/, "").replace(/\/$/, "") : namaBerkas(a.target)) : "Belum ada tujuan";
    case "hotkey": return a.combo ? "Menekan " + tulisCombo(a.combo) : "Pintasan belum diisi";
    case "teks": return a.text ? `Mengetik “${potong(a.text.replace(/\s+/g, " "), 32)}”` : "Teks belum diisi";
    case "suara": {
      const s = deck?.soundboard?.find((s) => s.id === a.soundId);
      return s ? "Memutar " + s.name : "Suara belum dipilih";
    }
    case "halaman": {
      const h = deck?.pages?.find((h) => h.id === a.pageId);
      return h ? "Ke halaman " + h.name : "Halaman belum dipilih";
    }
    case "media": return MEDIA[a.cmd || "playpause"] || AKSI.media.nama;
    case "volume": return a.mode === "set" ? `Volume ke ${a.nilai ?? 50}%` : "Volume: " + (VOLUME[a.mode || "naik"] || "").toLowerCase();
    case "mic": return "Mikrofon: " + (MIC[a.mode || "togel"] || "").toLowerCase();
    case "jendela": return JENDELA[a.cmd || "minimize"] || AKSI.jendela.nama;
    case "daya": return DAYA[a.cmd || "kunci"] || AKSI.daya.nama;
    case "urutan": return `${a.steps?.length || 0} langkah berurutan`;
    case "kondisional": return "Tergantung " + (a.syarat?.proses || a.syarat?.jendela || "aplikasi yang dibuka");
    case "skrip": return a.target ? "Menjalankan " + namaBerkas(a.target) : "Skrip belum dipilih";
    case "http": return a.url ? `${a.method || "GET"} ${potong(a.url.replace(/^https?:\/\//, ""), 36)}` : "Alamat belum diisi";
    case "tunggu": return `Menunggu ${a.nilai ?? 500} ms`;
    default: return "Belum ada aksi";
  }
}

export const ringkasTombol = (k, deck) => {
  if (k.folder) return `Folder berisi ${(k.keys || []).filter(Boolean).length} tombol`;
  if (k.widget && (!k.action || k.action.type === "kosong")) return "Menampilkan " + (WIDGET[k.widget.type]?.nama || "data").toLowerCase();
  return ringkas(k.action, deck);
};
