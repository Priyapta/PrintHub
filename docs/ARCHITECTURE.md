# PrintHub — Arsitektur

## Tujuan dan tahap awal

PrintHub ditujukan untuk aplikasi printer lokal lintas vendor. Platform awal
adalah Linux, dengan CLI dan komunikasi jaringan langsung melalui IPP/IPPS.
Dukungan perangkat ditentukan oleh kemampuan yang dilaporkan printer dan hasil
pengujian, bukan merek. GUI desktop Tauri direncanakan pada Phase 8.

Phase 0 menyediakan workspace dan bantuan CLI. Phase 1 menambahkan model domain
dan kontrak, dengan pengujian sintetis. Phase 2 menambahkan discovery jaringan
IPP/IPPS. Phase 3 menyediakan pembacaan atribut IPP. Phase 4 mengirim satu
dokumen langsung melalui Print-Job, tanpa penyimpanan spool aplikasi.
Phase 5 menambahkan snapshot status job dan permintaan pembatalan.

## Batas crate

| Crate | Tanggung jawab | Batas |
|---|---|---|
| `printer-core` | Model domain, validasi, typed error, kontrak backend | Tanpa I/O, UI, atau detail transport |
| `printer-engine` | Adapter discovery dan protokol | Mengimplementasikan kontrak core; tanpa keluaran CLI |
| `printer-cli` | Parsing argumen, keluaran, wiring adapter | Binary `printhub`; tanpa logika protokol |

Core memuat model dan kontrak; engine memuat `MdnsDiscovery` dan `IppBackend`. Dependensi internal
adalah engine menuju core, serta CLI menuju engine dan core.
Core tidak bergantung pada engine atau CLI. Antarmuka desktop nantinya memakai
core dan engine yang sama.

## Aturan implementasi berikutnya

- Mulai dengan Rust sinkron dan dependensi seminimal mungkin.
- Dependensi eksternal memerlukan persetujuan sesuai `../AGENTS.md`.
- Terapkan timeout terbatas, validasi URI dan respons, serta batas ukuran.
- IPPS harus memverifikasi TLS tanpa downgrade diam-diam.
- Bedakan pekerjaan diterima dan pencetakan selesai. Jangan mengulang
  pengiriman yang hasilnya ambigu secara otomatis.
- Jangan mencatat dokumen, kredensial, atau informasi perangkat yang tidak perlu.
- Gunakan fixture sintetis dan backend palsu. Akses perangkat mengikuti izin
  maintainer; cetak fisik memerlukan persetujuan eksplisit.

## Toolchain dan pemeriksaan

Gunakan Rust stable dengan dukungan edition 2024, Cargo, rustfmt, dan Clippy.
Fondasi diverifikasi memakai Rust/Cargo 1.100.1 pada Linux. Versi minimum Rust
belum ditetapkan atau diuji; tidak ada toolchain tambahan yang dipasang.

Jalankan `sh ci/check.sh` dari repository. Skrip berhenti saat pemeriksaan gagal
dan tidak membutuhkan printer. Integrasi layanan CI hosting belum dipilih.

Nama produk adalah PrintHub dan binary adalah `printhub`. Apache-2.0 masih usulan:
belum ada lisensi proyek yang ditetapkan atau file LICENSE.

Urutan pekerjaan ada di [roadmap](IMPLEMENTATION_ROADMAP.md).

## Kontrak domain Phase 1

- `Endpoint` menyimpan URI IPP/IPPS tervalidasi dan mempertahankan skema asli.
  Tidak ada resolusi DNS, koneksi, ataupun konversi URI pada core.
- `DeviceId` adalah identitas opaque dari adapter, bukan nama tampilan.
- `Capabilities` membedakan atribut tidak diketahui (`None`) dan daftar yang
  dilaporkan kosong (`Some(vec![])`). String keyword mempertahankan nilai yang
  belum dikenal; adapter bertanggung jawab memetakan respons.
- `PrinterStatus` dan `JobStatus` memiliki varian unknown. Pending bukan selesai.
- `PrintOptions` memakai default printer bila nilai `None`; validasi terhadap
  kemampuan perangkat dan dokumen akan ditambahkan di Phase 4.
- `JobIdentity` mengikat ID nonnol ke endpoint printer, dengan URI job opsional.
- `Timeout` hanya menerima durasi nonnol. Implementasi adapter wajib membatasi
  operasi sesuai nilai itu; core sendiri tidak menjalankan timer.
- `DiscoveryProvider::discover` mengembalikan daftar kosong bila tak ada printer.
  `PrinterBackend::inspect` hanya membaca informasi printer. Operasi pengiriman,
  status job, dan pembatalan ditambahkan saat fase yang membutuhkannya.

Validator endpoint sengaja menerima subset: hostname ASCII, IPv4, IPv6 dalam
kurung siku, port eksplisit 1–65535, dan path dengan percent-encoding valid.
Skema tidak peka huruf besar/kecil. Panjang dibatasi 1023 byte.
Query, fragment, kredensial di URI, IDN mentah, dan IPv6 zone ID belum didukung;
port eksplisit kosong juga ditolak. Ini batas implementasi, bukan klaim bahwa
semua bentuk tersebut dilarang standar. URI tidak dikanonisasi; adapter discovery
nantinya harus menangani deduplikasi. Persentase encoding tidak didekode core.

Referensi publik yang dibaca untuk desain (tanpa mengambil kode implementasi):

- [RFC 3510](https://www.rfc-editor.org/rfc/rfc3510), URI IPP.
- [RFC 7472](https://www.rfc-editor.org/rfc/rfc7472.html), URI IPPS.
- [RFC 8011](https://www.rfc-editor.org/rfc/rfc8011.html), model printer dan job.

Tes `crates/printer-core/tests/domain.rs` memakai URI sintetis dan backend palsu
yang ditulis untuk proyek ini. Tidak ada fixture dari aplikasi printer lain.

## Discovery Phase 2

`MdnsDiscovery` mengimplementasikan `DiscoveryProvider` memakai API publik
mdns-sd 0.23.1. Satu daemon menjalankan browse IPP dan IPPS bersamaan. CLI
memakai timeout default 5 detik, rentang 1–60 detik. Satu deadline mencakup dua
browse dan shutdown; hingga 200 ms (maksimum seperempat durasi) dicadangkan
untuk shutdown worker. Kegagalan daemon/kanal/shutdown dikembalikan sebagai error.
Polling kanal tiap maksimum 10 ms dan batch event dibatasi agar flood tidak
menunda deadline tanpa batas. Hasil dibatasi 1024 layanan.

Identitas layanan dibandingkan tanpa membedakan huruf ASCII besar/kecil.
Resolve ulang memperbarui entri, termasuk membuang entri lama bila metadata baru
cacat. Removal menghapus entri, lalu hasil dideduplikasi dan diurutkan berdasarkan
URI. IPP dan IPPS tetap terpisah. Ini daftar endpoint layanan, bukan klaim jumlah
perangkat fisik. Beberapa alamat terwakili oleh satu hostname yang diumumkan;
alamat harus tersedia dan setidaknya satu bukan unspecified/multicast. Alamat
belum disimpan sebagai kandidat koneksi pada core; engine Phase 3 perlu menangani
resolusi hostname lokal untuk koneksi, tanpa bergantung pada resolver sistem
secara diam-diam atau mengganti host IPPS yang diperlukan verifikasi sertifikat.

URI memakai hostname, port SRV, dan TXT `rp` yang dinyatakan layanan. Host dibuat
huruf kecil dan satu titik akhir DNS dibuang. Path yang tidak memiliki slash awal
diberi slash; path tidak ditebak bila `rp` kosong/hilang atau tidak valid UTF-8.
Subset validator core masih berlaku, termasuk penolakan path mentah dengan spasi
atau Unicode yang belum percent-encoded. TXT kapabilitas belum dianggap sebagai
hasil pemeriksaan IPP. Status dan kapabilitas tetap unknown.

CLI `discover --uri <URI>` hanya memvalidasi alamat manual dan tidak memulai
jaringan. CLI menampilkan nama dengan escaping karakter kontrol. Tidak ada
operasi tulis atau cetak pada fase ini. Tes default tidak mengakses jaringan;
uji browse live dicatat terpisah.

Referensi desain tambahan (tanpa mengambil implementasi atau contoh):

- [RFC 6762](https://www.rfc-editor.org/rfc/rfc6762.html), mDNS.
- [RFC 6763](https://www.rfc-editor.org/rfc/rfc6763.html), DNS-SD/SRV/TXT.
- [PWG IPP Everywhere 1.1](https://ftp.pwg.org/pub/pwg/candidates/cs-ippeve11-20200515-5100.14.pdf),
  iklan layanan IPP/IPPS dan resource path `rp`.
- [API mdns-sd](https://docs.rs/mdns-sd/0.23.1/mdns_sd/), signature dan perilaku
  daemon, event, serta resolved service.

## Daftar Wi-Fi (permintaan tambahan setelah Phase 2)

`printer-engine::list_wifi` memanggil executable `nmcli` terpasang melalui
`std::process::Command`, tanpa shell atau argumen jaringan dari pengguna. CLI
`printhub wifi list` menampilkan tabel `IN-USE,SSID,SIGNAL,SECURITY` dan melakukan
escaping karakter kontrol. Core tidak bergantung pada NetworkManager.

Pilihan `--rescan auto` meminta daftar segar sesuai kebijakan nmcli. Batas tunggu
operasi NetworkManager memakai `--wait 10`, tanpa watchdog proses tambahan.
Tidak ada perubahan koneksi, pengaturan radio, password, atau rute yang diminta.
Tidak ada penyimpanan daftar SSID. Batas keluaran 1 MiB diperiksa setelah proses
selesai; keluaran bukan UTF-8 atau status gagal menjadi error, bukan daftar kosong.
Stderr native tidak diteruskan; CLI memberi pesan tindakan berdasarkan kegagalan.

`nmcli` dipakai sebagai program sistem terpisah, tanpa vendoring/linking library.
Tes integrasi memakai fixture shell orisinal melalui PATH khusus subprocess,
tanpa mengganti PATH proses penguji atau mengakses hardware. Tes memeriksa daftar,
hasil kosong, tool hilang/gagal, UTF-8 cacat, dan SSID berisi karakter kontrol.
Referensi: [API perintah nmcli](https://networkmanager.dev/docs/api/latest/nmcli.html).

## Sesi Wi-Fi printer

Tambahan yang diminta maintainer: `wifi connect <SSID> --interface <interface>`
dan `wifi disconnect --interface <interface>`. Implementasi di
`printer-engine/src/wifi_session.rs`; CLI melakukan wiring dan pesan pengguna.
Tidak ada dependensi baru. API nmcli resmi yang telah ditinjau tetap digunakan.

Connect memvalidasi interface/SSID, mengunci operasi dengan file lock OS,
membaca UUID koneksi aktif, dan menulis session file mode 0600 dengan create_new.
Data dan direktori disinkronkan sebelum operasi jaringan. Catatan yang sudah
ada tidak ditimpa. nmcli --ask meminta kredensial secara interaktif tanpa argumen
password. Setelah berhasil, UUID aktif dan SSID tujuan diperiksa. Jika gagal,
profil UUID awal diaktifkan kembali dan catatan dihapus hanya setelah terverifikasi.
Disconnect mengaktifkan UUID awal, memeriksa UUID aktif, lalu menghapus catatan.
Jika catatan sesi tidak ada, disconnect berhasil tanpa memanggil nmcli dan tanpa
mengubah koneksi. API mengembalikan bool: true berarti pemulihan selesai, false
berarti tidak ada sesi yang perlu dipulihkan. CLI membedakan pesan kedua hasil.
Hanya NotFound saat membuka catatan yang menjadi hasil normal; tool nmcli hilang,
izin gagal, catatan cacat dan pemulihan gagal tetap error.
File lock dilepas otomatis ketika proses berakhir; file .lock kosong tetap ada.

NetworkManager memakai batas tunggu 10 detik untuk pembacaan dan 30 detik untuk
aktivasi. Waktu input password interaktif tidak dibatasi. Catatan tetap tersedia
setelah crash; tidak ada daemon pemulihan otomatis. Pengguna dapat menjalankan
ulang disconnect. Pemulihan membutuhkan jaringan awal yang tersedia dan izin NM.
SSID non-UTF-8, karakter kontrol, awalan '-', atau lebih dari 32 byte belum didukung.
Tes fixture subprocess mencakup sukses, penolakan sesi ganda, kegagalan connect,
kegagalan restore, retry, dan catatan cacat; tidak mengubah jaringan nyata.

## Komunikasi IPP Phase 3

`IppBackend` mengimplementasikan `PrinterBackend::inspect` secara sinkron. Engine
memisahkan HTTP/TLS (`ipp.rs`), resolusi lokal (`ipp/resolve.rs`), dan encoding serta
normalisasi (`ipp/codec.rs`). CLI menyediakan `info` dan `capabilities`, dengan
URI eksplisit dan timeout 1–60 detik (default 5). Core tetap tanpa dependency I/O.
`Capabilities::color_supported` menyimpan boolean terpisah dari `color_modes`;
boolean tidak dipakai untuk menebak daftar mode yang bisa dipilih.

Request IPP/1.1 berisi operasi Get-Printer-Attributes, charset UTF-8, natural
language en, URI printer asli, dan sembilan nama atribut yang diperlukan. ID
request 1 cukup karena satu agent/koneksi/operasi dibuat per inspect; tidak ada
multiplexing atau state job. Skema transport dipetakan ke HTTP/HTTPS dan default
port 631 tanpa mengubah URI printer dalam payload. Respons dibatasi 1 MiB,
header HTTP 16 KiB, dan hingga 4096 record/delimiter atribut (termasuk grup).

Satu deadline mencakup mDNS, shutdown daemon resolusi, DNS biasa, koneksi, TLS,
header, dan body. mDNS mencadangkan hingga 200 ms/seperempat waktu tersisa untuk
shutdown. Kandidat usable dibatasi 16, diurutkan dan dideduplikasi. IPv6 link-local
dilewati karena scope belum ditangani. Host non-local memakai DefaultResolver
ureq dengan timeout (dapat membuat worker resolusi DNS); `.local` tidak diam-diam
bergantung pada resolver sistem. URI asli tetap menyuplai host untuk TLS/SNI.

ureq 3.1.2 dengan rustls/ring menyediakan HTTP/TLS melalui API publik. Tidak ada
proxy lingkungan, redirect, decompression, autentikasi otomatis, downgrade, atau
pengecualian verifikasi sertifikat. Root sertifikat memakai webpki-roots, bukan
private CA sistem. Error TLS dapat muncul sebagai AccessDenied atau Unavailable
sesuai bentuk error transport; body respons tidak diteruskan ke log/CLI.

Decoder memeriksa versi, request ID, grup, panjang, cardinality, tipe atribut
terpilih, charset, UTF-8, rentang copies, boolean, status enum, dan end delimiter.
Grup unsupported-attributes diterima sebelum grup printer. Atribut tidak dikenal
secara semantik dilewati, keyword baru untuk atribut terpilih disimpan. Nilai
out-of-band atau atribut hilang tetap None. Koleksi kompleks, extended value tag,
charset non-UTF-8, respons versi selain 1.1, serta beberapa grup printer ditolak;
ini subset pembacaan atribut terpilih, bukan codec IPP umum.

Sumber desain: RFC 8010/8011 serta dokumentasi API publik ureq config, Agent,
Resolver, DefaultConnector dan Body; API mdns-sd resolve_hostname/shutdown.
Link dan hasil uji ada di PHASE_3_VALIDATION.md. Tidak mengambil implementasi atau
contoh aplikasi lain. Print-Job ditambahkan pada Phase 4 dan status/cancel pada
Phase 5 di bawah.

## Pengiriman langsung Phase 4

Core menambah `Document` (snapshot byte, MIME yang dideteksi, Debug hanya ukuran
dan MIME), batas 32 MiB, validasi syntax/kapabilitas pada `PrintOptions`, error
dokumen/format/opsi/penolakan/hasil ambigu, dan `PrinterBackend::print`. Trait
print mengembalikan `JobIdentity` bila printer menerima job dengan ID nonnol.
FakeBackend pada domain tests diperbarui untuk kontrak baru. Tidak ada I/O core.

CLI `print FILE --uri URI` memvalidasi argumen, menolak direktori/pipe/socket,
memeriksa ukuran, lalu membaca paling banyak 32 MiB + 1 byte sebelum validasi
Document. Metadata diperiksa sebelum dan setelah open; symlink menuju file biasa
boleh dipakai. Read file lokal belum memiliki deadline I/O terpisah; deadline
network dimulai setelah file termuat. Pembacaan file biasa pada filesystem yang
stall tetap dapat tertunda. Jangan mengubah path secara bersamaan saat operasi.

Deteksi format independen memakai signature `%PDF-` dengan versi 1.0–1.7/2.0 dan
end marker `%%EOF` (mengabaikan whitespace ekor), atau JPEG `FF D8 FF` dengan akhir
`FF D9`. Ini verifikasi envelope, bukan parser/rendering penuh atau jaminan
keamanan isi. Tidak ada media type override atau deteksi berdasarkan ekstensi.
Format aktual harus terdapat dalam document-format-supported. Copies eksplisit
harus dalam rentang terlapor dan integer IPP positif; media/sides/color-mode
berupa keyword valid yang terdapat dalam daftar terlapor. Nilai None memakai
default printer dan tidak dikirim sebagai job template.

IppBackend memeriksa atribut lebih dulu, memvalidasi pilihan, lalu membangun
Print-Job 0x0002 dengan document-format dan ipp-attribute-fidelity=true. Stream
request adalah chain header IPP dan snapshot dokumen melalui reader sekali pakai
dengan Content-Length eksplisit, sehingga tidak membuat salinan kedua dokumen.
Setiap operasi memakai agent/koneksi baru; tidak memakai pooled connection lama,
redirect, proxy, body replay, downgrade atau retry aplikasi. Transport HTTP/TLS
dan parser respons dipakai bersama inspect, dengan grup objek 4 (printer) atau
2 (job). Validasi respons, timeout dan limit Phase 3 tetap berlaku.

Satu deadline network mencakup preflight dan pengiriman job. Error sebelum
pengiriman dikembalikan spesifik. Sejak masuk transport Print-Job, error koneksi,
timeout, HTTP, respons cacat, ID hilang, URI cacat, atau hasil fidelity berubah
dikembalikan sebagai SubmissionUncertain secara konservatif; tidak mencoba ulang.
Respons IPP error yang valid 0x0400–0x05ff menjadi PrintRejected dengan status
code, tanpa body perangkat. Respons successful-ok harus menyertakan job-id integer
positif dan job-uri opsional tervalidasi. Successful ignored/conflicting attributes
tidak dilaporkan sebagai sukses biasa karena fidelity diminta; pengguna diminta
memeriksa printer sebelum mengirim ulang. Job-state tidak dipakai untuk mengklaim
selesai; polling/cancel tetap Phase 5.

Tidak ada dependency atau feature baru pada Phase 4; ureq/rustls yang disetujui
dipakai melalui API SendBody reader publik. Fixture PDF satu halaman dibuat
untuk proyek ini, bukan salinan dokumen aplikasi lain. JPEG sintetis di tes hanya
envelope untuk validasi MIME/transport, bukan bukti decoder JPEG atau cetak foto.

## Status dan pembatalan Phase 5

Core memakai `JobIdentity` dan `JobStatus` yang sudah ada, menambahkan `Job`
(identitas + status), serta kontrak `PrinterBackend::job_status` dan `cancel_job`.
Implementor backend termasuk FakeBackend tes mengikuti kontrak baru. Tidak ada
dependency atau I/O pada core. ID nonnol yang melebihi integer IPP positif
ditolak engine sebelum akses jaringan; CLI menerima ID 1–2147483647.

Get-Job-Attributes 0x0009 meminta hanya job-id, job-uri, job-state. Cancel-Job
0x0008 dan query memakai target printer-uri + job-id, tanpa mengikuti job-uri
respons. Job-id respons query wajib cocok; job-uri opsional tervalidasi. State
3–9 dipetakan ke pending, held, processing, stopped, canceled, aborted, completed.
State positif baru dipertahankan sebagai unknown; state hilang/out-of-band
tetap unknown, bukan completed. Tipe/cardinality cacat dan state nonpositif
ditolak. URI job tidak digunakan untuk koneksi atau membuktikan identitas host.

Setiap perintah melakukan satu request dengan deadline (default 5 detik pada
CLI, rentang 1–60), tanpa polling, background worker atau retry. Transport,
TLS, mDNS, limit respons, serta decoder bersama dari fase sebelumnya dipakai
kembali. Sukses Cancel-Job hanya berarti permintaan diterima; query berikutnya
bisa tetap processing. Respons cancel dapat berisi operation attributes saja.
Error transport/HTTP tak terklasifikasi atau respons cancel cacat dilaporkan
CancellationUncertain; pengguna perlu membaca status. Timeout cancel termasuk
hasil ambigu ini. Query timeout tetap TimedOut.

HTTP 401 dan IPP 0x0402 menjadi AuthenticationRequired, HTTP 403 dan IPP
0x0401/0x0403 menjadi AccessDenied. Pembedaan autentikasi juga berlaku untuk
inspect/preflight; Print-Job tetap mempertahankan kebijakan ambigu Phase 4.
Operasi job mengembalikan JobNotFound untuk 0x0406/0x0407, Unsupported untuk
0x0501, dan JobRejected dengan kode untuk error IPP lainnya. Tidak ada kredensial,
requesting-user-name, atau klaim identitas pemilik; printer yang mensyaratkannya
dapat menolak. Error tidak memuat body perangkat, dokumen, atau nama file.

Dasar perilaku: RFC 8011 §§4.3.3, 4.3.4, 5.3.7, 5.4.15 dan Appendix B;
encoding memakai subset RFC 8010 yang telah dipakai proyek. Implementasi dan tes
sintetis ditulis dari kebutuhan tersebut tanpa sumber implementasi eksternal.
Laporan pengujian dan batas hardware ada di PHASE_5_VALIDATION.md.
