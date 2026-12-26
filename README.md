# KumiDeck

Papan tombol (stream deck) untuk Windows. Satu ketukan membuka aplikasi,
menekan pintasan, memutar suara, mengatur musik, atau menjalankan skrip. Ponsel
di Wi-Fi yang sama bisa menjadi papan tombol nirkabel.

Semuanya berjalan di komputermu sendiri: tanpa akun, tanpa cloud, satu berkas
`KumiDeck.exe` sekitar 3,5 MB.

## Unduh

Ambil versi terbaru di halaman
[Releases](https://github.com/Owladi-Ex/KumiDeck/releases/latest):

| Berkas | Untuk |
|---|---|
| `KumiDeck-<versi>-setup.exe` | Dipasang seperti aplikasi biasa. Versi lama digantikan di tempat, papanmu tetap ada. |
| `KumiDeck-<versi>-portabel.zip` | Ekstrak ke mana saja, lalu buka `KumiDeck.exe`. |
| `KumiDeck-<versi>-remote.apk` | Aplikasi untuk ponsel Android. |
| `SHA256.txt` | Sidik jari berkas di atas. |

Butuh Windows 10 (1809) atau lebih baru, 64-bit, dan Microsoft Edge WebView2
Runtime. Windows 11 sudah menyertakannya.

## Memakai papan

- **Ketuk** tombol untuk menjalankannya. **Tekan lama** menjalankan aksi kedua
  kalau diisi.
- Tekan **Ctrl+E** untuk menyunting. Pilih petak, ubah di panel samping, dan
  hasilnya langsung terlihat di papan. Semua perubahan tersimpan sendiri.
- **Seret** tombol untuk memindahkannya, juga ke halaman lain atau ke folder.
- Klik kanan tombol, petak kosong, atau tab halaman untuk pilihan lain.

| Pintasan | Guna |
|---|---|
| `Ctrl+K` | Cari tombol, halaman, dan perintah |
| `Ctrl+E` | Mulai atau selesai menyunting |
| `Ctrl+1` sampai `Ctrl+9` | Pindah halaman |
| `Ctrl+Z`, `Ctrl+Y` | Urungkan, ulangi |
| `Ctrl+C`, `Ctrl+V`, `Ctrl+D` | Salin, tempel, gandakan tombol |

### Yang bisa dilakukan tombol

Membuka aplikasi, berkas, atau alamat. Menekan pintasan. Mengetik teks. Memutar
suara. Mengendalikan musik, volume, dan mikrofon. Mengatur jendela. Mengunci,
menidurkan, atau mematikan komputer. Menjalankan skrip (`.bat`, `.cmd`, `.ps1`,
`.exe`). Mengirim permintaan HTTP. Berpindah halaman. Menjalankan beberapa aksi
berurutan, atau memilih aksi menurut aplikasi yang sedang dipakai.

Tombol juga bisa menjadi **folder**, atau **widget** jam, lagu, CPU, memori,
GPU, dan jaringan. Labelnya boleh memuat `%jam%`, `%tanggal%`, `%volume%`,
`%mic%`, `%lagu%`, `%artis%`, `%halaman%`, `%komputer%`, `%cpu%`, dan `%ram%`.

Halaman bisa berganti sendiri mengikuti aplikasi yang sedang kamu pakai; atur di
Setelan.

## Memakai ponsel

1. Di KumiDeck, buka **Ponsel**. Kode QR tampil di sana.
2. Pindai dengan aplikasi **KumiDeck Remote**, atau buka alamatnya di browser
   ponsel lalu ketik kodenya.

Setiap ponsel punya kunci sendiri, jadi mencabut satu ponsel tidak memengaruhi
yang lain. Lihat [`android/README.md`](android/README.md) untuk APK. Tanpa APK,
papan juga bisa dipasang dari Chrome lewat HTTPS: nyalakan **Sediakan HTTPS** di
Setelan, lalu ikuti petunjuk di layar Ponsel.

## Data dan keamanan

- Papan, ikon, suara, kunci ponsel, dan sertifikat ada di folder `data` di
  samping `KumiDeck.exe`. Kalau folder itu tidak bisa ditulis, KumiDeck memakai
  `%LOCALAPPDATA%\KumiDeck\data`. Mencopot pemasangan tidak menghapusnya.
- KumiDeck membuat cadangan otomatis, beberapa yang terbaru dan satu per hari.
  Pulihkan lewat Setelan.
- Situs web lain tidak bisa memanggil KumiDeck, dan ponsel hanya bisa menekan
  tombol yang sudah ada di papan.
- Skrip meminta izin sekali untuk setiap tombol. Kalau berkas atau argumennya
  diganti, izinnya diminta lagi.
- Pakai di jaringan yang kamu percaya. Jangan membuka portnya ke internet.

## Mengembangkan

Butuh Rust stabil dan Visual Studio Build Tools (C++).

```powershell
cargo run --manifest-path native-rs\kumideck\Cargo.toml   # build pengembangan
.\scripts\rilis.ps1                                       # exe, zip, pemasang, SHA256
```

Pemasang butuh [Inno Setup](https://jrsoftware.org/isdl.php) 6 atau 7; tanpa
itu, skrip tetap membuat exe dan zip. APK dibangun lewat
`android\build-apk.ps1`.

Tampilan adalah modul JavaScript biasa di `public/`, tanpa langkah build. Build
pengembangan membacanya langsung dari disk, jadi cukup muat ulang halaman.
Build rilis menanamnya ke dalam exe.

| Folder | Isi |
|---|---|
| `native-rs/kumideck/src/server/` | Server lokal, pemeriksaan akses, dan rute API |
| `native-rs/kumideck/src/actions/` | Menjalankan aksi tombol |
| `native-rs/kumideck/src/data/` | Papan, perangkat, cadangan, dan pembersihan data |
| `native-rs/kumideck/src/app/` | Jendela, baki sistem, pintasan global, mulai otomatis |
| `public/js/inti/` | Dipakai desktop dan ponsel: ubin, ikon, label, API |
| `public/js/desktop/`, `public/js/remote/` | Tampilan desktop dan ponsel |
| `uji/` | Uji tampilan lewat Edge tanpa jendela |
| `android/` | Aplikasi KumiDeck Remote |

### Uji

```powershell
cd native-rs\kumideck
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build
cd ..\..
node uji\semua.mjs        # butuh Node 22+ dan Microsoft Edge
```

Uji memakai folder sementara, tidak menyentuh papanmu, dan tidak membuka port
ke jaringan. GitHub Actions menjalankan pemeriksaan yang sama setiap push.

## Lisensi

MIT, lihat [`LICENSE`](LICENSE).
