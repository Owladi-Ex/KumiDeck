/* Daftar ikon tombol dengan nama Indonesia, untuk pemilih dan pencarian. */

export const IKON = {
  /* musik dan suara */
  "k-play": "putar mulai", "k-pause": "jeda", "k-stop": "berhenti", "k-prev": "lagu sebelumnya", "k-next": "lagu berikut",
  "k-shuffle": "acak lagu", "k-repeat": "ulang lagu", "k-volume": "suara keras volume naik", "k-volume-low": "suara pelan volume turun",
  "k-volume-off": "bisu senyap", "kd-music": "musik lagu", "k-playlist": "daftar putar lagu", "k-headphones": "headphone telinga",
  "kd-mic": "mikrofon", "kd-mic-off": "mikrofon mati",
  /* rekam dan siaran */
  "k-video": "kamera video", "k-camera": "foto kamera", "k-screenshot": "tangkapan layar potong", "k-record": "rekam", "k-broadcast": "siaran langsung stream obs",
  "k-screencast": "bagikan layar", "k-film": "film video", "k-tv": "televisi tv", "k-image": "gambar foto",
  /* aplikasi */
  "k-discord": "discord", "k-spotify": "spotify musik", "k-youtube": "youtube video", "k-twitch": "twitch siaran", "k-steam": "steam game gim",
  "k-whatsapp": "whatsapp wa obrolan", "k-telegram": "telegram obrolan", "k-instagram": "instagram ig", "k-tiktok": "tiktok", "k-x": "x twitter",
  "k-facebook": "facebook fb", "k-chrome": "chrome peramban", "k-github": "github kode", "k-figma": "figma desain", "k-notion": "notion catatan", "k-windows": "windows mulai",
  /* komputer */
  "k-globe": "web peramban internet", "k-terminal": "terminal konsol", "k-code": "kode program", "k-bug": "kutu debug", "k-branch": "cabang git",
  "k-database": "data server", "k-calculator": "kalkulator hitung", "k-gear": "gir setelan", "k-settings": "pengatur setelan", "kd-window": "jendela",
  "k-monitor": "layar monitor", "k-desktop": "komputer pc", "kd-keyboard": "papan ketik keyboard", "k-mouse": "tetikus mouse", "k-printer": "cetak printer",
  "kd-cpu": "prosesor cpu", "kd-ram": "memori ram", "kd-gpu": "kartu grafis gpu", "kd-process": "kinerja proses", "k-pulse": "denyut aktivitas",
  "kd-network": "jaringan wifi", "k-bluetooth": "bluetooth", "k-battery": "baterai", "kd-power": "daya matikan", "k-lock": "kunci gembok",
  "k-lock-open": "buka kunci gembok", "k-key": "kunci sandi", "k-shield": "perisai aman", "kd-phone": "ponsel hp",
  /* berkas dan menyunting */
  "k-folder": "folder", "k-file": "berkas dokumen", "k-save": "simpan disket", "k-copy": "salin", "k-clipboard": "tempel papan klip", "k-cut": "potong gunting",
  "k-undo": "urungkan", "k-redo": "ulangi", "k-search": "cari", "k-pencil": "pensil tulis sunting", "k-note": "catatan tulis", "k-trash": "hapus sampah",
  "k-download": "unduh", "k-upload": "unggah", "k-link": "tautan", "k-external-link": "buka luar", "k-share": "bagikan", "k-inbox": "kotak masuk",
  "k-list": "daftar", "k-layers": "lapisan urutan", "k-grid": "papan aplikasi", "k-book": "buku", "k-bookmark": "penanda markah",
  /* orang dan pekerjaan */
  "k-comment": "obrolan chat pesan", "k-mail": "surel email", "k-phone": "telepon", "k-bell": "lonceng notifikasi", "k-hand": "angkat tangan",
  "k-user": "orang", "k-users": "orang tim rapat", "k-calendar": "kalender jadwal", "k-clock": "jam waktu", "k-timer": "pewaktu stopwatch",
  "k-chart-bar": "grafik batang", "k-chart-line": "grafik garis", "k-chart-pie": "grafik lingkaran", "k-trend-up": "naik", "k-trend-down": "turun",
  "k-wallet": "dompet uang", "k-cart": "belanja keranjang", "k-tag": "label", "k-flag": "bendera", "kd-pin": "sematkan pin", "k-pin-map": "lokasi peta",
  /* suasana */
  "k-gamepad": "gim game", "k-trophy": "piala menang", "k-palette": "warna desain", "k-brush": "kuas lukis paint", "k-wand": "tongkat sihir ai", "k-sparkle": "kilau ai",
  "k-robot": "robot ai", "k-star": "bintang favorit", "k-heart": "hati suka", "k-thumb": "jempol suka", "k-smile": "senyum emoji", "k-bolt": "petir cepat",
  "k-fire": "api", "k-rocket": "roket", "k-lamp": "lampu ide", "k-coffee": "kopi istirahat", "k-car": "mobil", "k-cube": "kotak 3d",
  "k-sun": "matahari terang", "k-moon": "bulan gelap malam", "k-cloud": "awan", "k-wind": "angin",
  /* tanda dan arah */
  "k-home": "rumah beranda", "k-plus": "tambah", "k-minus": "kurang", "k-check": "centang selesai", "k-close": "silang tutup",
  "k-check-circle": "berhasil", "k-alert": "peringatan", "k-info": "info", "k-eye": "mata lihat", "k-refresh": "muat ulang segarkan",
  "k-rotate": "putar", "k-flip": "balik", "k-maximize": "perbesar", "k-minimize": "perkecil", "k-arrow-left": "panah kiri kembali",
  "k-arrow-right": "panah kanan", "k-arrow-up": "panah atas", "k-arrow-down": "panah bawah", "kd-qr": "kode qr", "k-condition": "syarat cabang",
};

/* Nama ikon dari papan 2.x yang tidak punya padanan langsung. */
const LAMA = { "i-doc": "k-file", "i-help": "k-info", "i-x": "k-close", "i-pen": "k-pencil", "i-back": "k-arrow-left", "i-mark": "kd-mark", "i-chev": "k-chevron-down" };

/** Id ikon papan menjadi { sprite } atau { url } untuk gambar unggahan. */
export function urai(id) {
  const v = String(id || "");
  if (v.startsWith("kst_")) return { url: "/ikon/" + encodeURIComponent(v) };
  const s = LAMA[v] || (v.startsWith("i-") ? "k-" + v.slice(2) : v);
  return { sprite: s in IKON || s.startsWith("kd-") || s.startsWith("k-chevron") ? s : "k-grid" };
}
