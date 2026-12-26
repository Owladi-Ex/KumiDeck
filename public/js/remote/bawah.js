/* Kendali musik dan volume di bawah papan, serta layar Suara. */

import { minta } from "../inti/api.js";
import { el, galat, ikon, isikan, isikanBila, penggeser, tombolIkon } from "../inti/dom.js";
import { getar, kini } from "./keadaan.js";

const aksi = (isi) => { getar(); return minta("/api/aksi", isi).catch(galat); };
const b = {};
let geser = 0;
let kirim = 0;

export function pasangBawah(akar) {
  b.putar = tombolIkon("k-play", "Putar atau jeda", () => aksi({ type: "media", cmd: "playpause" }), { class: "putar" });
  b.lagu = el("div.lagu");
  b.bisu = tombolIkon("k-volume", "Bisukan", () => aksi({ type: "volume", mode: "mute" }));
  b.geser = penggeser({
    "aria-label": "Volume komputer",
    oninput: () => {
      geser = Date.now();
      kirim ||= setTimeout(() => { kirim = 0; minta("/api/aksi", { type: "volume", mode: "set", nilai: Number(b.geser.value) }).catch(galat); }, 90);
    },
  });
  b.volume = el("div.volume", null, b.bisu, b.geser);
  b.mic = tombolIkon("kd-mic", "Mikrofon", () => aksi({ type: "mic", mode: "togel" }), { class: "mic" });
  b.henti = el("button.tbl.bahaya.henti", { type: "button", hidden: true, onclick: () => { getar(); minta("/api/aksi/hentikan", {}).catch(galat); } }, ikon("k-stop"), "Hentikan urutan");
  akar.append(b.henti, el("div.musik", null, b.lagu,
    tombolIkon("k-prev", "Lagu sebelumnya", () => aksi({ type: "media", cmd: "prev" })), b.putar,
    tombolIkon("k-next", "Lagu berikut", () => aksi({ type: "media", cmd: "next" }))), el("div.suara-baris", null, b.volume, b.mic));
}

export function segarkanBawah() {
  if (!b.putar) return;
  const { sinyal, media } = kini.hidup;
  isikanBila(b.putar, media.status === "memutar", () => ikon(media.status === "memutar" ? "k-pause" : "k-play"));
  isikan(b.lagu, media.judul ? [el("b", null, media.judul), media.artis && el("small", null, media.artis)] : el("small", null, "Tidak ada lagu"));
  const v = sinyal.volume;
  b.volume.hidden = !v;
  if (v) {
    isikanBila(b.bisu, v.mute, () => ikon(v.mute ? "k-volume-off" : "k-volume"));
    b.bisu.setAttribute("aria-pressed", String(v.mute));
    b.volume.classList.toggle("bisu", v.mute);
    if (Date.now() - geser > 900) b.geser.setel(v.persen);
  }
  b.mic.hidden = typeof sinyal.micSenyap !== "boolean";
  isikanBila(b.mic, Boolean(sinyal.micSenyap), () => ikon(sinyal.micSenyap ? "kd-mic-off" : "kd-mic"));
  b.mic.classList.toggle("mati", Boolean(sinyal.micSenyap));
  b.mic.setAttribute("aria-label", sinyal.micSenyap ? "Mikrofon mati, ketuk untuk menghidupkan" : "Mikrofon hidup, ketuk untuk mematikan");
  b.henti.hidden = !(sinyal.urutan > 0);
}

/* ------------------------------------------------------------------ suara --- */

export function gambarSuara(akar) {
  isikan(akar, kini.deck.soundboard.map((s) => el("button.suara", {
    type: "button", data: { id: s.id },
    onclick: async () => {
      getar();
      try { await (kini.hidup.sinyal.suara === s.id ? minta("/api/audio/hentikan", {}) : minta("/api/audio/mainkan", { id: s.id })); } catch (e) { galat(e); }
    },
  }, ikon("k-play"), ikon("k-stop"), el("span", null, s.name))));
  tandaiSuara(akar);
}
export function tandaiSuara(akar) {
  for (const e of akar.children) e.classList.toggle("memutar", e.dataset.id === kini.hidup.sinyal.suara);
}
