/* Bilah judul: menyeret jendela dan tombol kecilkan, penuhkan, tutup.
   Di browser biasa bilahnya tetap ada, tetapi tombol jendelanya tidak. */

import { $, ikon, tombolIkon } from "../inti/dom.js";
import { dengar, toko } from "./toko.js";

const j = window.__kdJendela;
export const diAplikasi = Boolean(j);
const kirim = (p) => { try { j?.postMessage(p); } catch { /* jendela sedang ditutup */ } };

export function pasangJendela(bilah) {
  if (!j) return;
  document.body.classList.add("di-aplikasi");
  const penuh = tombolIkon("k-maximize", "Penuhkan", () => kirim("maksimalkan"));
  $(".jendela-tombol").append(
    tombolIkon("k-minus", "Kecilkan", () => kirim("minimalkan")),
    penuh,
    tombolIkon("k-close", "Tutup", () => kirim("tutup"), { class: "tutup" }),
  );
  j.addEventListener("message", (e) => {
    if (e.data !== "maks" && e.data !== "normal") return;
    const m = e.data === "maks";
    penuh.replaceChildren(ikon(m ? "k-minimize" : "k-maximize"));
    penuh.title = m ? "Kembalikan ukuran" : "Penuhkan";
    penuh.setAttribute("aria-label", penuh.title);
  });

  /* Seret dimulai sesudah pointer bergerak, supaya klik ganda tetap terbaca. */
  bilah.addEventListener("pointerdown", (e) => {
    if (e.button !== 0 || e.target.closest("button, input, a, select")) return;
    const gerak = (g) => {
      if (Math.hypot(g.clientX - e.clientX, g.clientY - e.clientY) < 4) return;
      lepas();
      kirim("geser");
    };
    const lepas = () => {
      removeEventListener("pointermove", gerak);
      removeEventListener("pointerup", lepas);
    };
    addEventListener("pointermove", gerak);
    addEventListener("pointerup", lepas);
  });
  bilah.addEventListener("dblclick", (e) => { if (!e.target.closest("button")) kirim("maksimalkan"); });

  let teratas;
  const samakan = () => {
    const kini = Boolean(toko.deck?.settings.teratas);
    if (kini === teratas) return;
    teratas = kini;
    kirim("teratas:" + (kini ? "1" : "0"));
  };
  samakan();
  dengar((apa) => { if (apa === "deck") samakan(); });
}
