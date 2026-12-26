// Papan contoh untuk uji layar: tiga halaman, folder, widget, dan dua suara.
const t = (id, label, icon, x = {}) => ({ id, label, icon, action: { type: "kosong" }, ...x });
export const contoh = {
  version: 1,
  profile: { name: "Meja kerja", columns: 5, rows: 3 },
  settings: { home: "utama", accent: "#2F6B4F", periksaPembaruan: false },
  soundboard: [
    { id: "s1", name: "Tepuk tangan", sumber: "C:/tidak/ada.mp3", volume: 80 },
    { id: "s2", name: "Sirene", sumber: "C:/tidak/ada2.mp3", volume: 60 },
  ],
  pages: [
    { id: "utama", name: "Utama", keys: [
      t("u1", "Peramban", "k-globe", { action: { type: "buka", target: "https://example.com" } }),
      t("u2", "Salin", "k-star", { action: { type: "pintasan", keys: "Ctrl+C" } }),
      t("u3", "", "", { widget: { type: "cpu" }, variant: "dark" }),
      t("u4", "", "", { widget: { type: "ram" } }),
      t("u5", "%jam%", "k-clock"),
      t("u6", "Catatan", "k-star", { folder: true, keys: [t("u6a", "Rapat", "k-star")] }),
      null,
      t("u8", "Terminal", "k-terminal", { variant: "accent" }),
    ] },
    { id: "aplikasi", name: "Aplikasi", keys: [t("a1", "Editor", "k-star"), null, t("a3", "Surel", "k-star")] },
    { id: "media", name: "Media", keys: [t("m1", "", "", { widget: { type: "media" }, span: { c: 2, r: 1 } })] },
  ],
};
