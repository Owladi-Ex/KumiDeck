/* Menyusun public/assets/sprite.svg dari ikon Phosphor (MIT).

   npm pack @phosphor-icons/core@2.1.1   lalu ekstrak di mana saja
   node scripts/ikon.mjs <folder package>

   Tiap ikon punya dua gambar: `id` bergaris tebal untuk menu dan tombol kecil,
   `id-p` berisi penuh untuk ubin papan supaya terbaca dari jauh. */
import fs from "node:fs";
import path from "node:path";

const paket = process.argv[2];
if (!paket) { console.error("Pakai: node scripts/ikon.mjs <folder package @phosphor-icons/core>"); process.exit(1); }

/* Bentuk yang memang hanya garis: versi penuhnya menjadi kotak pejal atau malah lebih tipis. */
const GARIS = {
  "k-arrow-up": "arrow-up", "k-arrow-down": "arrow-down", "k-arrow-left": "arrow-left", "k-arrow-right": "arrow-right",
  "k-chevron-up": "caret-up", "k-chevron-down": "caret-down", "k-chevron-left": "caret-left", "k-chevron-right": "caret-right",
  "k-plus": "plus", "k-minus": "minus", "k-check": "check", "k-close": "x", "k-more": "dots-three", "k-list": "list-bullets",
  "k-undo": "arrow-u-up-left", "k-redo": "arrow-u-up-right", "k-refresh": "arrows-clockwise", "k-rotate": "arrow-clockwise",
  "k-search": "magnifying-glass", "k-external-link": "arrow-square-out", "k-link": "link", "k-code": "code",
  "k-trend-up": "trend-up", "k-trend-down": "trend-down", "k-chart-line": "chart-line", "k-wind": "wind",
  "k-maximize": "corners-out", "k-minimize": "corners-in", "k-circle-dashed": "circle-dashed", "k-condition": "git-fork",
  "kd-network": "wifi-high", "kd-power": "power", "k-shuffle": "shuffle", "k-repeat": "repeat", "k-pulse": "pulse",
  "k-screenshot": "crop", "k-bluetooth": "bluetooth", "k-branch": "git-branch", "k-download": "download-simple", "k-upload": "upload-simple", "k-settings": "sliders-horizontal",
  "k-broadcast": "broadcast", "k-save": "floppy-disk", "k-note": "note-pencil", "k-battery": "battery-high", "k-chrome": "google-chrome-logo",
};

/* Kendali musik dikenali dari bentuk pejalnya, juga di ukuran kecil. */
const PEJAL = { "k-play": "play", "k-pause": "pause", "k-stop": "stop", "k-next": "skip-forward", "k-prev": "skip-back" };

const DUA = {
  "k-volume": "speaker-high", "k-volume-low": "speaker-low", "k-volume-off": "speaker-x", "kd-music": "music-notes", "k-headphones": "headphones",
  "kd-mic": "microphone", "kd-mic-off": "microphone-slash", "k-video": "video-camera", "k-camera": "camera", "k-image": "image",
  "k-record": "record", "k-screencast": "screencast", "k-playlist": "playlist", "k-film": "film-strip",
  "k-globe": "globe-hemisphere-west", "k-mail": "envelope-simple", "k-comment": "chat-text", "kd-phone": "device-mobile", "k-phone": "phone",
  "k-bell": "bell", "k-calendar": "calendar-dots", "k-clock": "clock", "k-timer": "timer", "k-hand": "hand",
  "k-file": "file-text", "k-folder": "folder", "k-book": "book-open", "k-inbox": "tray", "k-bookmark": "bookmark-simple",
  "k-terminal": "terminal-window", "k-database": "database", "k-layers": "stack", "k-grid": "squares-four", "k-bug": "bug",
  "k-home": "house", "k-pencil": "pencil-simple", "k-copy": "copy", "k-clipboard": "clipboard-text", "k-cut": "scissors",
  "k-printer": "printer", "k-trash": "trash", "k-calculator": "calculator",
  "k-check-circle": "check-circle", "k-alert": "warning", "k-info": "info", "k-lock": "lock-simple", "k-lock-open": "lock-simple-open", "k-key": "key",
  "k-shield": "shield-check", "k-gear": "gear-six", "kd-keyboard": "keyboard", "k-mouse": "mouse-simple",
  "kd-window": "app-window", "k-monitor": "monitor", "k-desktop": "desktop-tower", "k-flip": "flip-horizontal",
  "kd-cpu": "cpu", "kd-ram": "memory", "kd-gpu": "graphics-card", "kd-process": "gauge", "k-cube": "cube",
  "k-user": "user", "k-users": "users", "k-wallet": "wallet", "k-cart": "shopping-cart", "k-gamepad": "game-controller", "k-trophy": "trophy",
  "k-palette": "palette", "k-brush": "paint-brush", "k-wand": "magic-wand", "k-robot": "robot", "k-coffee": "coffee", "k-star": "star", "k-heart": "heart",
  "k-sparkle": "sparkle", "k-bolt": "lightning", "k-fire": "fire", "k-rocket": "rocket-launch", "k-lamp": "lightbulb", "k-smile": "smiley", "k-thumb": "thumbs-up",
  "k-sun": "sun", "k-moon": "moon", "k-cloud": "cloud", "k-tag": "tag", "k-flag": "flag", "k-pin-map": "map-pin", "k-car": "car", "k-tv": "television",
  "k-eye": "eye", "k-share": "share-network", "k-chart-bar": "chart-bar", "k-chart-pie": "chart-pie-slice", "kd-qr": "qr-code", "kd-pin": "push-pin",
  "k-discord": "discord-logo", "k-spotify": "spotify-logo", "k-youtube": "youtube-logo", "k-twitch": "twitch-logo", "k-steam": "steam-logo",
  "k-whatsapp": "whatsapp-logo", "k-telegram": "telegram-logo", "k-instagram": "instagram-logo", "k-tiktok": "tiktok-logo", "k-x": "x-logo",
  "k-facebook": "facebook-logo", "k-github": "github-logo", "k-figma": "figma-logo", "k-notion": "notion-logo",
  "k-windows": "windows-logo",
};

const isi = (gaya, nama) => {
  const svg = fs.readFileSync(path.join(paket, "assets", gaya, `${nama}-${gaya}.svg`), "utf8");
  return svg.slice(svg.indexOf(">") + 1, svg.lastIndexOf("</svg>"));
};
const simbol = (id, gambar) => `<symbol id="${id}" viewBox="0 0 256 256" fill="currentColor">${gambar}</symbol>`;

const baris = [];
const tambah = (daftar, garis, penuh) => {
  for (const [id, nama] of Object.entries(daftar)) baris.push(simbol(id, isi(garis, nama)), simbol(id + "-p", isi(penuh, nama)));
};
tambah(GARIS, "bold", "bold");
tambah(PEJAL, "fill", "fill");
tambah(DUA, "bold", "fill");

const kotak = (x, y) => `<rect x="${x}" y="${y}" width="92" height="92" rx="26"/>`;
const tanda = kotak(28, 28) + kotak(136, 28) + kotak(28, 136) + kotak(136, 136);
baris.push(simbol("kd-mark", tanda), simbol("kd-mark-p", tanda));

const berkas = path.join(import.meta.dirname, "..", "public", "assets", "sprite.svg");
fs.writeFileSync(berkas, `<svg xmlns="http://www.w3.org/2000/svg">\n<!-- Dibuat oleh scripts/ikon.mjs. Ikon: Phosphor Icons, lisensi MIT. -->\n${baris.join("\n")}\n</svg>\n`);
console.log(`${baris.length / 2} ikon, ${(fs.statSync(berkas).size / 1024).toFixed(0)} KB`);
