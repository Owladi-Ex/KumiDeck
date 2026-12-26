// Jalankan semua uji tampilan. Tiap uji punya peladen dan Edge sendiri.
//   node uji/semua.mjs            semuanya, dua sekaligus
//   node uji/desktop.mjs          satu saja, dengan rincian
import { spawn } from "child_process";

const antre = ["desktop", "layar", "remote", "berdua", "fokus"].map((nama, i) => ({ nama, port: 9333 + i }));
let gagal = false;

const satu = ({ nama, port }) => new Promise((selesai) => {
  const p = spawn(process.execPath, [`${import.meta.dirname}/${nama}.mjs`], { env: { ...process.env, PORT_EDGE: String(port) }, stdio: ["ignore", "pipe", "inherit"] });
  let isi = "";
  p.stdout.on("data", (x) => (isi += x));
  p.on("close", (kode) => {
    const lulus = (isi.match(/^ok /gm) || []).length;
    console.log(`${nama}: ${lulus} lulus${kode ? "\n" + isi.split("\n").filter((b) => b && !b.startsWith("ok ")).join("\n") : ""}`);
    gagal ||= kode !== 0;
    selesai();
  });
});
const pekerja = async () => { while (antre.length) await satu(antre.shift()); };
await Promise.all([pekerja(), pekerja()]);
process.exit(gagal ? 1 : 0);
