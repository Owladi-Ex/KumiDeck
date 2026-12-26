/* Daftar ikon tombol dengan nama Indonesia, untuk pemilih dan pencarian. */

export const IKON = {
  "k-play": "putar mulai", "k-pause": "jeda", "k-stop": "berhenti", "k-next": "lagu berikut", "k-prev": "lagu sebelumnya",
  "k-volume": "suara keras volume", "k-volume-off": "bisu senyap", "kd-music": "musik lagu", "k-headphones": "headphone telinga",
  "kd-mic": "mikrofon", "kd-mic-off": "mikrofon mati", "k-video": "kamera video rekam", "k-camera": "foto kamera", "k-image": "gambar foto",
  "k-globe": "web peramban internet", "k-link": "tautan", "k-external-link": "buka luar", "k-search": "cari", "k-mail": "surel email",
  "k-comment": "obrolan chat pesan", "k-phone": "telepon", "kd-phone": "ponsel hp", "k-bell": "lonceng notifikasi", "k-calendar": "kalender jadwal",
  "k-clock": "jam waktu", "k-file": "berkas dokumen", "k-folder": "folder", "k-book": "buku", "k-inbox": "kotak masuk",
  "k-code": "kode program", "k-terminal": "terminal konsol", "k-database": "data server", "k-layers": "lapisan urutan", "k-grid": "papan aplikasi",
  "k-home": "rumah beranda", "k-list": "daftar", "k-pencil": "pensil tulis sunting", "k-copy": "salin", "k-download": "unduh", "k-upload": "unggah tempel",
  "k-trash": "hapus sampah", "k-refresh": "muat ulang segarkan", "k-undo": "urungkan", "k-redo": "ulangi", "k-plus": "tambah", "k-minus": "kurang",
  "k-check": "centang selesai", "k-close": "silang tutup", "k-check-circle": "berhasil", "k-alert": "peringatan", "k-info": "info",
  "k-lock": "kunci gembok", "k-shield": "perisai aman", "kd-power": "daya matikan", "k-settings": "setelan gir", "kd-keyboard": "papan ketik keyboard",
  "kd-window": "jendela", "k-monitor": "layar monitor", "k-maximize": "perbesar", "k-minimize": "perkecil", "k-rotate": "putar", "k-flip": "balik",
  "kd-cpu": "prosesor cpu", "kd-ram": "memori ram", "kd-gpu": "kartu grafis gpu", "kd-network": "jaringan", "kd-process": "proses",
  "k-user": "orang", "k-users": "orang tim rapat", "k-wallet": "dompet uang", "k-cart": "belanja keranjang", "k-gamepad": "gim game",
  "k-palette": "warna desain", "k-coffee": "kopi istirahat", "k-star": "bintang favorit", "k-heart": "hati suka", "k-sparkle": "kilau ai",
  "k-bolt": "petir cepat", "k-sun": "matahari terang", "k-moon": "bulan gelap malam", "k-cloud": "awan", "k-wind": "angin", "k-tag": "label",
  "k-eye": "mata lihat", "k-share": "bagikan", "k-chart-bar": "grafik batang", "k-chart-line": "grafik garis", "k-chart-pie": "grafik lingkaran",
  "k-trend-up": "naik", "k-trend-down": "turun", "k-arrow-left": "panah kiri kembali", "k-arrow-right": "panah kanan", "k-arrow-up": "panah atas",
  "k-arrow-down": "panah bawah", "kd-qr": "kode qr", "kd-pin": "sematkan pin", "k-condition": "syarat cabang",
};
delete IKON["k-phone"];

/* Nama ikon dari papan 2.x yang tidak punya padanan langsung. */
const LAMA = { "i-doc": "k-file", "i-help": "k-info", "i-x": "k-close", "i-pen": "k-pencil", "i-back": "k-arrow-left", "i-mark": "kd-mark", "i-chev": "k-chevron-down" };

/** Id ikon papan menjadi { sprite } atau { url } untuk gambar unggahan. */
export function urai(id) {
  const v = String(id || "");
  if (v.startsWith("kst_")) return { url: "/ikon/" + encodeURIComponent(v) };
  const s = LAMA[v] || (v.startsWith("i-") ? "k-" + v.slice(2) : v);
  return { sprite: s in IKON || s.startsWith("kd-") || s.startsWith("k-chevron") ? s : "k-grid" };
}
