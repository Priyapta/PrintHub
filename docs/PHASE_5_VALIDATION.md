# Phase 5 — Status dan pembatalan job

## Status pekerjaan

Dilanjutkan atas permintaan maintainer setelah pemeriksaan roadmap dan kode.
Implementasi sebelumnya mencapai Phase 4; catatan validasinya memuat 39 tes
lulus. Pengujian fisik fase sebelumnya tetap pending dan tidak ditandai lulus
oleh pekerjaan Phase 5. Lisensi proyek dan CI hosting juga masih belum dipilih.

Phase 5 menyediakan Get-Job-Attributes dan Cancel-Job melalui engine dan CLI:

```sh
printhub job status --uri <printer-uri> --id <job-id> [--timeout 5]
printhub job cancel --uri <printer-uri> --id <job-id> [--timeout 5]
```

Query satu kali mengembalikan Job (JobIdentity + JobStatus), memeriksa job-id
respons cocok, menampilkan URI job opsional, dan mempertahankan unknown bila
state tidak diketahui. Cancel sukses berarti diterima, bukan sudah berhenti.
Timeout, kegagalan HTTP tak terklasifikasi, respons cacat atau koneksi terputus
pada cancel menjadi CancellationUncertain tanpa retry. Izin, autentikasi,
riwayat hilang, operasi unsupported dan penolakan IPP diberi error eksplisit.
HTTP 401/IPP not-authenticated dibedakan dari access denied pada inspect juga.
Print-Job tetap memakai kebijakan SubmissionUncertain yang sudah ada.

## Validasi

`sh ci/check.sh` selesai dengan exit code 0:

- `cargo fmt --all -- --check`: lulus.
- `cargo check --workspace --locked`: lulus.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: lulus.
- `cargo test --workspace --locked`: lulus, **49 tes**, tanpa ignored/failure.

Check dan test workspace juga dijalankan langsung selama implementasi. Clippy
awal menemukan dua needless_borrow pada helper identitas job yang dipakai ulang;
referensi berlebih diperbaiki tanpa mengubah validasi atau menyenyapkan lint.

Sepuluh tes baru (6 engine job, 1 engine timeout, 3 CLI) memakai simulator dan
data sintetis asli proyek. FakeBackend core juga diperbarui dan diuji melalui
trait object. Cakupan:

- Print diterima lalu pending → processing → completed tanpa mencetak ulang.
- Held, stopped, canceled, aborted, enum baru, state absent/out-of-band.
- Cancel diterima lalu masih processing sebelum canceled; target tetap URI
  printer + ID walaupun JobIdentity mempunyai URI job dari host lain.
- Job ID/URI respons, request operasi, tipe, ID salah/hilang/nol, state cacat,
  URI invalid dan respons terpotong.
- Autentikasi HTTP/IPP, access denied, cancel tidak mungkin, riwayat hilang,
  unsupported dan kegagalan server IPP.
- Deadline query dan cancel; cancel dengan koneksi putus, HTTP gagal, body rusak
  menghasilkan ketidakpastian. Simulator memeriksa tidak ada koneksi retry.
- CLI end-to-end print/status/cancel/status; argumen wajib, rentang ID/timeout,
  opsi duplikat/tidak dikenal, help, exit 0/1/2, serta body privat tidak bocor.
- Seluruh tes fase sebelumnya termasuk SubmissionUncertain tanpa retry tetap
  lulus. Tidak ada logger baru atau pencatatan byte dokumen.

## File ditambah/diubah

- Core: src/lib.rs (error/trait), src/model.rs (Job), tests/domain.rs.
- Engine: src/ipp.rs, src/ipp/codec.rs, tests/ipp.rs; tests/jobs.rs ditambah.
- CLI: src/main.rs; src/job.rs dan tests/jobs.rs ditambah.
- README.md, docs/ARCHITECTURE.md, docs/IMPLEMENTATION_ROADMAP.md, laporan ini.

## Batas dan langkah berikutnya

Tidak ada printer nyata dihubungi atau job nyata dibatalkan/dikirim selama
pengerjaan. Status/cancel hardware, izin pemilik job, dan IPPS sukses dengan
sertifikat tepercaya belum diuji. Completed hanya laporan printer, bukan
verifikasi independen keluaran kertas. Riwayat job mungkin sudah dihapus oleh
printer; job tidak ditemukan tidak membuktikan selesai ataupun canceled.

Tidak menambah polling, penyimpanan job, autentikasi interaktif atau identitas
pengguna. Pembatalan mungkin ditolak perangkat yang memerlukannya. URI, charset,
TLS roots dan batas codec fase sebelumnya tetap berlaku. Hasil cancel ambigu
memerlukan query status sebelum tindakan ulang, bukan asumsi operasi gagal.

Langkah berikutnya: validasi hardware yang masih pending dengan izin eksplisit,
lalu Phase 6 (persiapan MVP, lisensi/dependency review, instalasi dan CI).
Tidak ada commit, push, release atau publikasi oleh pekerjaan ini.

## Dependensi dan referensi

Tidak ada package, feature Cargo, Cargo.lock atau notices pihak ketiga diubah.
Std dan dependency proyek yang sudah disetujui cukup. Tidak ada dependency baru
yang memerlukan persetujuan. Audit vulnerability/lisensi otomatis tidak dijalankan;
lisensi proyek belum ditetapkan. Tidak mengambil kode/fixture eksternal.

Spesifikasi publik yang dibaca untuk desain, tanpa kode implementasi:

- [RFC 8011 §4.3.3](https://www.rfc-editor.org/rfc/rfc8011.html#section-4.3.3): Cancel-Job dan penerimaan pembatalan.
- [RFC 8011 §4.3.4](https://www.rfc-editor.org/rfc/rfc8011.html#section-4.3.4): target dan atribut query.
- [RFC 8011 §5.3.7](https://www.rfc-editor.org/rfc/rfc8011.html#section-5.3.7): status job.
- [RFC 8011 §5.4.15](https://www.rfc-editor.org/rfc/rfc8011.html#section-5.4.15): kode operasi.
- [RFC 8011 Appendix B](https://www.rfc-editor.org/rfc/rfc8011.html#appendix-B): kode penolakan dan autentikasi.

Catatan ini mendokumentasikan referensi dan pekerjaan yang diketahui; bukan
jaminan legal provenance atau kepatuhan lisensi.
