// Cincin fokus hanya untuk pengguna keyboard. Tombol media atau pintasan yang
// dikirim KumiDeck ke Windows ikut diterima jendelanya sendiri, dan itu tidak
// boleh membuat tombol yang baru diklik tampak nyangkut.
import { server, buka, jalan, cek } from "./lab.mjs";
import { contoh } from "./contoh.mjs";
await jalan(async () => {
  const s = await server({ port: 4995, isi: contoh });
  const d = await buka(s.B + "/");
  // Permintaan ditahan supaya uji tidak mengubah musik yang sedang diputar.
  await d.js(`const asli=fetch;window.fetch=(u,o)=>/\\/api\\/(aksi|press)$/.test(u)?Promise.resolve(new Response('{"ok":true}',{headers:{"content-type":"application/json"}})):asli(u,o)`);
  const cincin = () => d.js(`const a=document.activeElement,g=getComputedStyle(a);return a!==document.body&&g.outlineStyle!=="none"&&parseFloat(g.outlineWidth)>0`);
  const media = async () => { for (const type of ["rawKeyDown", "keyUp"]) await d.c("Input.dispatchKeyEvent", { type, key: "MediaTrackNext", code: "MediaTrackNext", windowsVirtualKeyCode: 0xb0 }); };
  await d.klik('.st-media [aria-label="Lagu berikut"]'); await media();
  cek("klik lalu tombol media: tidak ada cincin", !(await cincin()));
  await d.klik('.ubin'); await d.tekan("c", { ctrl: true });
  cek("klik ubin lalu pintasan: tidak ada cincin", !(await cincin()));
  await d.tekan("Tab");
  cek("Tab: cincin fokus tetap tampil", await cincin());
  await d.klik('.st-media [aria-label="Lagu sebelumnya"]');
  cek("klik lagi: cincin hilang", !(await cincin()));
});
