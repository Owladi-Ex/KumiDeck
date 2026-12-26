/* Formulir satu aksi. Dipakai untuk aksi utama, tekan lama, langkah urutan,
   dan cabang bersyarat, jadi semuanya bisa memakai jenis aksi yang sama. */

import { AKSI, aksiBaru, DAYA, JENDELA, MEDIA, METODE, MIC, ringkas, VOLUME } from "../inti/aksi.js";
import { el, ikon, isikan, tombolIkon } from "../inti/dom.js";
import { isian, isianPintasan, isianProses, pilihan, pilihJalur, teks } from "./isian.js";
import { pilihAplikasi } from "./pemilih.js";
import { toko } from "./toko.js";

/**
 * ambil()              aksi terbaru
 * ubah(fn, gabung)     fn menerima aksi di dalam papan dan mengubahnya
 * tanpa                jenis yang tidak ditawarkan di sini
 * saatAplikasi(app)    dipanggil sesudah memilih aplikasi (mengisi nama dan ikon)
 */
export function editorAksi({ ambil, ubah, tanpa = ["tunggu"], saatAplikasi, nama = "Jenis aksi" }) {
  const akar = el("div.editor-aksi");
  const ganti = (baru) => {
    ubah((a) => {
      for (const k of Object.keys(a)) delete a[k];
      Object.assign(a, structuredClone(baru));
    });
    gambar();
  };
  const set = (k) => (v) => ubah((a) => { a[k] = v; }, k);

  function gambar() {
    const a = ambil();
    if (!a) return;
    const jenis = Object.entries(AKSI).filter(([t]) => !tanpa.includes(t) || t === a.type).map(([t, d]) => [t, d.nama]);
    isikan(akar,
      pilihan(jenis, a.type, (t) => ganti(aksiBaru(t)), { "aria-label": nama }),
      el("div.editor-isi", null, bidang(a)));
  }

  function bidang(a) {
    switch (a.type) {
      case "buka": {
        const t = teks(a.target, set("target"), { placeholder: "notepad, https://…, atau C:\\Berkas" });
        const pakai = (v) => { if (v) { t.value = v; set("target")(v); } };
        return [
          isian("Yang dibuka", t),
          el("div.tbl-baris", null,
            el("button.tbl.kecil", {
              type: "button",
              onclick: () => pilihAplikasi((app) => { pakai(app.target); saatAplikasi?.(app); }),
            }, "Aplikasi"),
            el("button.tbl.kecil", { type: "button", onclick: async () => pakai(await pilihJalur("berkas")) }, "Berkas"),
            el("button.tbl.kecil", { type: "button", onclick: async () => pakai(await pilihJalur("folder")) }, "Folder")),
          isian("Argumen", teks(a.args, set("args"), { placeholder: "Boleh dikosongkan" })),
        ];
      }
      case "hotkey": return isianPintasan("Kombinasi tombol", a.combo, set("combo"),
        "Pintasan yang ditangkap Windows sendiri, seperti Win+L, ketik saja di kolomnya.");
      case "teks": return isian("Teks yang diketik", el("textarea", { rows: "4", oninput: (e) => set("text")(e.target.value) }, a.text || ""),
        "Baris baru menjadi Enter. Jangan simpan kata sandi di sini, karena papan tidak dienkripsi.");
      case "suara": return toko.deck.soundboard.length
        ? isian("Suara", pilihan([["", "Pilih suara"], ...toko.deck.soundboard.map((s) => [s.id, s.name])], a.soundId || "", set("soundId")))
        : el("p.redup", null, "Soundboard masih kosong. Tambahkan suara di layar Suara dulu.");
      case "halaman": return isian("Halaman tujuan", pilihan([["", "Pilih halaman"], ...toko.deck.pages.map((h) => [h.id, h.name])], a.pageId || "", set("pageId")));
      case "media": return isian("Perintah", pilihan(MEDIA, a.cmd || "playpause", set("cmd")));
      case "mic": return isian("Perintah", pilihan(MIC, a.mode || "togel", set("mode")));
      case "jendela": return isian("Perintah", pilihan(JENDELA, a.cmd || "minimize", set("cmd")), "Berlaku untuk jendela yang terakhir kamu pakai.");
      case "daya": return isian("Perintah", pilihan(DAYA, a.cmd || "kunci", set("cmd")),
        "Mulai ulang dan matikan menunggu 5 detik, jadi masih bisa dibatalkan.");
      case "volume": return [
        isian("Perintah", pilihan(VOLUME, a.mode || "naik", (v) => { ubah((x) => { x.mode = v; if (v === "set") x.nilai ??= 50; else delete x.nilai; }); gambar(); })),
        a.mode === "set" && angka("Volume (%)", a.nilai ?? 50, 0, 100, 5, set("nilai")),
      ];
      case "tunggu": return angka("Lama (milidetik)", a.nilai ?? 500, 0, 60000, 100, set("nilai"));
      case "skrip": return bidangSkrip(a);
      case "http": return bidangHttp(a);
      case "urutan": return bidangUrutan(a);
      case "kondisional": return bidangSyarat(a);
      default: return null;
    }
  }

  function bidangSkrip(a) {
    /* Izin melekat pada berkas yang sudah dilihat pengguna, bukan pada tombol. */
    const setSkrip = (k) => (v) => ubah((x) => { if (x[k] !== v) { x[k] = v; x.izin = false; } }, k);
    const t = teks(a.target, setSkrip("target"), { placeholder: "C:\\Skrip\\cadangkan.ps1" });
    return [
      isian("Berkas", t, "Bisa .ps1, .bat, .cmd, .exe, .vbs, atau .py."),
      el("div.tbl-baris", null, el("button.tbl.kecil", {
        type: "button",
        onclick: async () => { const v = await pilihJalur("skrip"); if (v) { t.value = v; setSkrip("target")(v); } },
      }, "Pilih berkas")),
      isian("Argumen", teks(a.args, setSkrip("args"), { placeholder: "Boleh dikosongkan" }), "Pakai tanda kutip untuk argumen yang mengandung spasi."),
      el("p.redup", null, a.izin ? "Sudah diizinkan berjalan." : "KumiDeck akan meminta izinmu saat tombol ini ditekan pertama kali."),
    ];
  }

  function bidangHttp(a) {
    const kepala = a.headers || [];
    return [
      el("div.isian-dua", null,
        isian("Metode", pilihan(METODE.map((m) => [m, m]), a.method || "GET", (v) => { set("method")(v); gambar(); })),
        isian("Alamat", teks(a.url, set("url"), { type: "url", placeholder: "http://192.168.1.10/lampu" }))),
      a.method && a.method !== "GET" && isian("Isi", el("textarea", { rows: "3", spellcheck: "false", oninput: (e) => set("body")(e.target.value) }, a.body || "")),
      el("fieldset.isian", null, el("legend", null, "Header"),
        kepala.map((h, i) => el("div.isian-gabung", null,
          teks(h.name, (v) => ubah((x) => { x.headers[i].name = v; }, "hn" + i), { placeholder: "Nama", "aria-label": "Nama header" }),
          teks(h.value, (v) => ubah((x) => { x.headers[i].value = v; }, "hv" + i), { placeholder: "Nilai", "aria-label": "Nilai header" }),
          tombolIkon("k-close", "Hapus header", () => { ubah((x) => { x.headers.splice(i, 1); }); gambar(); }))),
        el("button.tbl.kecil", {
          type: "button",
          onclick: () => { ubah((x) => { (x.headers ||= []).push({ name: "", value: "" }); }); gambar(); },
        }, "Tambah header")),
    ];
  }

  function bidangUrutan(a) {
    const steps = a.steps || [];
    const geser = (i, n) => { ubah((x) => { const [s] = x.steps.splice(i, 1); x.steps.splice(i + n, 0, s); }); gambar(); };
    return [
      steps.length ? el("ol.langkah-daftar", null, steps.map((s, i) => el("li", null,
        el("div.langkah-kepala", null,
          el("strong", null, `Langkah ${i + 1}`),
          tombolIkon("k-arrow-up", "Naikkan langkah", () => geser(i, -1), { disabled: i === 0 }),
          tombolIkon("k-arrow-down", "Turunkan langkah", () => geser(i, 1), { disabled: i === steps.length - 1 }),
          tombolIkon("k-trash", "Hapus langkah", () => { ubah((x) => { x.steps.splice(i, 1); }); gambar(); })),
        editorAksi({
          ambil: () => ambil()?.steps?.[i]?.action,
          ubah: (fn, g) => ubah((x) => fn(x.steps[i].action), g && `s${i}.${g}`),
          tanpa: ["urutan", "kondisional"],
          nama: `Aksi langkah ${i + 1}`,
        }),
        angka("Jeda sebelumnya (ms)", s.delay || 0, 0, 60000, 100, (v) => ubah((x) => { x.steps[i].delay = v; }, "d" + i)))))
        : el("p.redup", null, "Aksi di sini dijalankan satu per satu dari atas ke bawah."),
      el("button.tbl.kecil", {
        type: "button", disabled: steps.length >= 20,
        onclick: () => { ubah((x) => { (x.steps ||= []).push({ delay: x.steps?.length ? 200 : 0, action: aksiBaru("buka") }); }); gambar(); },
      }, ikon("k-plus"), "Tambah langkah"),
    ];
  }

  function bidangSyarat(a) {
    const syarat = a.syarat || {};
    const cabang = (k, judul) => el("fieldset.cabang", null, el("legend", null, judul), editorAksi({
      ambil: () => ambil()?.[k] || { type: "kosong" },
      ubah: (fn, g) => ubah((x) => fn(x[k] ||= { type: "kosong" }), g && `${k}.${g}`),
      tanpa: ["tunggu", "kondisional"],
      nama: judul,
    }));
    const setS = (k) => (v) => ubah((x) => { (x.syarat ||= {})[k] = v; }, "sy" + k);
    return [
      isianProses("Kalau aplikasi yang dipakai adalah", syarat.proses, setS("proses")),
      isian("Dan judul jendelanya memuat", teks(syarat.jendela, setS("jendela"), { placeholder: "Boleh dikosongkan" })),
      cabang("aktif", "Maka jalankan"),
      cabang("tidakAktif", "Selain itu jalankan"),
    ];
  }

  gambar();
  return akar;
}

export function angka(label, nilai, min, max, step, onubah) {
  return isian(label, el("input", {
    type: "number", min, max, step, value: nilai,
    oninput: (e) => { if (e.target.value !== "" && e.target.checkValidity() || Number.isFinite(e.target.valueAsNumber)) onubah(Math.max(min, Math.min(max, Math.round(e.target.valueAsNumber)))); },
  }));
}

export { ringkas };
