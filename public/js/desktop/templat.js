/* Isi awal untuk halaman baru. */

const pintas = (label, icon, combo) => ({ label, icon, action: { type: "hotkey", combo } });
const media = (label, icon, cmd, variant) => ({ label, icon, variant: variant || "default", action: { type: "media", cmd } });
const jendela = (label, icon, cmd) => ({ label, icon, action: { type: "jendela", cmd } });

export const TEMPLAT = [
  { nama: "Kosong", ket: "Mulai dari petak kosong", tombol: [] },
  {
    nama: "Musik", ket: "Putar, lompat lagu, dan volume", halaman: "Musik",
    tombol: [
      { widget: { type: "media" }, label: "Lagu", icon: "kd-music", span: { c: 2, r: 1 } }, null,
      media("Sebelumnya", "k-prev", "prev"), media("Putar / jeda", "k-play", "playpause", "accent"), media("Berikutnya", "k-next", "next"),
      { label: "Volume turun", icon: "k-volume-low", action: { type: "volume", mode: "turun" } },
      { label: "Volume naik", icon: "k-volume", action: { type: "volume", mode: "naik" } },
      { label: "%volume%", icon: "k-volume-off", action: { type: "volume", mode: "mute" } },
    ],
  },
  {
    nama: "Rapat", ket: "Mikrofon, kamera, dan berbagi layar di Zoom", halaman: "Rapat",
    tombol: [
      { label: "%mic%", icon: "kd-mic", variant: "accent", action: { type: "mic", mode: "togel" } },
      pintas("Kamera", "k-video", "alt+v"), pintas("Bagikan layar", "k-screencast", "alt+s"),
      pintas("Angkat tangan", "k-hand", "alt+y"), pintas("Obrolan", "k-comment", "alt+h"),
      { label: "Hening total", icon: "k-volume-off", action: { type: "volume", mode: "mute" } },
      { widget: { type: "jam" }, label: "Jam", icon: "k-clock" },
      { label: "Keluar rapat", icon: "k-phone", variant: "dark", action: { type: "hotkey", combo: "alt+q" } },
    ],
  },
  {
    nama: "Jendela", ket: "Susun dan pindahkan jendela", halaman: "Jendela",
    tombol: [
      jendela("Tempel kiri", "k-arrow-left", "kiri"), jendela("Penuhkan", "k-maximize", "maximize"), jendela("Tempel kanan", "k-arrow-right", "kanan"),
      jendela("Kecilkan", "k-minus", "minimize"), jendela("Monitor lain", "k-monitor", "monitor-berikut"), jendela("Semua jendela", "k-layers", "task-view"),
      jendela("Desktop", "k-desktop", "tampilkan-desktop"), pintas("Tangkapan layar", "k-screenshot", "win+shift+s"),
      { label: "Kunci layar", icon: "k-lock", variant: "dark", action: { type: "daya", cmd: "kunci" } },
    ],
  },
  {
    nama: "Menyunting", ket: "Salin, tempel, urungkan, simpan", halaman: "Menyunting",
    tombol: [
      pintas("Salin", "k-copy", "ctrl+c"), pintas("Tempel", "k-clipboard", "ctrl+v"), pintas("Urungkan", "k-undo", "ctrl+z"), pintas("Ulangi", "k-redo", "ctrl+y"),
      pintas("Simpan", "k-save", "ctrl+s"), pintas("Cari", "k-search", "ctrl+f"), pintas("Pilih semua", "k-list", "ctrl+a"), pintas("Cetak", "k-printer", "ctrl+p"),
    ],
  },
  {
    nama: "Pantauan", ket: "CPU, memori, GPU, dan jaringan", halaman: "Pantauan",
    tombol: ["cpu", "ram", "gpu", "jaringan", "jam"].map((t) => ({ widget: { type: t }, label: "", icon: "k-chart-line", variant: "dark" })),
  },
];
