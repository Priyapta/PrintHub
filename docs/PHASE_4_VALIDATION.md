# Phase 4 — pengiriman dokumen langsung

Implementasi Phase 4 dilanjutkan setelah maintainer menyatakan Wi-Fi tersedia
serta meminta mengikuti urutan fase. Pernyataan tersebut bukan hasil uji cetak
oleh agen. Seluruh pengujian baru memakai simulator loopback; tidak ada printer
nyata dihubungi atau pekerjaan fisik dikirim. Gate hardware tetap pending.

## Perilaku yang tersedia

`printhub print FILE --uri URI` membaca snapshot file biasa maksimal 32 MiB,
mengenali envelope PDF/JPEG dari byte (bukan ekstensi), memeriksa kapabilitas lewat
Get-Printer-Attributes, memvalidasi opsi eksplisit, lalu mengirim satu Print-Job.
Opsi tersedia: copies, media, sides, color-mode, dan timeout 1–60 detik (default
30). URI harus eksplisit. Opsi tidak diisi memakai default perangkat. Operasi
print pada CLI adalah permintaan cetak; tidak ada daemon atau cetak otomatis.

Pengiriman menggunakan snapshot yang sama dengan yang divalidasi, melalui chain
reader header/dokumen tanpa salinan kedua. Request memakai document-format dan
ipp-attribute-fidelity=true. Respons sukses biasa membutuhkan job-id positif;
job-uri opsional divalidasi. Keluaran hanya menyatakan diterima, bukan selesai.
Error IPP valid menjadi PrintRejected dengan kode status. Error transport, body
cacat, job-id hilang/tidak valid, URI cacat, atau hasil opsi diabaikan/diganti
menjadi SubmissionUncertain; aplikasi tidak mengirim ulang. Klasifikasi ambigu
sengaja konservatif dan bisa terjadi walaupun koneksi gagal sebelum job diterima.

## Pemeriksaan dan hasil

`sh ci/check.sh` selesai dengan exit code 0, menjalankan:

- `cargo fmt --all -- --check`: lulus.
- `cargo check --workspace --locked`: lulus.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: lulus.
- `cargo test --workspace --locked`: lulus, **39 tes**, tanpa ignored/failure.

Selama pengerjaan juga dijalankan cargo check, clippy dan test seluruh workspace
langsung. Temuan lint chunks_exact/type complexity diperbaiki, bukan disenyapkan.
Pemeriksaan akhir memakai tree implementasi final. Tidak ada audit otomatis baru.

Tes baru mencakup:

- Core: batas ukuran termasuk tepat 32 MiB dan lebih besar, envelope PDF/JPEG,
  signature/truncation salah, Debug tanpa isi dokumen, validasi rentang copies,
  media/sides/color, default, atribut unknown, dan keyword cacat.
- Engine: simulator menangkap preflight kemudian tepat satu Print-Job; membandingkan
  MIME, URI, fidelity, copies, media, sides, color-mode, dan byte dokumen asli.
  Default opsi tidak dikirim sebagai job template; job-id/job-uri terikat endpoint.
- Engine: JPEG envelope dikirim hanya ketika MIME image/jpeg dilaporkan. Ini tes
  envelope dan transport, bukan bukti decoding JPEG/foto yang bisa dicetak.
- Engine: format/opsi tak didukung hanya menghasilkan preflight, tanpa dokumen;
  penolakan IPP 0x040a/0x040b/0x0411/0x0500 tidak dilaporkan sukses. Respons
  terpotong, HTTP gagal, ID hilang/nol, URI tidak valid, fidelity berubah, serta
  koneksi yang putus setelah menerima body tidak memicu retry atau sukses palsu.
- CLI: argumen salah/duplikat, URI wajib, timeout/copies/keyword invalid, file
  hilang, direktori, socket, file dengan ekstensi PDF tetapi isi salah, file besar,
  hasil diterima dan hasil ambigu, serta tidak membocorkan isi dokumen.
- Suite Phase 3 tetap lulus setelah transport/parser dipakai bersama: timeout
  sebelum header dan di tengah body, ukuran respons, TLS failure tanpa downgrade,
  redirect, content-type, charset, malformed attributes, dan discovery sintetis.

Fixture `tests/fixtures/one-page.pdf` ditulis untuk proyek ini, dengan objek PDF,
xref offset dan stream length yang dibangun/diperiksa secara lokal. File tidak
dikirim ke printer fisik. Respons dan server tes juga sintetis dan dibuat untuk
kebutuhan proyek, tanpa source atau fixture aplikasi lain.

## File yang ditambah/diubah

- Core: src/document.rs, src/lib.rs, src/model.rs, tests/domain.rs,
  tests/printing.rs.
- Engine: src/lib.rs, src/ipp.rs, src/ipp/codec.rs, tests/printing.rs,
  tests/support/print_server.rs. Validasi/penanganan error transport dan decoder
  Phase 3 dipertahankan pada helper bersama.
- CLI: src/print.rs, src/main.rs, tests/cli.rs, tests/printing.rs.
- Fixture asli: tests/fixtures/one-page.pdf.
- Dokumentasi: README.md, docs/ARCHITECTURE.md, docs/IMPLEMENTATION_ROADMAP.md,
  docs/dependencies.md, dan laporan ini.

Tidak ada perubahan Cargo.toml, fitur Cargo, Cargo.lock, notices pihak ketiga,
atau lisensi proyek pada Phase 4. PrinterBackend mendapat method print baru;
implementor backend harus mengimplementasikannya (FakeBackend lokal diperbarui).

## Batas dan pekerjaan berikutnya

Validasi isi PDF/JPEG hanya signature/version/end marker, bukan parser lengkap,
rendering, sanitasi atau jaminan dokumen akan diterima printer. PDF dengan fitur
yang tidak didukung perangkat masih dapat gagal. File lain, konversi ke PWG
Raster, USB, job polling/cancel dan autentikasi printer belum tersedia. Ketentuan
IPPS/root sertifikat dan subset URI dari Phase 3 tetap berlaku. Read file lokal
belum memiliki timeout filesystem terpisah; network timeout dimulai setelah read.

Belum diuji: mencetak pada HP maintainer atau perangkat fisik lain, kualitas cetak,
media/warna/duplex perangkat nyata, transport IPPS sukses dengan CA tepercaya,
dan beberapa kandidat alamat pada jaringan nyata. Tidak ada klaim kompatibilitas
vendor atau model. Langkah berikutnya adalah memilih satu dokumen uji, endpoint
dan opsi yang dilaporkan perangkat, lalu mendapatkan izin eksplisit untuk satu
cetakan fisik. Phase 5 (status/cancel job) belum dimulai.

## Referensi dan provenance

Tidak ada dependency baru; ureq/rustls/mdns-sd yang disetujui digunakan melalui
API publik. Lisensi proyek belum ditetapkan. cargo-deny/cargo-audit tetap belum
tersedia. Referensi yang dibaca (tanpa membaca atau menyalin implementasi/contoh
aplikasi eksternal):

- [RFC 8011 §4.2.1](https://www.rfc-editor.org/rfc/rfc8011.html#section-4.2.1):
  Print-Job, job template, job identity dan attribute fidelity.
- [RFC 8010](https://www.rfc-editor.org/rfc/rfc8010.html): grup atribut dan document data.
- [RFC 8118](https://www.rfc-editor.org/rfc/rfc8118.html): media type PDF.
- [IANA image/jpeg](https://www.iana.org/assignments/media-types/image/jpeg): MIME/signature.
- [ureq SendBody](https://docs.rs/ureq/3.1.2/ureq/struct.SendBody.html): from_reader.
- [ureq ConfigBuilder](https://docs.rs/ureq/3.1.2/ureq/config/struct.ConfigBuilder.html):
  timeout, proxy, redirect, status dan batas HTTP.

Ini catatan pengerjaan dan referensi yang diketahui, bukan jaminan legal atas
provenance atau kepatuhan lisensi.

Diagnosis hardware baca-saja setelah validasi implementasi dicatat terpisah di
[HP_WIFI_DIRECT_DIAGNOSTIC.md](HP_WIFI_DIRECT_DIAGNOSTIC.md). Discovery/resolusi
dan TCP berhasil pada Wi-Fi Direct, tetapi pembacaan IPP belum berhasil; ini tidak
menandai gate cetak fisik sebagai lulus.
