/* Bilah bawah: lagu, volume, mikrofon, keadaan komputer, dan ponsel. */

import { minta } from "../inti/api.js";
import { el, galat, ikon, isikan, isikanBila, penggeser, tombolIkon } from "../inti/dom.js";
import { gb, persen } from "../inti/label.js";
import { kabari, keLayar, toko } from "./toko.js";

const aksi = (isi) => minta("/api/aksi", isi).then((j) => {
  if (j.volume) { toko.hidup.sinyal = { ...toko.hidup.sinyal, volume: j.volume }; kabari("hidup"); }
}).catch(galat);

const b = {};
let geser = 0;
let kirimVolume;

export function pasangStatus(akar) {
  b.putar = tombolIkon("k-play", "Putar atau jeda", () => aksi({ type: "media", cmd: "playpause" }));
  b.lagu = el("span.st-lagu");
  b.media = el("div.st-media", { role: "group", "aria-label": "Musik" },
    tombolIkon("k-prev", "Lagu sebelumnya", () => aksi({ type: "media", cmd: "prev" })), b.putar,
    tombolIkon("k-next", "Lagu berikut", () => aksi({ type: "media", cmd: "next" })), b.lagu);
  b.bisu = tombolIkon("k-volume", "Bisukan", () => aksi({ type: "volume", mode: "mute" }));
  b.geser = penggeser({
    "aria-label": "Volume komputer",
    oninput: (e) => {
      geser = Date.now();
      b.angka.textContent = e.target.value + "%";
      /* Cukup satu permintaan per 80 ms walau penggesernya bergerak terus. */
      kirimVolume ||= setTimeout(() => { kirimVolume = 0; aksi({ type: "volume", mode: "set", nilai: Number(b.geser.value) }); }, 80);
    },
  });
  b.angka = el("output");
  b.volume = el("div.st-volume", { role: "group", "aria-label": "Volume" }, b.bisu, b.geser, b.angka);
  b.mic = el("button.st-mic", { type: "button", title: "Matikan atau hidupkan semua mikrofon", onclick: () => aksi({ type: "mic", mode: "togel" }) });
  b.henti = el("button.tbl.kecil.bahaya", { type: "button", hidden: true, onclick: () => minta("/api/aksi/hentikan", {}).catch(galat) }, ikon("k-stop"), "Hentikan urutan");
  b.komputer = el("span.st-komputer");
  b.ponsel = el("button.st-ponsel", { type: "button", onclick: () => keLayar("ponsel") });
  akar.append(b.media, b.volume, b.mic, b.henti, el("span.st-ruang"), b.komputer, b.ponsel);
  segarkanStatus();
}

export function segarkanStatus() {
  if (!b.media) return;
  const { sinyal, monitor, media } = toko.hidup;
  const main = media.status === "memutar";
  isikanBila(b.putar, main, () => ikon(main ? "k-pause" : "k-play"));
  isikan(b.lagu, media.judul ? [el("b", null, media.judul), media.artis && el("span", null, media.artis)] : el("span", null, "Tidak ada lagu"));
  b.lagu.title = [media.judul, media.artis].filter(Boolean).join(", ");

  const v = sinyal.volume;
  b.volume.hidden = !v;
  if (v) {
    isikanBila(b.bisu, v.mute, () => ikon(v.mute ? "k-volume-off" : "k-volume"));
    b.bisu.title = v.mute ? "Bunyikan lagi" : "Bisukan";
    b.bisu.setAttribute("aria-label", b.bisu.title);
    b.bisu.setAttribute("aria-pressed", String(v.mute));
    /* Jangan melawan tangan pengguna yang sedang menggeser. */
    if (Date.now() - geser > 700) { b.geser.setel(v.persen); b.angka.textContent = v.persen + "%"; }
    b.volume.classList.toggle("bisu", v.mute);
  }
  const adaMic = typeof sinyal.micSenyap === "boolean";
  b.mic.hidden = !adaMic;
  if (adaMic) {
    isikanBila(b.mic, sinyal.micSenyap, () => [ikon(sinyal.micSenyap ? "kd-mic-off" : "kd-mic"), sinyal.micSenyap ? "Mic mati" : "Mic hidup"]);
    b.mic.classList.toggle("mati", sinyal.micSenyap);
    b.mic.setAttribute("aria-pressed", String(!sinyal.micSenyap));
  }
  b.henti.hidden = !(sinyal.urutan > 0);
  b.komputer.textContent = monitor.ramTotal ? `CPU ${persen(monitor.cpu)}, memori ${gb(monitor.ram)}` : "";
  const n = toko.perangkat.filter((p) => p.terhubung).length;
  isikanBila(b.ponsel, n, () => [ikon("kd-phone"), n ? `${n} ponsel tersambung` : "Pasang ponsel"]);
}
