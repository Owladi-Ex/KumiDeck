/* Bunyi ketuk pendek saat tombol ditekan, dibuat langsung tanpa berkas suara. */

import { toko } from "./toko.js";

let ctx;

export function bunyiKetuk() {
  if (!toko.deck?.settings.sound) return;
  try {
    ctx ||= new AudioContext();
    const t = ctx.currentTime;
    const o = ctx.createOscillator();
    const g = ctx.createGain();
    o.type = "triangle";
    o.frequency.setValueAtTime(520, t);
    o.frequency.exponentialRampToValueAtTime(180, t + 0.03);
    g.gain.setValueAtTime(0.05, t);
    g.gain.exponentialRampToValueAtTime(0.0001, t + 0.045);
    o.connect(g).connect(ctx.destination);
    o.start(t);
    o.stop(t + 0.05);
  } catch { /* tidak ada perangkat suara */ }
}
