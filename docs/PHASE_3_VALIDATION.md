# Phase 3 — validasi komunikasi IPP

Implementasi membaca atribut printer melalui Get-Printer-Attributes saja.
Tidak ada akses printer nyata, perubahan jaringan, atau pekerjaan cetak dalam
validasi ini. Gate hardware Phase 3 masih pending.

## Hasil pemeriksaan

- `cargo fmt --all -- --check`: lulus.
- `cargo check --workspace`: lulus.
- `cargo clippy --workspace --all-targets -- -D warnings`: lulus.
- `cargo test --workspace`: lulus, 30 tes; nol tes ignored.
- `sh ci/check.sh`: menjalankan pemeriksaan yang sama dengan lockfile terkunci.

Catatan ini berlaku pada tree implementasi Phase 3 di lingkungan Linux proyek.
Uji Cargo memakai simulator TCP loopback dan fixture nmcli; tidak membutuhkan
printer atau mengirim multicast discovery. Tidak ada tool audit dipasang.

## Bukti dan cakupan

Engine tests menggunakan payload sintetis proyek untuk nama, make/model,
printer-state, format dokumen jamak, media, copies 1–12, sides jamak, keyword mode
warna baru, dan boolean color-supported. Atribut hilang/out-of-band tetap unknown;
state baru dipertahankan. Decoder diuji terhadap setiap prefix terpotong dari
respons lengkap, trailing bytes, versi/ID salah, IPP error, tipe/panjang/nilai
cacat, duplikasi, nama terlokalisasi, dan batas jumlah record.

Transport tests menguji header/content-type, status HTTP, redirect yang tidak
diikuti, encoding kompresi ditolak, batas body 1 MiB, timeout sebelum header dan
saat body baru terbaca sebagian. Request yang ditangkap adalah POST dengan
operasi IPP 0x000b, URI printer, dan requested-attributes tanpa dokumen. Tes TLS
mengirim alert fatal sintetis setelah ClientHello dan memeriksa tidak ada koneksi
ulang/plaintext. Tes kandidat mDNS memeriksa filter alamat, batas kandidat dan
deadline kedaluwarsa tanpa menjalankan daemon jaringan.

CLI tests menguji hasil info/capabilities, escaping karakter kontrol dari nama
perangkat, argumen salah, serta error izin yang tidak membocorkan body respons.

Probe IPPS tambahan dijalankan sekali pada loopback menggunakan server SSL
Python dan sertifikat self-signed sementara yang dibuat dengan executable
OpenSSL terpasang. Hasil: exit code CLI 1, stdout kosong, server menerima alert
`SSLV3_ALERT_CERTIFICATE_UNKNOWN` sebelum HTTP/IPP, dan tidak ada koneksi kedua.
Sertifikat/private key sementara dihapus bersama temporary directory. Python dan
OpenSSL bukan dependensi runtime aplikasi atau suite Cargo; probe ini tidak
menjadi tes otomatis. Handshake IPPS sukses terhadap CA tepercaya belum diuji.

## Batas dan pengujian berikutnya

Belum diuji: printer fisik, resolusi hostname mDNS live, beberapa kandidat koneksi
di jaringan nyata, IPPS dengan sertifikat tepercaya, dan interoperabilitas lintas
vendor. IPv6 link-local scoped, autentikasi printer, private CA tambahan, charset
selain UTF-8 dan koleksi IPP kompleks belum tersedia. Penolakan subset respons
bukan bukti printer tidak kompatibel secara umum. Tidak ada dukungan cetak.

Maintainer dapat memilih satu printer dan memberi izin uji baca-saja `info` serta
`capabilities` untuk menuntaskan gate hardware. Jangan mengirim halaman uji pada
fase ini. Phase 4 tetap pekerjaan terpisah dan belum dimulai.

## File yang ditambahkan atau diubah

- Engine: Cargo.toml, src/lib.rs, src/ipp.rs, src/ipp/codec.rs,
  src/ipp/resolve.rs, tests/ipp.rs dan tests/support/{mod.rs,fixtures.rs}.
- Core: src/model.rs (boolean color_supported opsional).
- CLI: src/main.rs, tests/cli.rs, tests/ipp.rs.
- Workspace/dokumentasi: Cargo.lock, README.md, THIRD_PARTY_NOTICES.md,
  docs/ARCHITECTURE.md, docs/IMPLEMENTATION_ROADMAP.md, docs/dependencies.md,
  docs/PHASE_3_PROPOSAL.md dan dokumen validasi ini.

## Dependensi dan provenance

ureq 3.1.2/rustls beserta graph transitif ditambahkan setelah persetujuan
maintainer. Cargo.lock diperbarui; versi, lisensi dan kewajiban dicatat dalam
[dependencies.md](dependencies.md) dan [notices](../THIRD_PARTY_NOTICES.md).
`cargo-audit` dan `cargo-deny` tidak tersedia; audit kerentanan/lisensi otomatis
belum dijalankan. Lisensi PrintHub belum ditetapkan.

Referensi yang dibaca hanya spesifikasi, metadata/teks lisensi, dan API publik;
tidak membaca source implementasi eksternal atau menyalin contoh program:

- [RFC 8010](https://www.rfc-editor.org/rfc/rfc8010.html) — encoding/transport.
- [RFC 8011](https://www.rfc-editor.org/rfc/rfc8011.html) — operasi/atribut.
- [ureq ConfigBuilder](https://docs.rs/ureq/3.1.2/ureq/config/struct.ConfigBuilder.html).
- [ureq Agent](https://docs.rs/ureq/3.1.2/ureq/struct.Agent.html).
- [ureq Resolver](https://docs.rs/ureq/3.1.2/ureq/unversioned/resolver/trait.Resolver.html),
  DefaultResolver, ResolvedSocketAddrs, ArrayVec, DefaultConnector, NextTimeout.
- [ureq Body](https://docs.rs/ureq/3.1.2/ureq/struct.Body.html) dan error variants.
- [mdns-sd ServiceDaemon](https://docs.rs/mdns-sd/0.23.1/mdns_sd/struct.ServiceDaemon.html)
  dan HostnameResolutionEvent.

Kode dan fixture baru ditulis untuk kebutuhan proyek dari perilaku tersebut;
catatan ini tidak memberikan jaminan hukum atas provenance atau lisensi.
