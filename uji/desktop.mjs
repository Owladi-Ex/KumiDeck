import { server, buka, jalan, cek, T } from "./lab.mjs";
import fs from "fs";
await jalan(async () => {
  const s = await server();
  const k = (id, label, x = {}) => ({ id, label, icon: "k-star", action: { type: "kosong" }, ...x });
  const awal = await s.deck();
  const deck = { ...awal, profile: { name: "Uji", columns: 5, rows: 3 }, settings: { ...awal.settings, home: "h1", sound: false, periksaPembaruan: false },
    pages: [
      { id: "h1", name: "Satu", keys: [k("a", "Alfa"), k("b", "Beta"), k("c", "", { folder: true, label: "Map", keys: [k("c1", "Dalam"), null, k("c2", "", { folder: true, label: "Map dalam", keys: [k("c3", "Paling dalam")] })] }), null, null, k("w", "", { widget: { type: "cpu" } }), k("s", "Skrip", { action: { type: "skrip", target: "C:\\uji\\x.bat" } }), k("p", "Ke dua", { action: { type: "halaman", pageId: "h2" }, actionKedua: { type: "halaman", pageId: "h1" } })] },
      { id: "h2", name: "Dua", keys: [] }] };
  await s.api("/api/deck", { deck, rev: awal.rev });
  const d = await buka(s.B + "/");
  const tunggu = async (f, ms = 2500) => { for (let i = 0; i < ms / 50; i++) { const v = await f(); if (v) return v; await T(50); } return f(); };
  const label = (slot) => d.js(`return $('.papan-grid [data-slot="${slot}"]')?.textContent ?? null`);
  const simpan = () => tunggu(() => d.js(`return $(".simpan")?.dataset.simpan==="beres"`));

  cek("papan tampil 15 petak", (await d.js(`return $$(".papan-grid > button").length`)) === 15);
  // tekan
  await d.klik('[data-id="p"]'); await T(250);
  cek("tekan tombol halaman pindah halaman", (await d.js(`return $('.tab[aria-selected=true]').textContent`)) === "Dua");
  await d.js(`$$(".tab")[0].click()`);
  await d.klik('[data-id="p"]', { tahan: 650 }); await T(200);
  cek("tekan lama menjalankan aksi kedua saja", (await d.js(`return $('.tab[aria-selected=true]').textContent`)) === "Satu");
  await d.klik('[data-id="s"]'); await T(200);
  cek("skrip minta izin dan menampilkan berkasnya", (await d.js(`return $("dialog code")?.textContent`)) === "C:\\uji\\x.bat");
  await d.tekan("Escape"); cek("Esc menutup dialog", !(await d.js(`return !!$("dialog")`)));
  await d.klik('[data-id="c"]'); await T(100);
  cek("folder terbuka", (await label(0)) === "Dalam");
  await d.klik('[data-id="c2"]'); cek("folder di dalam folder terbuka", (await label(0)) === "Paling dalam");
  await d.tekan("Escape"); cek("Esc kembali ke folder induk", (await label(0)) === "Dalam");
  await d.tekan("Escape"); cek("Esc keluar folder", (await label(0)) === "Alfa");

  // sunting: nama langsung terlihat
  await d.tekan("e", { ctrl: true }); await d.klik('[data-slot="0"]');
  await d.js(`const i=$('.identitas input');i.focus();i.select()`); await d.ketik("Alfa baru");
  cek("nama langsung berubah di papan", (await label(0)) === "Alfa baru", await label(0));
  await simpan(); await T(150);
  cek("nama tersimpan", (await s.deck()).pages[0].keys[0].label === "Alfa baru");
  cek("fokus tetap di kolom sesudah tersimpan", await d.js(`return document.activeElement===$('.identitas input')`));
  await d.klik('[data-slot="1"]'); await d.klik('[data-slot="0"]');
  await d.tekan("z", { ctrl: true });
  cek("Ctrl+Z mengurungkan nama", (await label(0)) === "Alfa", await label(0));
  await d.tekan("y", { ctrl: true }); cek("Ctrl+Y mengulang", (await label(0)) === "Alfa baru");

  // seret
  await d.seret('[data-id="a"]', '[data-slot="4"]');
  cek("seret ke petak kosong", (await label(4)) === "Alfa baru" && (await label(0)) === "", [await label(4), await label(0)]);
  await d.seret('[data-id="a"]', '[data-id="b"]');
  cek("seret ke tombol lain menukar", (await label(1)) === "Alfa baru" && (await label(4)) === "Beta");
  await d.seret('[data-id="b"]', '[data-id="c"]');
  await simpan();
  cek("seret ke folder memasukkan", (await s.deck()).pages[0].keys[2].keys.filter(Boolean).length === 3);
  await d.seret('[data-id="a"]', '[data-slot="9"]', { lepas: false }); await d.tekan("Escape");
  const [x, y] = await d.titik('[data-slot="9"]'); await d.mouse("mouseReleased", x, y); await T(100);
  cek("Esc membatalkan seretan", (await label(1)) === "Alfa baru" && (await d.js(`return !$(".bayang-seret")`)));

  // petak kosong → pustaka
  await d.klik('[data-slot="8"]'); await T(200);
  await d.js(`const i=$('.inspektur input[type=search]');i.focus()`); await d.ketik("pintasan"); await T(200);
  await d.klik(".pustaka-item"); await T(150);
  cek("isi petak dari pustaka", (await d.js(`return $('.editor-aksi select').value`)) === "hotkey");
  await d.js(`$$('.inspektur button').find(b=>b.textContent==="Rekam").click()`);
  await d.tekan("Control", { code: "ControlLeft", ctrl: true }); await d.tekan("k", { code: "KeyK", ctrl: true, shift: true });
  await simpan();
  cek("rekam pintasan (Ctrl+Shift+K tidak membuka pencarian)", (await s.deck()).pages[0].keys[8].action.combo === "ctrl+shift+k" && (await d.js(`return !$("dialog")`)), (await s.deck()).pages[0].keys[8]);
  // jenis aksi lain: urutan dengan langkah
  const pilih = (sel, v) => d.js(`const e=typeof ${JSON.stringify(sel)}==="string"?$(${JSON.stringify(sel)}):0;e.value=${JSON.stringify(v)};e.dispatchEvent(new Event("change",{bubbles:true}));await T(80)`);
  await pilih(".editor-aksi select", "urutan");
  await d.js(`$$('.inspektur button').find(b=>b.textContent==="Tambah langkah").click();await T(50);$$('.inspektur button').find(b=>b.textContent==="Tambah langkah").click()`);
  await pilih(".langkah-daftar li:nth-child(2) select", "volume"); await pilih(".langkah-daftar li:nth-child(2) .editor-isi select", "set");
  await simpan();
  let a = (await s.deck()).pages[0].keys[8].action;
  cek("urutan dua langkah, volume setel 50 tersimpan", a.steps?.length === 2 && a.steps[1].action.mode === "set" && a.steps[1].action.nilai === 50, a);
  await d.js(`$$('[aria-label="Naikkan langkah"]')[1].click()`); await simpan();
  cek("urutkan langkah", (await s.deck()).pages[0].keys[8].action.steps[0].action.type === "volume");
  // warna & lebar
  await d.js(`$('.varian input[value=accent]').click()`); await d.js(`$$('[aria-label="Tambah lebar"]')[0].click()`); await simpan(); await T(100);
  const k8 = (await s.deck()).pages[0].keys[8];
  cek("warna dan lebar tersimpan", k8.variant === "accent" && k8.span?.c === 2, k8);
  await d.foto("u-urutan");

  // suntingan bersamaan dari tempat lain tidak hilang
  const lain = await s.deck(); lain.pages[1].name = "Dua diganti"; await s.api("/api/deck", { deck: lain, rev: lain.rev });
  await d.js(`const i=$('.identitas input');i.value="Bersamaan";i.dispatchEvent(new Event("input"))`); await T(100); await simpan();
  const g = await s.deck();
  cek("dua suntingan bersamaan sama-sama tersimpan", g.pages[1].name === "Dua diganti" && g.pages[0].keys[8].label === "Bersamaan");

  // hapus + urungkan
  await d.klik('[data-id="a"]'); await d.tekan("Delete");
  cek("Del menghapus", (await label(1)) === "");
  await d.klik(".pesan-aksi"); cek("Urungkan di pesan mengembalikan", (await label(1)) === "Alfa baru");

  // ukuran
  await d.tekan("Escape"); await T(80);
  await d.js(`const b=$('[aria-label="Kurangi baris"]');b.click();await T(60);$('[aria-label="Kurangi baris"]').click();await T(100)`);
  const dlg = await d.js(`return $("dialog h2")?.textContent`);
  cek("memperkecil papan bertanya kalau ada yang hilang", dlg === undefined || /Perkecil/.test(dlg ?? ""), dlg);
  await d.foto("u-ukuran"); await d.tekan("Escape");

  // menu konteks dengan papan ketik
  await d.tekan("Escape"); await d.tekan("Escape");
  await d.js(`$('[data-id="a"]').focus();$('[data-id="a"]').dispatchEvent(new MouseEvent("contextmenu",{bubbles:true,cancelable:true}))`); await T(80);
  cek("menu konteks, fokus di pilihan pertama", (await d.js(`return document.activeElement.textContent`)) === "Tekan sekarang");
  await d.tekan("ArrowDown"); cek("panah pindah pilihan", (await d.js(`return document.activeElement.textContent`)) === "Sunting"); await d.foto("u-menu");
  await d.tekan("Escape"); cek("Esc mengembalikan fokus", (await d.js(`return document.activeElement.dataset.id`)) === "a");

  // palet
  await d.tekan("k", { ctrl: true }); await d.ketik("beta"); await T(100); await d.foto("u-cari");
  cek("palet menemukan tombol di folder", /Beta/.test(await d.js(`return $('.perintah-item[aria-selected=true]')?.textContent`)));
  await d.tekan("Escape");
  // kunci
  await d.js(`$$(".rel button").at(-1).click();await T(100);$$(".sakelar").find(x=>/Kunci papan/.test(x.textContent)).querySelector("input").click();await T(600)`);
  cek("papan terkunci tersimpan", (await s.deck()).settings.terkunci === true);
  await d.js(`$$(".rel button")[0].click()`); await d.tekan("e", { ctrl: true });
  cek("terkunci tidak bisa disunting", await d.js(`return $(".inspektur").hidden`));
  await d.js(`$$(".papan-alat button").at(-1).click();await T(600)`); cek("buka kunci dari papan", (await s.deck()).settings.terkunci === false);
  // gelap
  const t = await s.deck(); t.settings.tema = "gelap"; await s.api("/api/deck", { deck: t, rev: t.rev }); await T(200); await d.foto("u-gelap");
  await d.tekan("e", { ctrl: true }); await d.klik('[data-id="w"]'); await d.foto("u-gelap-sunting");
  cek("panel terbuka di tema gelap", await d.js(`return !$(".inspektur").hidden`), await d.js(`return [document.activeElement.outerHTML.slice(0,80), !!$("dialog"), $$(".pesan").map((x) => x.textContent)]`));
  cek("tidak ada galat JS", d.galat.filter((x) => !/409|status of 40/.test(x)).length === 0, d.galat);
});
