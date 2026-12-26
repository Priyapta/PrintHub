# Diagnosis baca-saja HP Smart Tank 580–590 pada Wi-Fi Direct

Status: masalah belum diperbaiki; pencetakan fisik belum diuji. Catatan ini
memisahkan discovery yang berhasil dari komunikasi IPP yang belum berhasil.
Identitas unik perangkat, SSID lengkap, UUID profil, dan alamat MAC tidak disimpan
dalam dokumen proyek.

## Izin dan metode

Maintainer mengizinkan probe sementara yang mengaktifkan profil Wi-Fi HP tersimpan,
menjalankan pembacaan discovery/atribut saja, kemudian memulihkan profil aktif
sebelumnya. Aktivasi dan pemulihan profil tidak mengubah konfigurasi printer.
Setiap sesi probe memverifikasi profil awal kembali aktif. Tidak ada Print-Job,
perubahan pengaturan/firmware printer, reset, instalasi paket, atau pengabaian TLS.

Script diagnostik lokal `/tmp/printhub-wifi-probe.py` membandingkan keluaran CLI,
resolusi, socket TCP, permintaan Get-Printer-Attributes independen dari Python,
dan ipptool terpasang dengan berkas test baca-saja yang ditulis untuk probe ini.
Script akhir mengembalikan exit code gagal bila capabilities belum berhasil;
ini alat diagnosis sementara, bukan dependency/runtime aplikasi. Avahi tools,
Python, OpenSSL/ipptool yang telah terpasang tidak ditambahkan ke manifest/build.
Tidak membaca source implementasi aplikasi/dependency lain.

## Hasil nyata yang diamati

- Discovery pada Wi-Fi HP berhasil berulang kali dan menemukan IPP serta IPPS
  pada hostname yang sama, port 631, resource path `/ipp/print`.
- Hostname berhasil diresolusi menjadi alamat IPv4 `192.168.223.1` dan IPv6
  link-local. Alamat IP berasal dari iklan DNS-SD yang dibaca, bukan ditebak.
- Route menuju IPv4 menggunakan interface Wi-Fi dengan alamat lokal subnet yang
  sesuai. Koneksi TCP ke port 631 berhasil sekitar 7–10 ms pada beberapa probe.
- `capabilities` lewat hostname dan IP langsung gagal: mula-mula TimedOut,
  kemudian Unavailable pada percobaan terakhir.
- Log sementara membuktikan resolusi selesai dan proses sudah masuk transport
  HTTP. Tidak ada header respons HTTP yang diterima oleh adapter pada timeout.
- HTTP GET ke root di port 631/80 memberi 301; GET ke resource IPP memberi 405.
  Ini bukan respons sukses IPP dan tidak diikuti redirect otomatis.
- Get-Printer-Attributes independen melalui Python juga timeout atau mendapat
  connection reset sebelum header respons; bukan hanya jalur parser Rust.
- Variasi diagnostik Content-Length/chunked, koneksi close, HTTP 1.0, IPP 2.0,
  authority/IP printer-uri, requesting-user-name anonim, Expect 100-continue,
  Accept dan bahasa belum menghasilkan pembacaan IPP sukses. HTTP 1.0 ditolak
  505. Semua operasi IPP pada probe adalah Get-Printer-Attributes, tanpa dokumen.
- ipptool terpasang dengan operasi baca-saja, versi 1.1, baik Content-Length
  maupun chunked, tidak selesai dalam batas subprocess 6 detik. Ini timeout
  proses tool, bukan bukti stage internal tertentu pada ipptool.
- Probe IPv6 dengan scope interface yang benar juga mendapat connection reset.
- TLS tersedia, tetapi verifikasi sertifikat dengan trust store default gagal.
  Verifikasi tetap aktif; tidak ada pengambilan atribut melalui TLS tak terverifikasi.
- Avahi daemon tidak berjalan. Itu membuat alat diagnostik Avahi gagal, tetapi
  bukan penjelasan timeout aplikasi: resolver mdns-sd aplikasi terbukti berhasil
  secara mandiri dan akses IP langsung juga gagal.

## Kesimpulan dan batas bukti

Kegagalan berlangsung sebelum pengiriman dokumen: belum ada dasar menyalahkan
PDF atau opsi cetak. Discovery, resolusi hostname, dan koneksi TCP terbukti bekerja;
permintaan IPP belum memperoleh respons yang dapat dipakai. Belum ditentukan
apakah penyebab akhirnya kondisi/pengaturan layanan printer atau masalah
interoperabilitas lain. Tidak mengklaim printer rusak, IPP dinonaktifkan, atau
bahwa seluruh implementasi PrintHub pasti benar.

Tidak ada fix protokol spekulatif yang dipertahankan. Instrumentasi sementara
berprefix DEBUG-printhub-mdns dan variabel PRINTHUB_DEBUG_MDNS sudah dihapus dari
crate. Tidak ada dependency, feature Cargo, lockfile atau lisensi yang diubah.

Seluruh pemeriksaan workspace setelah cleanup lulus lewat `sh ci/check.sh`:
format, check, Clippy dengan -D warnings, dan 39 tes. Hasil simulator tidak berarti
uji hardware atau masalah timeout ini selesai.

## Langkah berikutnya

Maintainer diminta mematikan/menyalakan printer dengan Power biasa, bukan factory
reset. Setelah printer siap, ulangi probe baca-saja yang sama pada Wi-Fi Direct.
Jika masih gagal, periksa status layanan/protokol dari antarmuka pengelolaan
printer dengan akses yang sah. Perubahan setting, firmware, trust certificate,
atau reset membutuhkan keputusan/izin maintainer terpisah. Tidak memulai cetakan
fisik untuk menguji metadata.

Referensi publik tambahan: [panduan Wi-Fi Direct HP](https://support.hp.com/gb-en/document/ish_1841315-1637332-16)
untuk troubleshooting/restart, manual API ipptool/ipptoolfile terpasang untuk
syntax operasi test, serta RFC 8010/8011 yang sudah menjadi referensi proyek.
Tidak mengambil sample implementasi, fixture eksternal, atau source printer lain.

## Tindak lanjut: disconnect berulang dan perpindahan Wi-Fi

Log NetworkManager dalam jendela 45 menit yang diperiksa menunjukkan transisi
keluar dari status activated dengan alasan new-activation atau user-requested.
Ini menunjukkan permintaan aktivasi/pergantian dari komputer pada kejadian yang
tercatat, termasuk script probe sementara dan connect/disconnect pengguna;
bukan bukti bahwa perangkat HP sendiri memutus semua kejadian tersebut. Peristiwa
di luar jendela ini atau gejala putus yang belum direproduksi tetap belum diketahui.
Tidak mengubah prioritas autoconnect, power saving, radio atau konfigurasi printer.

Perbaikan kecil pada sesi Wi-Fi: disconnect tanpa catatan sesi sekarang menjadi
hasil normal, exit code 0 dengan pesan koneksi tidak diubah. API engine menjadi
io::Result<bool> agar CLI tidak mengklaim pemulihan dilakukan pada kasus tanpa
sesi. Caller CLI diperbarui. Error lain, termasuk nmcli hilang saat sesi ada,
catatan cacat dan kegagalan restore tetap dikembalikan; catatan dipertahankan.
Pesan connect dan README memperjelas connect → pemeriksaan/cetak → disconnect.

Regresi di tests/wifi_session.rs ditulis dan dijalankan sebelum fix: gagal dengan
No such file or directory. Setelah fix, tes lulus dan memastikan disconnect
pertama tanpa sesi serta disconnect berulang tidak memanggil nmcli sama sekali.
Fixture sintetis mencatat panggilan nmcli; tidak ada perangkat nyata diakses oleh
tes. Pemeriksaan penuh sh ci/check.sh tetap lulus dengan 39 tes.

File perubahan tindak lanjut: printer-engine/src/wifi_session.rs,
printer-cli/src/main.rs, printer-cli/tests/wifi_session.rs,
printer-cli/tests/fixtures/nmcli-session, README.md, docs/ARCHITECTURE.md,
dan dokumen ini. Tidak ada dependency, fitur, lockfile atau lisensi berubah;
implementasi dan fixture memakai kode proyek/standard library tanpa referensi
implementasi eksternal baru. Perubahan ini memperbaiki pesan disconnect, bukan
mengklaim menyelesaikan timeout IPP. Langkah berikutnya tetap reproduksi baca-saja
setelah printer dinyalakan ulang dan koneksi Wi-Fi dipertahankan.

## Bukti baru dari pengujian maintainer

Maintainer kemudian menjalankan ipptool dengan Get-Printer-Attributes untuk
printer-name pada koneksi Wi-Fi Direct miliknya. Hasil yang dilaporkan PASS,
status successful-ok, respons 98 byte. Ini membuktikan operasi IPP dasar berhasil
pada saat pengujian tersebut; hasil timeout awal bukan kesimpulan tetap bahwa
layanan printer tidak berfungsi. Belum ada hasil PrintHub baru pada kondisi yang
sama setelah PASS ini. Agen tidak menyambung lagi ke Wi-Fi Direct sesuai batasan
terbaru maintainer.

Perbandingan tambahan hanya pada TCP loopback: ipptool terpasang dan PrintHub
sama-sama berhasil terhadap server sintetis proyek. Dengan sembilan atribut yang
sama, byte IPP keduanya sama selain request-id. Perbandingan ini memeriksa
interoperabilitas melalui interface executable, bukan membaca/menyalin source
implementasi. Capture hanya memakai alamat loopback dan data sintetis; tidak
dipakai sebagai fixture produk.

Perbedaan HTTP yang diamati mencakup Expect: 100-continue, casing/urutan header,
Date, User-Agent, dan Accept/Accept-Encoding. Header Expect bukan bukti tersendiri
penyebab timeout; tidak menambahkan patch berdasarkan perbedaan itu saja. RFC
8010 bagian 4 dan RFC 9110 bagian 10.1.1 dibaca untuk perilaku interim response.

Dua fixture diagnosis baca-saja di /tmp meminta satu atribut atau sembilan atribut
PrintHub melalui syntax publik ipptoolfile. Probe lokal dengan kedua client
berhasil dan assert menyamakan encoding IPP selain request-id. Fixture dan script
sementara tidak menjadi dependency aplikasi. Langkah berikutnya: maintainer
menjalankan fixture sembilan atribut dan capabilities PrintHub secara berurutan
pada koneksi yang sama, untuk memisahkan kondisi perangkat yang berubah, pilihan
atribut, dan perbedaan transport HTTP. Belum ada fix baru atau cetak fisik.

## Jalur alternatif melalui antrean IPP lokal yang sudah tersedia

Setelah tes satu-per-satu yang dijalankan maintainer, seluruh sepuluh kasus gagal,
termasuk printer-name yang sebelumnya PASS. Ini membatalkan kesimpulan bahwa
jumlah atribut saja sudah terbukti menjadi penyebab. Timeout IPP langsung belum
terselesaikan; jangan menambahkan pemecahan request berdasarkan dugaan tersebut.

Tanpa mengubah Wi-Fi, diperiksa antrean sistem yang sudah ada:
Smart_Tank_580-590, enabled/idle, backend hp dan path transport USB. Identitas unik
perangkat pada URI backend tidak dicatat. Program lp/lpstat serta CUPS/libcups
2.4.21 (paket Arch 2:2.4.21-1) sudah terpasang sebelum tugas ini.

Perintah baca-saja berikut selesai exit code 0:

    cargo run -- capabilities --uri 'ipp://localhost:631/printers/Smart_Tank_580-590' --timeout 5

Antrean melaporkan application/pdf dan image/jpeg, copies 1–9999, sides one-sided,
media iso_a4_210x297mm, dan mode monochrome/color. Ini kapabilitas antrean/driver
CUPS, bukan bukti HP menerima PDF native. Hasil tidak membuktikan cetak fisik.
Tidak ada Print-Job, perubahan antrean, instalasi driver, atau network activation
pada pemeriksaan ini.

IPP adapter PrintHub yang ada dapat memilih endpoint server IPP lokal tersebut
melalui --uri, sehingga tidak perlu membuat adapter CUPS baru untuk uji manual
ini. CUPS yang sudah dikonfigurasi pengguna meneruskan pekerjaan ke USB melalui
backend sistemnya. Ini penggunaan endpoint IPP alternatif secara eksplisit,
bukan implementasi discovery USB atau fallback otomatis Phase 9. Memerlukan
kabel USB, layanan CUPS, antrean dan backend/filter sistem yang berfungsi.
Integrasi otomatis, pemasangan driver, bundling, atau backend CUPS khusus tetap
memerlukan scope/dependency approval terpisah.

Tidak mengubah Cargo dependency/feature/lockfile atau menyalin implementasi CUPS,
HPLIP maupun driver. Metadata pacman CUPS/libcups menyatakan Apache-2.0 WITH
LLVM-exception AND BSD-3-Clause AND Zlib AND BSD-2-Clause untuk paket sistem itu.
Komponen backend/filter lain punya ketentuan tersendiri; tidak dibundel, diubah,
atau diberi assurance lisensi pada tugas ini. Lisensi paket sistem tidak berarti
seluruh pipeline sama lisensinya. Dokumentasi interface yang dibaca adalah
https://openprinting.github.io/cups/doc/man-lp.html; lp tidak dipanggil untuk cetak.

Langkah praktis berikutnya: maintainer dapat memilih mengirim satu dokumen uji
melalui endpoint lokal setelah memeriksa kertas/kabel, dengan opsi yang benar-benar
dilaporkan antrean. Agen belum mengirim cetakan. Jika keluaran menyatakan job
diterima, itu tetap bukan bukti cetak selesai. Penyelesaian jalur Wi-Fi Direct
harus dicatat terpisah dari keberhasilan antrean lokal.
