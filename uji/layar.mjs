import { server, buka, jalan, cek, T } from "./lab.mjs";
import { contoh } from "./contoh.mjs";
await jalan(async () => {
  const s = await server({ port: 4997, isi: contoh });
  const awal = await s.deck();
  awal.settings.periksaPembaruan = false; awal.settings.sound = false;
  await s.api("/api/deck", { deck: awal, rev: awal.rev });
  const d = await buka(s.B + "/");
  const ke = (n) => d.js(`$$(".rel button").find(b=>b.textContent===${JSON.stringify(n)}).click();await T(350)`);
  const sakelar = (n) => d.js(`$$(".sakelar").find(x=>x.textContent.startsWith(${JSON.stringify(n)})).querySelector("input").click();await T(700)`);

  const tanpaGambar = await d.js(`const {IKON}=await import("/js/inti/ikon.js");const pakai=(await Promise.all(["/js/inti/aksi.js","/js/desktop/templat.js","/js/desktop/inspektur.js","/js/desktop/status.js","/js/desktop/main.js","/js/remote/bawah.js"].map(async f=>(await (await fetch(f)).text()).match(/"kd?-[a-z-]+"/g)||[]))).flat().map(x=>x.slice(1,-1));return [...new Set([...Object.keys(IKON),...pakai])].flatMap(i=>[i,i+"-p"]).filter(i=>!document.getElementById(i))`);
  cek("setiap ikon punya gambar garis dan penuh", tanpaGambar.length === 0, tanpaGambar);

  // tab & halaman
  for (const [i, n] of [[0, "utama"], [1, "aplikasi"]]) { await d.js(`$$(".tab")[${i}].click();await T(300)`); await d.foto("l-" + n); }
  await d.js(`$(".tab-tambah").click();await T(100)`); await d.foto("l-templat");
  await d.js(`$$(".templat-kartu").find(x=>/Musik/.test(x.textContent)).click();await T(700)`); await d.foto("l-musik");
  let k = await s.deck(); cek("halaman dari templat tersimpan", k.pages.length === 4 && k.pages[3].keys.filter(Boolean).length > 5, k.pages.length);
  await d.js(`$('.tab[aria-selected=true]').dispatchEvent(new MouseEvent("contextmenu",{bubbles:true,cancelable:true,clientX:300,clientY:80}));await T(100);$$(".menu-item").find(x=>/Atur halaman/.test(x.textContent)).click();await T(100)`);
  await d.js(`const i=$("dialog input[type=text]");i.value="Lagu";i.dispatchEvent(new Event("input"));$$("dialog .warna input")[3].click();await T(700)`); await d.foto("l-atur-halaman");
  k = await s.deck(); cek("nama dan warna halaman", k.pages[3].name === "Lagu" && k.pages[3].warna === "#2F6B4F", k.pages[3].warna);
  await d.tekan("Escape");

  // setelan
  await ke("Setelan");
  await d.js(`$$(".ruas input").find(x=>x.value==="gelap").click();await T(500)`);
  cek("tema gelap langsung berlaku dan tersimpan", (await d.js(`return document.documentElement.dataset.tema`)) === "gelap" && (await s.deck()).settings.tema === "gelap");
  await sakelar("Ikuti aplikasi");
  await d.js(`$$("button").find(b=>b.textContent==="Tambah aturan").click();await T(100);const i=$(".aturan input");i.value="chrome.exe";i.dispatchEvent(new Event("input"));await T(700)`);
  k = await s.deck(); cek("aturan ganti halaman tersimpan", k.settings.autoProfil && k.otomatis[0]?.proses === "chrome.exe", k.otomatis); await d.foto("l-setelan-gelap");
  const pilihanSuara = await d.js(`const s=$$(".isian").filter(x=>/Penggeser volume mengatur|Soundboard diputar di/.test(x.textContent)).map(x=>x.querySelector("select"));s[1].append(new Option("Uji","uji-perangkat"));s[1].value="uji-perangkat";s[1].dispatchEvent(new Event("change",{bubbles:true}));await T(700);return [s.length,s[0].options[0].textContent.slice(0,8)]`);
  k = await s.deck(); cek("pilihan perangkat suara tersimpan", pilihanSuara.join() === "2,Otomatis" && k.settings.perangkatSuara === "uji-perangkat" && k.settings.perangkatVolume === "", [pilihanSuara, k.settings.perangkatSuara]);
  await d.js(`$$("h2").find(x=>x.textContent==="Suara").scrollIntoView()`); await d.foto("l-setelan-suara");
  await sakelar("Tetap jalan di baki"); cek("tutup ke baki", (await s.deck()).settings.tutupKeBaki === true);
  await sakelar("Buka saat Windows"); cek("mulai otomatis (mode uji)", (await s.deck()).settings.mulaiOtomatis === true);
  await d.js(`$$("button").find(b=>/Lihat cadangan/.test(b.textContent)).click();await T(400);$$("dialog button").find(b=>/Cadangkan sekarang/.test(b.textContent)).click();await T(700)`);
  cek("daftar cadangan terisi", (await d.js(`return $$(".cadangan li").length`)) >= 1); await d.foto("l-cadangan");
  await d.js(`$$(".cadangan button").at(-1).click();await T(150);$$("dialog").at(-1).querySelector(".utama").click();await T(800)`);
  cek("cadangan dipulihkan", (await s.deck()).pages.length >= 3 && !(await d.js(`return !!$("dialog")`)));

  // suara
  const wav = Buffer.concat([Buffer.from("RIFF"), Buffer.from([0x2c, 1, 0, 0]), Buffer.from("WAVEfmt "), Buffer.from([16, 0, 0, 0, 1, 0, 1, 0, 0x40, 0x1f, 0, 0, 0x40, 0x1f, 0, 0, 1, 0, 8, 0]), Buffer.from("data"), Buffer.from([8, 1, 0, 0]), Buffer.alloc(264, 128)]);
  await ke("Suara");
  const n = (await s.deck()).soundboard.length;
  await d.js(`const b=Uint8Array.from(atob("${wav.toString("base64")}"),c=>c.charCodeAt(0));const t=new DataTransfer();t.items.add(new File([b],"Uji seret.wav"));$(".layar").dispatchEvent(new DragEvent("drop",{dataTransfer:t,bubbles:true,cancelable:true}));await T(900)`);
  k = await s.deck(); cek("seret berkas suara ke layar", k.soundboard.length === n + 1 && k.soundboard.at(-1).name === "Uji seret", k.soundboard.length); await d.foto("l-suara");

  // ponsel: izin skrip & cabut
  const h = await buka("http://127.0.0.1:4997/", 1180, 760);
  k = await s.deck(); k.pages[0].keys[14] = { id: "skr", label: "Skrip uji", icon: "k-terminal", action: { type: "skrip", target: "C:\\uji\\tidak-ada.ps1" } }; k.settings.tema = "terang";
  await s.api("/api/deck", { deck: k, rev: k.rev });
  await ke("Ponsel"); await d.foto("l-ponsel");
  // ukuran jendela terkecil
  await ke("Papan");
  await d.c("Emulation.setDeviceMetricsOverride", { width: 720, height: 420, deviceScaleFactor: 1, mobile: false }); await T(300); await d.foto("l-kecil");
  await d.tekan("e", { ctrl: true }); await d.klik('[data-slot="1"]'); await d.foto("l-kecil-sunting");
  const meluap = await d.js(`return document.documentElement.scrollWidth>innerWidth||$(".status").scrollWidth>$(".status").clientWidth+1`);
  cek("tidak meluap di jendela terkecil", !meluap);
  await d.c("Emulation.setDeviceMetricsOverride", { width: 1920, height: 1080, deviceScaleFactor: 1, mobile: false }); await T(300); await d.foto("l-besar");
  // pemilih
  await d.klik(".ikon-besar"); await T(500); await d.foto("l-ikon"); await d.tekan("Escape");
  cek("tanpa galat JS", [...d.galat, ...h.galat].filter((x) => !/40[0-9]/.test(x)).length === 0, [...d.galat, ...h.galat]);
});
