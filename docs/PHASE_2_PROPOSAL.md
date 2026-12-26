# Phase 2 — Usulan discovery jaringan

Status: usulan disetujui maintainer dalam percakapan (“yaa lakikan itu”) dan
diterapkan pada Phase 2. Bagian di bawah menyimpan usulan awal; status aktual,
versi terkunci, dan notices ada di `dependencies.md`.

## Cakupan dan kriteria penerimaan

- `printer-engine` mengimplementasikan `DiscoveryProvider` untuk
  `_ipp._tcp.local.` dan `_ipps._tcp.local.`.
- Batas pencarian berlaku untuk keseluruhan operasi, bukan per layanan.
- Resolusi memakai host, port, resource path `rp`, dan alamat yang dilaporkan.
- Hasil diperbarui saat event duplikat/perubahan, dihapus saat layanan menghilang,
  dan diurutkan agar keluaran stabil. Beberapa alamat tidak menjadi beberapa
  printer identik. IPP dan IPPS tidak digabung dengan asumsi identitas yang lemah.
- Data discovery tetap petunjuk, bukan bukti printer menerima IPP atau siap cetak.
- Metadata cacat tidak menghasilkan URI yang tidak tervalidasi. Nilai dari jaringan
  disanitasi sebelum ditampilkan ke terminal. Resource path tidak ditebak.
- CLI: `printhub discover --timeout 5`, dengan timeout default 5 detik dan
  masukan positif yang dibatasi; hasil kosong normal bila tidak ada printer.
- Jalur manual: `printhub discover --uri ipp://printer.local/ipp/print`
  memvalidasi URI tanpa menjalankan discovery. Keluaran menyatakan bahwa koneksi
  belum diverifikasi. Pemeriksaan IPP sebenarnya tetap di Phase 3.
- Tes memakai event sintetis dan pengujian CLI. Tes wajib tidak memulai browse
  jaringan secara tidak sengaja; uji LAN nyata dicatat terpisah.

## Berkas yang akan berubah

- `crates/printer-engine/Cargo.toml`, `src/lib.rs`, modul discovery dan tesnya.
- `crates/printer-cli/Cargo.toml`, `src/main.rs`, dan tes CLI.
- `Cargo.lock`, `docs/dependencies.md`, arsitektur, roadmap, dan README.
- Core dipakai melalui kontrak yang sudah ada; penyesuaian hanya bila dibutuhkan
  untuk menjaga hasil discovery tervalidasi.

Tidak ada GUI, parsing IPP, pengiriman job, pengaturan printer, atau instalasi
daemon sistem dalam cakupan fase ini.

## Usulan dependensi

```toml
[dependencies]
printer-core = { path = "../printer-core" }
mdns-sd = { version = "=0.23.1", default-features = false }
```

Manifest ini baru usulan untuk `printer-engine`. CLI akan memakai dua crate
workspace lokal melalui path. Tidak ada paket CLI parser tambahan yang diusulkan.

Standard library tidak menyediakan DNS-SD/mDNS tingkat layanan. Mengimplementasikan
protokol DNS dan multicast lengkap sendiri memperluas cakupan serta beban validasi.
Paket dipakai melalui API publik; source implementasinya tidak diperiksa/disalin.
API tetap sinkron. Paket discovery memakai satu worker thread internal untuk
menerima event jaringan selama browse; ini alasan worker di fase tersebut,
bukan penambahan runtime async pada aplikasi.

Fitur `async`, `logging`, dan `serde` milik mdns-sd tidak diaktifkan. Paket transitif
`log` tetap masuk resolusi karena kebutuhan paket lain. Tidak ada Avahi/CUPS,
OpenSSL, atau pustaka vendor yang ditambahkan oleh usulan ini. Tetap ada binding
ke API sistem melalui libc/socket pada platform terkait; validasi build Linux
akan dilakukan setelah persetujuan.

## Pemeriksaan metadata lisensi

Usulan kunci versi diselesaikan pada direktori evaluasi di `/tmp` melalui
`cargo generate-lockfile`; belum dibangun atau dipasang sebagai dependensi
PrintHub. Tabel di bawah berasal dari API metadata versi crates.io, termasuk
paket target Windows/WASI yang mungkin tidak dikompilasi pada Linux. Metadata
bukan audit menyeluruh terhadap seluruh source atau jaminan hukum.

| Paket | Versi | Lisensi menurut metadata | Sumber |
|---|---|---|---|
| `fastrand` | 2.5.0 | `Apache-2.0 OR MIT` | [metadata](https://crates.io/api/v1/crates/fastrand/2.5.0) |
| `flume` | 0.12.0 | `Apache-2.0/MIT` | [metadata](https://crates.io/api/v1/crates/flume/0.12.0) |
| `if-addrs` | 0.15.0 | `MIT OR BSD-3-Clause` | [metadata](https://crates.io/api/v1/crates/if-addrs/0.15.0) |
| `libc` | 0.2.192 | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/libc/0.2.192) |
| `lock_api` | 0.4.14 | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/lock_api/0.4.14) |
| `log` | 0.4.35 | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/log/0.4.35) |
| `mdns-sd` | 0.23.1 | `Apache-2.0 OR MIT` | [metadata](https://crates.io/api/v1/crates/mdns-sd/0.23.1) |
| `mio` | 1.2.6 | `MIT` | [metadata](https://crates.io/api/v1/crates/mio/1.2.6) |
| `scopeguard` | 1.2.0 | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/scopeguard/1.2.0) |
| `socket-pktinfo` | 0.4.3 | `MIT` | [metadata](https://crates.io/api/v1/crates/socket-pktinfo/0.4.3) |
| `socket2` | 0.6.7 | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/socket2/0.6.7) |
| `spin` | 0.9.9 | `MIT` | [metadata](https://crates.io/api/v1/crates/spin/0.9.9) |
| `wasi` | 0.11.1+wasi-snapshot-preview1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | [metadata](https://crates.io/api/v1/crates/wasi/0.11.1+wasi-snapshot-preview1) |
| `windows-link` | 0.2.1 | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/windows-link/0.2.1) |
| `windows-sys` | 0.61.2 | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/windows-sys/0.61.2) |

Ekspresi legacy `Apache-2.0/MIT` pada flume dicatat persis seperti metadata;
paket menawarkan pilihan Apache-2.0/MIT. Untuk distribusi, usulan memakai opsi
MIT pada paket berlisensi alternatif yang menawarkannya dan MIT pada paket
MIT-only. Pilihan ini perlu dicatat dalam third-party notices beserta teks
lisensi dan copyright yang diwajibkan, tanpa mengubah lisensi paket asal.
Jika mengambil opsi Apache-2.0, sertakan lisensi dan NOTICE bila disediakan,
serta kewajiban lain yang berlaku. Tidak ada lisensi PrintHub yang ditetapkan
oleh usulan ini. Review notices distribusi dilakukan sebelum rilis.

Persetujuan yang diperlukan: menambahkan paket mdns-sd dan closure transitif
pada tabel, dengan fitur dan versi yang diusulkan. Jika resolusi atau lisensi
berubah material saat diterapkan, perubahan tersebut harus ditinjau kembali.

## Referensi publik

- [Metadata mdns-sd 0.23.1](https://crates.io/api/v1/crates/mdns-sd/0.23.1).
- [API publik mdns-sd](https://docs.rs/mdns-sd/0.23.1/mdns_sd/).
- [RFC 6762](https://www.rfc-editor.org/rfc/rfc6762): referensi untuk peninjauan mDNS.
- [RFC 6763](https://www.rfc-editor.org/rfc/rfc6763): referensi untuk peninjauan DNS-SD.

Dokumen RFC discovery dan API publik telah dibaca pada implementasi setelah persetujuan.
Tidak ada kode contoh dokumentasi atau fixture eksternal yang akan disalin.

## Risiko dan pemeriksaan tertunda

Firewall, isolasi klien Wi-Fi, dan printer yang tidak mengiklankan IPP dapat
menyebabkan hasil kosong; itu bukan bukti printer tidak kompatibel. Dukungan
URI IPv6 link-local dengan zone ID masih dibatasi validator core. Shutdown
worker harus tetap dibatasi dan kesalahan jaringan tidak boleh dilaporkan
sebagai hasil sukses kosong. Uji browse singkat sudah dijalankan; tidak ada printer ditemukan dari lingkungan
pengujian. Komunikasi IPP dan cetak fisik belum diuji.

Setelah implementasi: `sh ci/check.sh`, tinjau lockfile dan notices, lalu laporkan
hasil sintetis terpisah dari hasil perangkat nyata.
