# Phase 2 — Hasil verifikasi

## Pemeriksaan lokal

- `sh ci/check.sh`: format, workspace check, Clippy `-D warnings`, dan 15 tes lulus.
- Engine: 6 tes sintetis untuk resolve, banyak alamat, duplicate/update,
  removal, alias, IPP/IPPS terpisah, metadata cacat, dan batas layanan.
- Core: 6 tes yang sudah ada tetap lulus.
- CLI: 1 tes parser dan 2 tes integrasi, termasuk URI manual tanpa jaringan.
- Paket registry pada Cargo.lock cocok persis dengan 15 paket yang disetujui.
- Teks lisensi MIT untuk 15 paket dicatat di THIRD_PARTY_NOTICES.md.

## Smoke test runtime

`cargo run --locked -- discover --uri ipp://printer.example/ipp/print`
berhasil dan menyatakan hanya validasi URI, bukan verifikasi koneksi.

Browse live berikut dijalankan terpisah dari tes CI, tanpa mengirim job:

```text
$ target/debug/printhub discover --timeout 2
Tidak ada printer IPP/IPPS yang ditemukan. Periksa jaringan atau gunakan --uri.
Hasil berasal dari iklan jaringan; koneksi dan kesiapan cetak belum diverifikasi.
```

Exit code: 0. Durasi terukur: 1.80 detik; pemeriksaan
batas 3,5 detik lulus (batas subprocess keselamatan 4 detik).
Tidak ada layanan printer ditemukan dari lingkungan pengujian. Belum ada
perangkat nyata teridentifikasi untuk menguji komunikasi IPP atau pencetakan.
Hasil kosong tidak membuktikan perangkat tidak kompatibel.

## Batas bukti

Tes sintetis menjalankan pemetaan dan akumulasi event layanan, bukan simulator
paket DNS lewat socket. Hilang/duplikasi layanan diuji secara deterministik;
packet loss, firewall, dan konektivitas printer nyata belum dapat dikonfirmasi.
Tes hardware, lintas platform, pengujian IPPS/TLS, dan cetak fisik belum dijalankan.
Audit otomatis dependensi/lisensi belum dijalankan karena alat tidak tersedia.
Tidak ada rilis, commit, atau push yang dilakukan.

## Tambahan wifi list setelah Phase 2

- `sh ci/check.sh`: format, check, Clippy, dan 16 tes lulus.
- Tes Wi-Fi memakai executable palsu, mencakup daftar SSID, hasil kosong,
  tool hilang/gagal, keluaran bukan UTF-8, dan karakter kontrol pada SSID.
- `cargo run --locked -- wifi list`: berhasil dengan nmcli 1.58.1-3;
  menampilkan beberapa access point, termasuk SSID yang menyerupai Wi-Fi printer.
  Nama jaringan nyata tidak disimpan dalam catatan pengujian ini.
- Status NetworkManager setelah perintah tetap menunjukkan antarmuka Wi-Fi
  terhubung pada koneksi yang sama. Tidak ada operasi connect/disconnect.
- Identitas printer, koneksi IPP, dual Wi-Fi, dan pencetakan belum diverifikasi.
