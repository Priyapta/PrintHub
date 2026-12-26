# Usulan Phase 3 — komunikasi dan kapabilitas IPP

Status: dependensi disetujui maintainer dengan “ya boleh tambahkan”.
Implementasi dan hasil pemeriksaan tercatat di PHASE_3_VALIDATION.md.
Bagian di bawah mempertahankan usulan awal; graph aktual dan notices ada di
dependencies.md dan THIRD_PARTY_NOTICES.md.

## Cakupan

Implementasikan `PrinterBackend::inspect` melalui Get-Printer-Attributes saja.
Gunakan model core yang ada untuk nama, make/model, status, format dokumen,
media, rentang copies, sides, dan mode warna. Atribut tidak tersedia tetap
unknown; keyword baru dipertahankan. Tidak mengirim dokumen atau mengubah printer.

File yang direncanakan: adapter dan tes IPP baru dalam printer-engine, export
engine, wiring dan tes CLI untuk `info --uri` dan `capabilities --uri`, README,
arsitektur, roadmap, catatan validasi, dependencies, notices, serta manifest dan
lockfile. Kontrak core hanya diubah bila error yang ada tidak memadai.

## Permintaan dependensi

Usulan direct dependency engine dari crates.io:

`ureq = { version = "=3.1.2", default-features = false, features = ["rustls"] }`

Metadata versi tersebut menyatakan `MIT OR Apache-2.0`. Standard library dan
mdns-sd yang tersedia tidak menyediakan HTTP/TLS. ureq menyediakan transport
sinkron; tidak perlu runtime async atau library printer. Encoding dan decoding
subset IPP ditulis mandiri berdasarkan RFC, bukan source/contoh implementasi.
Fitur gzip, cookies, JSON, proxy SOCKS, dan native-tls tidak diminta.

Fitur rustls mengaktifkan rustls dengan provider ring, root sertifikat webpki,
serta tipe/parser sertifikat. Dependensi wajib juga mencakup ureq-proto, base64,
percent-encoding, utf-8, dan log. Ring membawa kompilasi kode native dan ketentuan
lisensi/notices tersendiri; ini tidak boleh dianggap seluruhnya berlisensi sama
dengan ureq. Tidak meminta penautan OpenSSL sistem.

Persetujuan yang diminta mencakup resolusi graph transitif untuk fitur ini.
Versi, lisensi, dan kewajiban tiap paket transitif belum diverifikasi lengkap.
Sesudah persetujuan, periksa metadata dan teks lisensi graph hasil resolusi,
catat versi tepat dan notices sebelum penggunaan. Hentikan paket yang ternyata
unknown, restricted, atau membutuhkan persetujuan terpisah. Pertahankan teks
lisensi, copyright, dan notices yang diwajibkan dalam distribusi. Tidak ada
perubahan lisensi PrintHub yang diminta.

## Desain dan penerimaan

- Satu deadline operasi mencakup resolusi, koneksi, dan pembacaan respons;
  batasi ukuran respons dan jumlah atribut sebelum alokasi yang tidak terbatas.
- Pertahankan host asli IPPS untuk SNI/verifikasi sertifikat. Jangan downgrade,
  menonaktifkan verifikasi, mengikuti redirect, atau memakai proxy lingkungan
  secara diam-diam. Integrasikan resolusi mDNS lokal melalui API publik yang
  tersedia, dengan alamat kandidat dan deadline eksplisit.
- Kirim atribut operasi wajib dan daftar atribut yang diperlukan. Validasi
  HTTP status, media type, versi IPP, request ID, status IPP, panjang, delimiter,
  tipe nilai, dan nilai jamak. Tangani authentication/access refusal sebagai
  error tanpa mencetak body respons atau informasi rahasia.
- Tes simulator loopback independen: permintaan sesuai spesifikasi, pemetaan
  lengkap, atribut hilang/unknown, status gagal, respons cacat/terpotong/terlalu
  besar, timeout, redirect, dan penolakan sertifikat tidak tepercaya.
- Tes CLI mencakup argumen invalid dan escaping keluaran perangkat.
- Jalankan fmt, check, clippy dengan -D warnings, dan test seluruh workspace.
  Catat uji hardware terpisah sebagai pending sampai perangkat dan izin tersedia.

## Referensi yang dibaca

- https://www.rfc-editor.org/rfc/rfc8010.html — encoding dan transport IPP.
- https://www.rfc-editor.org/rfc/rfc8011.html — operasi dan model atribut.
- https://crates.io/api/v1/crates/ureq/3.1.2 — versi, fitur, lisensi metadata.
- https://crates.io/api/v1/crates/ureq/3.1.2/dependencies — dependency requirements.

Tidak ada source implementasi eksternal yang dibaca atau disalin. Dokumentasi
API transport dan resolusi masih harus ditinjau sebelum implementasi. Belum ada
paket ditambahkan, lockfile diubah, atau akses printer dilakukan.
