/* Keadaan Remote yang dipakai semua bagian layar ponsel. */

import { bacaLokal, simpanLokal } from "../inti/dom.js";
import { telusur } from "../inti/telusur.js";

export const kini = {
  deck: null,
  /** Id halaman, atau "suara". */
  tab: "",
  folder: "",
  hidup: { sinyal: {}, monitor: {}, media: {}, server: {}, halaman: "" },
};

export const pilihanLokal = {
  getar: bacaLokal("kumideck-getar") !== "0",
  asli: bacaLokal("kumideck-susunan") === "asli",
  nyala: bacaLokal("kumideck-layar-nyala") === "1",
};
const KUNCI = { getar: ["kumideck-getar", "1", "0"], asli: ["kumideck-susunan", "asli", ""], nyala: ["kumideck-layar-nyala", "1", "0"] };
export function ubahPilihan(nama, ya) {
  pilihanLokal[nama] = ya;
  simpanLokal(KUNCI[nama][0], ya ? KUNCI[nama][1] : KUNCI[nama][2]);
}

export const getar = (pola = 12) => { if (pilihanLokal.getar) navigator.vibrate?.(pola); };
export const halaman = () => kini.deck.pages.find((h) => h.id === kini.tab) || null;
export function folder() {
  const h = kini.folder && halaman();
  const k = h && telusur(h, kini.folder)?.kunci;
  return k?.folder ? k : null;
}
