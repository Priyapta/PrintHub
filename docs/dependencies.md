# Dependensi PrintHub

Phase 2 menambahkan `mdns-sd = { version = "=0.23.1", default-features = false }`
ke `printer-engine`. Standard library tidak menyediakan discovery DNS-SD tingkat
layanan; pustaka dipakai melalui API publik, tanpa menyalin implementasi.
Persetujuan maintainer diberikan dalam percakapan setelah usulan
`PHASE_2_PROPOSAL.md`, dengan instruksi “yaa lakikan itu”.

CLI memakai `printer-core` dan `printer-engine` dari path workspace lokal;
engine memakai `printer-core`. Core tetap tanpa dependensi eksternal.
Semua crate internal versi 0.1.0; lisensi PrintHub belum ditetapkan.

Fitur default mdns-sd dimatikan: tidak ada runtime async, logging opsional, atau
serde yang diaktifkan oleh PrintHub. Thread internal mdns-sd diperlukan untuk
mengumpulkan event selama discovery; operasi CLI tetap sinkron. `log` tetap
menjadi paket transitif melalui paket lain. Tidak ada daemon Avahi/CUPS,
OpenSSL, atau library printer vendor yang ditambahkan. Binding libc/socket
memakai API sistem; native-linking dan paket distribusi tetap perlu ditinjau
untuk target rilis. Hanya Linux yang dibangun pada tahap ini.

## Paket registry yang dikunci

Tabel berdasarkan metadata versi crates.io yang ditinjau sebelum persetujuan.
Lockfile aktual telah dibandingkan dan sama dengan usulan. Windows/WASI dicatat
meskipun paket target tersebut tidak semuanya dikompilasi pada Linux.

| Paket | Versi | Status | Lisensi metadata | Sumber |
|---|---|---|---|---|
| `fastrand` | 2.5.0 | Transitive | `Apache-2.0 OR MIT` | [crates.io](https://crates.io/api/v1/crates/fastrand/2.5.0) |
| `flume` | 0.12.0 | Transitive | `Apache-2.0/MIT` | [crates.io](https://crates.io/api/v1/crates/flume/0.12.0) |
| `if-addrs` | 0.15.0 | Transitive | `MIT OR BSD-3-Clause` | [crates.io](https://crates.io/api/v1/crates/if-addrs/0.15.0) |
| `libc` | 0.2.192 | Transitive | `MIT OR Apache-2.0` | [crates.io](https://crates.io/api/v1/crates/libc/0.2.192) |
| `lock_api` | 0.4.14 | Transitive | `MIT OR Apache-2.0` | [crates.io](https://crates.io/api/v1/crates/lock_api/0.4.14) |
| `log` | 0.4.35 | Transitive | `MIT OR Apache-2.0` | [crates.io](https://crates.io/api/v1/crates/log/0.4.35) |
| `mdns-sd` | 0.23.1 | Direct (engine) | `Apache-2.0 OR MIT` | [crates.io](https://crates.io/api/v1/crates/mdns-sd/0.23.1) |
| `mio` | 1.2.6 | Transitive | `MIT` | [crates.io](https://crates.io/api/v1/crates/mio/1.2.6) |
| `scopeguard` | 1.2.0 | Transitive | `MIT OR Apache-2.0` | [crates.io](https://crates.io/api/v1/crates/scopeguard/1.2.0) |
| `socket-pktinfo` | 0.4.3 | Transitive | `MIT` | [crates.io](https://crates.io/api/v1/crates/socket-pktinfo/0.4.3) |
| `socket2` | 0.6.7 | Transitive | `MIT OR Apache-2.0` | [crates.io](https://crates.io/api/v1/crates/socket2/0.6.7) |
| `spin` | 0.9.9 | Transitive | `MIT` | [crates.io](https://crates.io/api/v1/crates/spin/0.9.9) |
| `wasi` | 0.11.1+wasi-snapshot-preview1 | Transitive | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | [crates.io](https://crates.io/api/v1/crates/wasi/0.11.1+wasi-snapshot-preview1) |
| `windows-link` | 0.2.1 | Transitive | `MIT OR Apache-2.0` | [crates.io](https://crates.io/api/v1/crates/windows-link/0.2.1) |
| `windows-sys` | 0.61.2 | Transitive | `MIT OR Apache-2.0` | [crates.io](https://crates.io/api/v1/crates/windows-sys/0.61.2) |

Status persetujuan tabel: disetujui untuk Phase 2 dengan fitur di atas.
Ekspresi legacy `Apache-2.0/MIT` pada flume ditulis sesuai metadata; file
LICENSE-MIT paket juga sudah dibaca untuk memastikan opsi MIT tersedia.

## Notices dan kewajiban

[THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) memuat teks MIT dan copyright
asli untuk seluruh 15 paket registry dalam lockfile. MIT dipilih pada paket
berlisensi alternatif yang menawarkannya. Teks hanya diambil dari berkas lisensi,
bukan source implementasi atau contoh paket. Distribusi harus menyertakan notices
dan teks lisensi yang diwajibkan; pilihan Apache-2.0/BSD yang berbeda memerlukan
pemenuhan ketentuan alternatif tersebut. Review kembali notices terhadap artefak
final sebelum rilis. Catatan ini bukan jaminan kepatuhan hukum.

Lisensi PrintHub tetap belum diputuskan; tidak ada file LICENSE proyek yang dibuat.
`Cargo.lock` disimpan untuk reproducible builds. Audit otomatis kerentanan dan
lisensi belum dijalankan: `cargo-audit`/`cargo-deny` tidak tersedia di lingkungan
ini dan tidak dipasang sebagai bagian fase ini.

## Tool sistem opsional: nmcli

Fitur tambahan `wifi list` memakai `nmcli` dari NetworkManager melalui subprocess,
setelah maintainer menyetujui usulan penggunaan tool terpasang dengan “ya boleh
itu”. Tidak ada crate, paket sistem, native library, atau fitur Cargo yang
ditambahkan. Cargo.lock dan lisensi PrintHub tidak berubah untuk fitur ini.

Versi terpasang yang diperiksa: NetworkManager/nmcli 1.58.1-3 pada Linux x86_64.
Metadata lokal `pacman -Qi networkmanager` mencatat `LGPL-2.1-or-later` dan
`GPL-2.0-or-later` untuk paket NetworkManager beserta komponen-komponennya.
Ini dependensi runtime eksternal opsional bagi `wifi list`; bukan dependensi
Cargo direct/transitive, bukan library yang ditautkan ke binary PrintHub, dan
executable tidak dibundel. Lisensi tiap artefak serta kewajiban source/notices
harus ditinjau bila distribusi kelak menyertakan NetworkManager atau nmcli;
persetujuan sesi ini hanya untuk memanggil tool sistem yang sudah tersedia.

Sumber perilaku/API: [manual resmi nmcli](https://networkmanager.dev/docs/api/latest/nmcli.html).
Tidak ada implementasi atau contoh program NetworkManager yang disalin.

Sesi connect/disconnect memakai executable nmcli yang sama sesuai permintaan
maintainer “implementasi”; tidak ada penambahan paket atau perubahan lockfile.

## Phase 3 — HTTP/IPPS sinkron

Maintainer menyetujui usulan Phase 3 dengan “ya boleh tambahkan”. Engine memakai
`ureq = { version = "=3.1.2", default-features = false, features = ["rustls"] }`
dari crates.io; mdns-sd tidak berubah. Standard library tidak menyediakan HTTP/TLS.
Fitur rustls memakai provider ring dan webpki-roots; gzip, JSON, cookies, native-tls,
dan runtime async tidak ditambahkan. Cargo.lock mencatat 34 paket baru.

Tabel berikut berasal dari metadata manifest paket registry hasil Cargo resolution,
bukan asumsi dari lisensi ureq. Sumber paket adalah crates.io. Semua versi target
Windows ikut dicatat walaupun pengujian hanya Linux.

| Paket | Versi | Status | Lisensi metadata | Sumber |
|---|---|---|---|---|
| `base64` | 0.22.1 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/base64/0.22.1) |
| `bytes` | 1.12.2 | Transitive/build/target | `MIT` | [metadata](https://crates.io/api/v1/crates/bytes/1.12.2) |
| `cc` | 1.15.0 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/cc/1.15.0) |
| `cfg-if` | 1.0.5 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/cfg-if/1.0.5) |
| `find-msvc-tools` | 0.1.18 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/find-msvc-tools/0.1.18) |
| `getrandom` | 0.2.17 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/getrandom/0.2.17) |
| `http` | 1.6.0 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/http/1.6.0) |
| `httparse` | 1.10.1 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/httparse/1.10.1) |
| `itoa` | 1.0.19 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/itoa/1.0.19) |
| `once_cell` | 1.21.4 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/once_cell/1.21.4) |
| `percent-encoding` | 2.3.2 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/percent-encoding/2.3.2) |
| `ring` | 0.17.14 | Transitive/build/target | `Apache-2.0 AND ISC` | [metadata](https://crates.io/api/v1/crates/ring/0.17.14) |
| `rustls` | 0.23.49 | Transitive/build/target | `Apache-2.0 OR ISC OR MIT` | [metadata](https://crates.io/api/v1/crates/rustls/0.23.49) |
| `rustls-pemfile` | 2.2.0 | Transitive/build/target | `Apache-2.0 OR ISC OR MIT` | [metadata](https://crates.io/api/v1/crates/rustls-pemfile/2.2.0) |
| `rustls-pki-types` | 1.16.0 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/rustls-pki-types/1.16.0) |
| `rustls-webpki` | 0.103.17 | Transitive/build/target | `ISC` | [metadata](https://crates.io/api/v1/crates/rustls-webpki/0.103.17) |
| `shlex` | 2.0.1 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/shlex/2.0.1) |
| `subtle` | 2.6.1 | Transitive/build/target | `BSD-3-Clause` | [metadata](https://crates.io/api/v1/crates/subtle/2.6.1) |
| `untrusted` | 0.9.0 | Transitive/build/target | `ISC` | [metadata](https://crates.io/api/v1/crates/untrusted/0.9.0) |
| `ureq` | 3.1.2 | Direct (engine) | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/ureq/3.1.2) |
| `ureq-proto` | 0.5.3 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/ureq-proto/0.5.3) |
| `utf-8` | 0.7.6 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/utf-8/0.7.6) |
| `webpki-roots` | 1.0.12 | Transitive/build/target | `CDLA-Permissive-2.0` | [metadata](https://crates.io/api/v1/crates/webpki-roots/1.0.12) |
| `windows-sys` | 0.52.0 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/windows-sys/0.52.0) |
| `windows-targets` | 0.52.6 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/windows-targets/0.52.6) |
| `windows_aarch64_gnullvm` | 0.52.6 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/windows_aarch64_gnullvm/0.52.6) |
| `windows_aarch64_msvc` | 0.52.6 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/windows_aarch64_msvc/0.52.6) |
| `windows_i686_gnu` | 0.52.6 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/windows_i686_gnu/0.52.6) |
| `windows_i686_gnullvm` | 0.52.6 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/windows_i686_gnullvm/0.52.6) |
| `windows_i686_msvc` | 0.52.6 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/windows_i686_msvc/0.52.6) |
| `windows_x86_64_gnu` | 0.52.6 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/windows_x86_64_gnu/0.52.6) |
| `windows_x86_64_gnullvm` | 0.52.6 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/windows_x86_64_gnullvm/0.52.6) |
| `windows_x86_64_msvc` | 0.52.6 | Transitive/build/target | `MIT OR Apache-2.0` | [metadata](https://crates.io/api/v1/crates/windows_x86_64_msvc/0.52.6) |
| `zeroize` | 1.9.2 | Transitive/build/target | `Apache-2.0 OR MIT` | [metadata](https://crates.io/api/v1/crates/zeroize/1.9.2) |

MIT dipilih bila tersedia; rustls-webpki dan untrusted menggunakan ISC, subtle
BSD-3-Clause, webpki-roots CDLA-Permissive-2.0. Ring memerlukan Apache-2.0 dan ISC,
serta teks lisensi komponen native/support yang disebut paketnya (termasuk MIT
dan BSD pada komponen tertentu). Lisensi gabungan ring bukan pilihan salah satu.
Teks lisensi paket yang dipilih, seluruh berkas lisensi ring (termasuk fiat dan
once_cell), copyright dan disclaimer dipertahankan dalam THIRD_PARTY_NOTICES.md.

Kewajiban distribusi: sertakan copyright, permission notice dan disclaimer
MIT/ISC; sertakan ketentuan BSD dan patuhi larangan endorsement; sertakan teks
Apache-2.0 serta attribution/NOTICE yang berlaku dan tandai modifikasi jika ada
(tidak ada modifikasi paket di sini). Sertakan teks CDLA-Permissive-2.0 bersama
data trust roots. Tidak ada copyleft atau kewajiban distribusi source yang
diidentifikasi dari teks ini; ini bukan jaminan kepatuhan hukum.

Ring mengompilasi kode native menggunakan build dependency cc/find-msvc-tools/
shlex dan system compiler/linker. Tidak ada OpenSSL atau library printer vendor
yang ditautkan. API TLS tetap milik dependency; PrintHub tidak menulis atau
mengubah kriptografi. Lisensi PrintHub tetap belum ditetapkan.

Metadata dan berkas lisensi paket terunduh diperiksa; tidak membaca source
implementasi atau menyalin contoh dependency. Audit otomatis cargo-deny dan
cargo-audit belum dijalankan karena tool tersebut tidak tersedia. Review
kerentanan dan kecocokan notices dengan artefak distribusi masih perlu sebelum
rilis. Versi ureq tetap sesuai usulan yang disetujui, bukan klaim versi terbaru.

## Phase 4 — penggunaan ulang dependency

Phase 4 tidak menambah/mengubah dependency, fitur Cargo, Cargo.lock, native library
atau binary runtime. ureq/rustls/mdns-sd yang disetujui tetap digunakan. Snapshot
dokumen, I/O file, dan chain reader memakai standard library. PDF fixture dan
respons simulator ditulis untuk proyek ini; tidak mengimpor asset atau source
implementasi dari luar. Referensi baru: RFC 8011 Print-Job/attribute fidelity, RFC
8010 document data, RFC 8118 MIME PDF, registrasi IANA image/jpeg, dan dokumentasi
API publik ureq SendBody::from_reader. Audit otomatis dan lisensi proyek tetap
berstatus seperti Phase 3; tidak ada jaminan legal yang ditambahkan.
