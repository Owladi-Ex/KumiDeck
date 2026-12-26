/* Tema dan warna aksen dari setelan papan. */

import { tintaUntuk } from "./ubin.js";

export const AKSEN_BAWAAN = "#4F5FDB";

export function terapkanTema(setelan) {
  const akar = document.documentElement;
  const gelap = setelan.tema === "gelap" || (setelan.tema === "sistem" && matchMedia("(prefers-color-scheme: dark)").matches);
  akar.dataset.tema = gelap ? "gelap" : "terang";
  const aksen = /^#[0-9a-f]{6}$/i.test(setelan.aksen || "") ? setelan.aksen : AKSEN_BAWAAN;
  akar.style.setProperty("--aksen", aksen);
  akar.style.setProperty("--di-aksen", tintaUntuk(aksen));
  const latar = getComputedStyle(akar).getPropertyValue("--latar").trim();
  document.querySelector('meta[name="theme-color"]')?.setAttribute("content", latar);
}
