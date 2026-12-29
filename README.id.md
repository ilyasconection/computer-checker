# Computer Checker

[English](README.md) · Bahasa Indonesia · [简体中文](README.zh-CN.md)

Memeriksa komputer bekas sebelum Anda membayarnya. Buka satu berkas dari flashdisk, lalu terlihat isi komputernya, kerusakan yang pernah terjadi, dan apakah komponennya kuat saat dipakai berat. Tidak perlu dipasang, tidak perlu internet, dan tidak mengirim apa pun ke mana pun.

| Pilih lama cek | Tunggu | Baca hasilnya |
|---|---|---|
| ![Layar awal dengan tiga pilihan lama cek](screenshots/start-id.png) | ![Pemeriksaan sedang berjalan](screenshots/running-id.png) | ![Hasil dengan satu masalah berat](screenshots/result-id.png) |

Komputer di gambar ini karangan.

## Unduh

Ambil berkas untuk sistem Anda di [Releases](https://github.com/ilyasconection/computer-checker/releases/latest).

| Sistem | Berkas | Keadaan |
|---|---|---|
| Windows, 64-bit | `Computer-Checker.exe` | sudah diuji di laptop Windows 11 dengan VGA NVIDIA |
| Linux, 64-bit, glibc 2.28 atau lebih baru | `Computer-Checker-Linux.tar.gz` | baru dijalankan di layar virtual, tanpa VGA sungguhan |
| macOS 11 atau lebih baru | belum ada | kodenya lolos kompilasi, tetapi aplikasinya belum pernah dirakit atau dijalankan di Mac |

`SHA256SUMS.txt` berisi sidik jari berkasnya. Di Windows, bandingkan dengan `Get-FileHash Computer-Checker.exe` di PowerShell; di Linux, jalankan `sha256sum -c SHA256SUMS.txt`.

### "Windows melindungi PC Anda"

Windows SmartScreen menampilkan ini karena aplikasinya tidak ditandatangani dengan sertifikat berbayar dan pengunduhnya masih sedikit. Kalau berkasnya dari halaman Releases di sini dan sidik jarinya cocok, pilih **Info selengkapnya**, lalu **Tetap jalankan**.

## Cara pakai

1. Salin berkasnya ke flashdisk. Di Linux, ekstrak dulu arsipnya.
2. Minta penjual menutup pekerjaannya dan memasang pengisi daya. Kipasnya akan berisik.
3. Buka aplikasinya di komputer yang mau dibeli, lalu pilih **Cek singkat** (5 menit), **Cek sedang** (15 menit), atau **Cek lengkap** (30 menit).
4. Kerjakan **Cek dengan mata**: layar, suara, port USB, label PSU, kondisi fisik, nota.
5. Baca hasilnya. Laporan tersimpan di sebelah aplikasinya: `.html` untuk dibaca, `.txt` berisi semua data untuk dikirim ke orang yang paham komputer.

Laporan memuat nama komputer dan komponennya. Hapus namanya sebelum laporan diunggah ke tempat umum.

## Yang diperiksa

| Bagian | Caranya |
|---|---|
| Prosesor, RAM, penyimpanan, VGA, monitor, motherboard | dibaca dari firmware dan sistemnya, bukan dari stiker atau iklan |
| BIOS | versi dan umurnya, mode UEFI atau Legacy, Secure Boot, versi TPM |
| Prosesor sampel pabrik, VGA palsu | nama prosesor; jumlah inti dan lebar jalur memori dibandingkan dengan tabel kartu NVIDIA asli |
| Kondisi SSD | keausan, jam nyala, data tertulis, dan galat, dari catatan kesehatan SSD itu sendiri |
| Kerusakan 90 hari terakhir | mati mendadak, layar biru, serta galat perangkat, SSD, dan VGA di catatan sistem |
| Lisensi Windows | sudah aktif atau belum, dan apakah lewat lisensi volume perusahaan (KMS) |
| RAM | mengisi RAM yang kosong dengan pola, membacanya lagi, lalu membaliknya |
| Prosesor | semua utas menghitung sesuatu yang jawabannya sudah diketahui; penurunan kecepatannya diukur |
| VGA dan memorinya | beban hitungan yang hasilnya diperiksa |
| PSU | prosesor dan VGA dibebani penuh bersamaan |

Yang belum diperiksa tidak pernah ditulis baik. Kalau komputernya mati di tengah uji, aplikasi memberitahukannya saat dibuka lagi.

## Beda tiap sistem

| | Windows | Linux | macOS |
|---|---|---|---|
| Uji beban | ya | ya | ya |
| Kondisi SSD | NVMe selalu, SATA sebagai administrator | sebagai root | hanya lolos atau gagal |
| Keping RAM | ya | sebagai root | bila macOS melaporkannya |
| Mode BIOS, Secure Boot, TPM | ya | ya | tidak |
| Mati mendadak, layar biru | ya | tidak | tidak |
| Galat prosesor, SSD, dan VGA di catatan sistem | ya | bila jurnalnya terbaca | tidak |
| Suhu dan daya VGA | NVIDIA | NVIDIA | tidak |

## Batasnya

- Hasil baik mengurangi risiko, bukan jaminan.
- Belum pernah dicoba: uji suara, mode administrator, komputer yang diaktifkan lewat KMS, dan Linux di komputer dengan VGA sungguhan. Pada uji di Windows, RAM kosong laptopnya terlalu sedikit, jadi uji RAM terlewati di sana.
- Suhu prosesor tidak dibaca. Untuk itu perlu driver, dan driver tidak pantas dipasang di komputer orang. Sebagai gantinya, aplikasi mengukur turunnya kecepatan saat dibebani.
- Password BIOS dan setelan lain di dalam BIOS tidak bisa dibaca. Nyalakan ulang komputernya, tekan Del atau F2, dan pastikan BIOS-nya terbuka tanpa password.
- Merek dan watt PSU tidak bisa dibaca perangkat lunak. Lihat labelnya.
- RAM yang sedang dipakai sistem tidak ikut diuji.
- "Aktif" bukan bukti lisensi Windows-nya resmi. Aplikasi hanya mengenali aktivasi volume (KMS), yang wajar di komputer kantor dan jarang di rumah.
- Pemeriksaan VGA palsu hanya mengenal kartu desktop NVIDIA GeForce seri RTX 30, 40, dan 50, itu pun belum semuanya. Kartu lain, termasuk VGA laptop, hanya diuji dengan beban.

## Merakit sendiri

Perlu [Rust](https://rustup.rs). Untuk merakit versi Windows di Linux, perlu juga mingw-w64 dan `rustup target add x86_64-pc-windows-gnu`.

```sh
cargo run --release        # rakit dan buka aplikasinya di komputer ini
cargo test                 # jalankan ujinya
bash rakit.sh windows      # dist/Computer Checker.exe
bash rakit.sh linux        # dist/Computer Checker Linux.tar.gz, untuk glibc 2.28 ke atas
bash rakit.sh mac          # hanya di Mac
```

Paket Linux ditautkan dengan Zig, yang diunduh `rakit.sh` ke lingkungan Python di `~/.cache/computer-checker`. Peta kodenya ada di [CONTRIBUTING.md](CONTRIBUTING.md) (bahasa Inggris).

## Lisensi

[MIT](LICENSE). Lisensi pustaka di dalam aplikasi ada di [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).
