// Peladen uji + Edge headless lewat CDP. Dipakai semua skrip uji UI.
// Setiap uji memakai folder sementara baru; data KumiDeck milikmu tidak disentuh.
// Foto layar tersimpan di %TEMP%\\kumideck-uji\\foto.
import fs from "fs";
import os from "os";
import path from "path";
import { spawn } from "child_process";

const AKAR = path.resolve(import.meta.dirname, "..");
const TMP = path.join(os.tmpdir(), "kumideck-uji").replaceAll("\\", "/");
const TARGET = process.env.CARGO_TARGET_DIR || path.join(AKAR, "native-rs/kumideck/target");
const EXE = process.env.KUMIDECK_EXE || path.join(TARGET, "debug/kumideck.exe");
const EDGE = process.env.EDGE || "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe";
const PORT_EDGE = process.env.PORT_EDGE || "9333";
export const T = (ms) => new Promise((r) => setTimeout(r, ms));
const anak = [];
for (const p of ["foto", "data", "edge"]) fs.mkdirSync(`${TMP}/${p}`, { recursive: true });
if (!fs.existsSync(EXE)) { console.log(`GALAT ${EXE} belum ada. Jalankan: cargo build --manifest-path native-rs/kumideck/Cargo.toml`); process.exit(1); }

export async function server({ port = 4999, isi, env = {} } = {}) {
  const D = fs.mkdtempSync(`${TMP}/data/d-`);
  if (isi) fs.writeFileSync(D + "/deck.json", JSON.stringify(isi));
  const p = spawn(EXE, [], {
    env: { ...process.env, KUMIDECK_UJI: D, KUMIDECK_PORT: String(port), ...env },
    stdio: ["ignore", "inherit", "inherit"],
  });
  anak.push(p);
  const B = `http://127.0.0.1:${port}`;
  for (let i = 0; i < 80; i++) { try { await fetch(B + "/api/hello"); break; } catch { await T(100); } }
  const api = async (j, b) => (await fetch(B + j, b === undefined ? {} : { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(b) })).json();
  return { B, D, api, deck: async () => (await api("/api/deck")).deck };
}

let nyala = false;
function edge() {
  if (nyala) return;
  nyala = true;
  anak.push(spawn(EDGE,
    ["--headless=new", `--remote-debugging-port=${PORT_EDGE}`, `--user-data-dir=${fs.mkdtempSync(TMP + "/edge/p-")}`, "--no-first-run", "--mute-audio", "--force-color-profile=srgb", "about:blank"], { stdio: "ignore" }));
}

export async function buka(url, w = 1180, h = 760, hp = false) {
  edge();
  let t;
  for (let i = 0; i < 80; i++) { try { t = await (await fetch(`http://127.0.0.1:${PORT_EDGE}/json/new?about:blank`, { method: "PUT" })).json(); break; } catch { await T(150); } }
  const ws = new WebSocket(t.webSocketDebuggerUrl);
  await new Promise((r) => (ws.onopen = r));
  let n = 0;
  const m = {};
  const galat = [];
  ws.onmessage = (x) => {
    const j = JSON.parse(x.data);
    if (j.id) { m[j.id]?.(j); delete m[j.id]; }
    if (j.method === "Runtime.exceptionThrown") galat.push(j.params.exceptionDetails.exception?.description?.slice(0, 300) || j.params.exceptionDetails.text);
    if (j.method === "Log.entryAdded" && j.params.entry.level === "error") galat.push(j.params.entry.text + " " + (j.params.entry.url || ""));
  };
  const c = (method, params = {}) => new Promise((r) => { m[++n] = r; ws.send(JSON.stringify({ id: n, method, params })); });
  for (const d of ["Runtime", "Page", "Log"]) await c(d + ".enable");
  await c("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: hp ? 2 : 1, mobile: hp });
  if (hp) await c("Emulation.setTouchEmulationEnabled", { enabled: true });
  await c("Page.navigate", { url });
  await T(900);
  const js = async (s) => {
    const r = await c("Runtime.evaluate", {
      expression: `(async()=>{const $=(s)=>document.querySelector(s),$$=(s)=>[...document.querySelectorAll(s)],T=(ms)=>new Promise(r=>setTimeout(r,ms));${s}})()`,
      awaitPromise: true, returnByValue: true, userGesture: true,
    });
    if (r.result.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description || "js");
    return r.result.result.value;
  };
  const titik = (s) => js(`const e=$(${JSON.stringify(s)}); if(!e) throw new Error("tidak ada: "+${JSON.stringify(s)}); e.scrollIntoView({block:"nearest"}); const r=e.getBoundingClientRect(); return [r.x+r.width/2,r.y+r.height/2]`);
  const mouse = (type, x, y, o = {}) => c("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons: type === "mouseReleased" ? 0 : 1, clickCount: 1, ...o });
  const VK = { Enter: 13, Escape: 27, Delete: 46, ArrowRight: 39, ArrowDown: 40, ArrowLeft: 37, ArrowUp: 38, Tab: 9 };
  return {
    js, c, galat, titik, mouse,
    klik: async (s, { tahan = 0, ...o } = {}) => {
      const [x, y] = await titik(s);
      await mouse("mouseMoved", x, y, { buttons: 0, button: "none" });
      await mouse("mousePressed", x, y, o);
      if (tahan) await T(tahan);
      await mouse("mouseReleased", x, y, o);
      await T(60);
    },
    seret: async (a, b, { lepas = true } = {}) => {
      const [x, y] = await titik(a);
      const [p, q] = await titik(b);
      await mouse("mousePressed", x, y);
      for (let i = 1; i <= 8; i++) await mouse("mouseMoved", x + ((p - x) * i) / 8, y + ((q - y) * i) / 8);
      if (lepas) await mouse("mouseReleased", p, q);
      await T(80);
    },
    ketik: async (t) => { await c("Input.insertText", { text: t }); await T(40); },
    tekan: async (key, { code = key, ctrl, alt, shift } = {}) => {
      const e = { key, code, modifiers: (alt ? 1 : 0) | (ctrl ? 2 : 0) | (shift ? 8 : 0), windowsVirtualKeyCode: VK[key] || key.toUpperCase().charCodeAt(0) };
      await c("Input.dispatchKeyEvent", { type: "rawKeyDown", ...e });
      await c("Input.dispatchKeyEvent", { type: "keyUp", ...e });
      await T(60);
    },
    foto: async (f) => { const r = await c("Page.captureScreenshot"); fs.writeFileSync(`${TMP}/foto/${f}.png`, Buffer.from(r.result.data, "base64")); },
  };
}

let gagal = 0;
export const cek = (nama, ok, ket) => { if (!ok) gagal++; console.log((ok ? "ok    " : "GAGAL ") + nama + (ok || ket === undefined ? "" : "  -> " + JSON.stringify(ket))); };
export async function jalan(fn, batas = 55000) {
  const selesai = (k) => { clearTimeout(t); for (const p of anak) p.kill(); process.exit(k); };
  const t = setTimeout(() => { console.log("BATAS WAKTU"); selesai(1); }, batas);
  try { await fn(); } catch (e) { console.log("GALAT", e); gagal++; }
  console.log(gagal ? `${gagal} gagal` : "semua lulus");
  selesai(gagal ? 1 : 0);
}
