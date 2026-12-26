import { server, buka, jalan, cek, T } from "./lab.mjs";
import fs from "fs";
await jalan(async () => {
  // Loopback diperlakukan sebagai LAN di peladen ini; papan disiapkan lewat berkas.
  const k = (id, label, x = {}) => ({ id, label, icon: "k-star", action: { type: "kosong" }, ...x });
  const isi = {
    version: 1, profile: { name: "Uji", columns: 5, rows: 3 }, settings: { home: "h1", sound: false, periksaPembaruan: false },
    soundboard: [{ id: "s1", name: "Tepuk tangan", sumber: "C:/tidak/ada.mp3", volume: 80 }, { id: "s2", name: "Sirene", sumber: "C:/tidak/ada2.mp3", volume: 80 }],
    pages: [
      { id: "h1", name: "Satu", keys: [k("a", "Alfa"), k("b", "Ke dua", { action: { type: "halaman", pageId: "h2" }, actionKedua: { type: "halaman", pageId: "h1" } }), k("c", "Map", { folder: true, keys: [k("c1", "Dalam"), null, k("c2", "", { folder: true, label: "Map dalam", keys: [k("c3", "Paling dalam")] })] }), k("w", "", { widget: { type: "ram" }, variant: "dark" }), k("s", "Skrip", { action: { type: "skrip", target: "C:\\uji\\x.bat" }, variant: "accent" }), k("m", "", { widget: { type: "media" }, span: { c: 2, r: 1 } }), null, k("j", "%jam%", { icon: "k-clock" })] },
      { id: "h2", name: "Dua", keys: [k("z", "Zeta")] }],
  };
  const s = await server({ port: 4998, isi, env: { KUMIDECK_UJI_LAN: "1" } });
  const kode = JSON.parse(fs.readFileSync(s.D + "/secret.json")).token;
  const d = await buka(s.B + "/remote", 390, 844, true);
  cek("tanpa pasangan: layar kode tampil", await d.js(`return !$("#lapis-pasangan").hidden`)); await d.foto("r-kode");
  await d.js(`$("#kode").value="ZZZZ-ZZZZ";$("#form-kode").requestSubmit();await T(400)`);
  cek("kode salah diberi tahu", /salah/i.test(await d.js(`return $("#galat-kode").textContent`)));
  await d.js(`$("#kode").value="${kode}";$("#form-kode").requestSubmit();await T(700)`);
  cek("terpasang dengan kode", await d.js(`return $("#lapis-pasangan").hidden&&document.body.classList.contains("siap")`));
  cek("kunci milik ponsel sendiri (bukan kode)", (await d.js(`return localStorage["kumideck-token-remote"].length`)) >= 32);
  await d.foto("r-papan");
  const tab = () => d.js(`return $('.tab[aria-selected=true]').textContent`);
  const sentuh = async (sel, tahan = 40, ke = [0, 0]) => {
    const [x, y] = await d.titik(sel);
    await d.c("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
    if (ke[0] || ke[1]) for (let i = 1; i < 6; i++) await d.c("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: x + (ke[0] * i) / 5, y: y + (ke[1] * i) / 5 }] });
    await T(tahan);
    await d.c("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    await T(350);
  };
  await sentuh('[data-id="b"]'); cek("ketuk menjalankan aksi", (await tab()) === "Dua", await tab());
  await sentuh('[data-id="z"]', 20, [150, 0]); cek("usap kembali ke halaman sebelumnya", (await tab()) === "Satu", await tab());
  await sentuh('[data-id="b"]', 700); cek("tahan menjalankan aksi kedua saja", (await tab()) === "Satu");
  await sentuh('[data-id="c"]'); cek("folder terbuka", !!(await d.js(`return $('[data-id="c1"]')&&!$(".jejak").hidden`)));
  await sentuh('[data-id="c2"]'); cek("folder di dalam folder terbuka", !!(await d.js(`return $('[data-id="c3"]')`)));
  await d.js(`$(".jejak button").click();await T(250)`); cek("kembali ke folder induk", !!(await d.js(`return $('[data-id="c1"]')`)));
  await d.js(`history.back();await T(250)`); cek("tombol kembali menutup folder", !!(await d.js(`return $('[data-id="a"]')&&$(".jejak").hidden`)));
  await sentuh('[data-id="s"]'); const p = await d.js(`return $(".pesan")?.textContent`); cek("skrip: diarahkan ke komputer", /komputer/.test(p), p);
  await d.js(`$$(".tab").at(-1).click();await T(150)`); cek("tab Suara", (await d.js(`return $$(".suara").length`)) === 2); await d.foto("r-suara");
  await d.js(`$$(".tab")[0].click();$(".menu-buka").click();await T(150)`); await d.foto("r-menu"); await d.js(`$(".menu").hidePopover()`);
  await d.c("Emulation.setDeviceMetricsOverride", { width: 844, height: 390, deviceScaleFactor: 2, mobile: true }); await T(400); await d.foto("r-lanskap");
  cek("lanskap memakai susunan asli 5 kolom", (await d.js(`return getComputedStyle($(".papan-ruang")).getPropertyValue("--kolom")`)).trim() === "5");
  // migrasi ponsel versi 2: kuncinya adalah kode lama
  const kode2 = kode;
  await d.js(`localStorage["kumideck-token-remote"]=${JSON.stringify(kode2)}.toLowerCase();location.reload()`); await T(1300);
  cek("ponsel lama ditukar tanpa memindai ulang", await d.js(`return $("#lapis-pasangan").hidden&&localStorage["kumideck-token-remote"].length>=32`));
  cek("tanpa galat JS", d.galat.filter((x) => !/40[19]|status of 40/.test(x)).length === 0, d.galat);
});
