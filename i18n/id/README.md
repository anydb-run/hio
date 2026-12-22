# hio

Runtime asinkron per-core single-thread ber-memori rendah lintas platform, dirancang khusus untuk mesin penyimpanan dan transmisi jaringan multi-jalur.

Tiap core eksekusi menjalankan event loop dan pool memori privat secara independen, menghilangkan operasi atomik dan kontesi lock di jalur panas, serta secara otomatis mengembalikan memori fisik idle ke sistem operasi setelah lonjakan konkurensi tinggi mereda.

## Evaluasi Kinerja

11 perangkat fisik dikompilasi secara native, dibandingkan di perangkat yang sama dengan `tokio`, `smol`, `compio`, `monoio`, serta berbagai pustaka kanal, antrean, dan buffer byte, mencakup Linux (x86_64, aarch64), macOS, dan Windows, dengan total 103 skenario perbandingan. Rata-rata geometris rasio percepatan seluruh skenario adalah ×1.4 (lebih dari 1 berarti hio lebih cepat):

| Platform | Jumlah host | Rata-rata geometrik rasio percepatan |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Primitif sinkronisasi (×6.6), resolusi nama domain (×4.4), timer (×3.8), sinyal (×3), dan turunan tugas (×2.6) lebih unggul; kanal, jaringan, dan klien permintaan telah menyamai baseline (×1), hanya tabel slot (×0.7) yang masih tertinggal. Item perbaikan dicatat di [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Ringkasan kategorikal, perbandingan per skenario, dan rincian per mesin tersedia di [laporan pengujian](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Ciri Utama

- Penjadwalan single-core: header tugas penghitung bias 56 byte, ring siap tetap 2 KB dipasangkan dengan linked list overflow invasif, time wheel hierarkis berbasis bitmap 4 KB, memori resident single-core di bawah 64 KB, nol instruksi atomik di jalur panas.
- Reklaimasi elastis halaman fisik: tabel slot bitset dua lapis halaman mikro 4 KB dipadukan dengan `PagedGenSlab` tanpa diskriminan dan batas bawah generasi monoton untuk mencegah kesalahan kecocokan; kolam buffer selaras halaman lima tingkat secara otomatis mengembalikan memori fisik sesuai air naik-turun (sliding water level). Berkat modul `idle` pada `hio_tcp`, 20.000 koneksi TCP idle di Linux hanya menggunakan 15 byte heap per koneksi (total memori heap 311,2 KiB, lihat [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) dan [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Driver native lintas platform: Linux pada kernel modern (5.1+) menggunakan `io_uring` secara default dan tetap menyediakan offloading kernel, serta otomatis melakukan fallback ke `epoll` pada kernel lama atau container dengan akses terbatas. Backend dapat ditentukan melalui `RuntimeBuilder::backend` / `Backend` atau `HIO_LINUX_BACKEND`, dan backend aktual dapat dikueri melalui `Runtime::backend()`; macOS menyesuaikan kelas layanan untuk core performa dan efisiensi serta petunjuk jumlah byte pada peristiwa; Windows menggabungkan probe keepalive nol byte dengan ring I/O tanpa thread. Setiap platform dikemas secara terpisah untuk mengisolasi kompilasi.
- Penyetelan adaptif terhadap platform: saat build, sistem mendeteksi kondisi daya rendah, kuota CPU cgroup, dan node lokal NUMA, lalu otomatis beralih ke penantian berbasis interupsi, menghindari thread polling kernel, dan mengalokasikan ring queue di node lokal; thread pemblokiran diturunkan kelasnya sesuai platform (kelas layanan latar belakang di macOS, EcoQoS di Windows, dan pembatasan ke himpunan core efisiensi di Linux), serta dapat ditimpa menggunakan `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, dan `HIO_NO_NUMA_LOCAL`.
- Irisan ortogonal kemampuan: landasan jaringan, transmisi streaming, datagram, socket domain lokal, baca-tulis file, resolusi nama domain, transmisi terenkripsi, kompresi konten, dan permintaan hipertext terdekupling satu sama lain; aktivasi fitur sesuai kebutuhan, dan modul yang tidak diaktifkan tidak menimbulkan biaya kompilasi.
- Penyewaan kepemilikan murni: seluruh stack didasarkan pada model zero-copy penyewaan kepemilikan dan window terkelola, stream terenkripsi menggunakan enkripsi/dekripsi in-place tanpa buffer ganda dengan dukungan offload kernel, dan engine permintaan memakai kunci situs inline serta pemindaian vektor selebar kata.

## Struktur Paket Bertingkat

Workspace disusun berlapis mengikuti arah dependensi: kontrak, fondasi, dasar POSIX, backend, penjadwalan, domain & protokol, aplikasi, fasad, serta suite benchmark lintas runtime. Setiap lapis hanya bergantung pada lapis di bawahnya; anggotanya dapat dipublikasikan secara independen.

1. Lapisan kontrak: `hio_trait` (protokol dekomposisi buffer, topologi perangkat keras, wake-up lintas inti, dan trait driver ortogonal).
2. Lapisan fondasi: `hio_slab` (linked list intrusif dan tabel slot halaman mikro), `hio_buf` (dekomposisi pointer mentah, buffer slice nonatomik, pool memori lima tingkat, dan combinator stream umum), `hio_queue` (ring memori bersama lock-free lintas proses, tabel slot seqlock, dan sinkronisasi tunggu berbasis alamat).
3. Lapisan dasar POSIX: `hio_posix` (pembungkus POSIX yang digunakan bersama oleh backend Linux dan macOS), `hio_linux_sys` (primitif sistem yang digunakan bersama oleh dua event loop Linux), `hio_fsblock` (mesin berkas blocking yang menghasilkan penerusan driver berkas dengan `fs_driver_impl!`), `hio_reactor` (mesin readiness yang digunakan bersama oleh dua event loop POSIX, menghasilkan penerusan driver soket dengan `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!`, dan `uds_driver_impl!`).
4. Lapisan backend: `hio_uring` (terhubung langsung ke ring `io_uring` tanpa pembungkus, dengan waiter multi-shot yang menggunakan state machine `multishot` secara bersama), `hio_linux` (adaptasi otomatis `io_uring` dan `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, backend pengujian chaos deterministik sepenuhnya di memori `hio_mock`, serta backend bare-metal `hio_bare`. Driver soket dan berkas `hio_epoll` serta `hio_mac` dihasilkan oleh makro lapisan dasar; hanya event loop, handle publik, dan system call platform yang dipertahankan.
5. Lapisan penjadwalan: `hio_exec` (event loop inti tunggal dan pool pemblokiran yang dimulai secara lazy), `hio_sync` (primitif sinkronisasi inline di stack tanpa alokasi heap), `hio_mesh` (mesh kanal lintas inti dengan alokasi lazy sesuai kebutuhan), `hio_chan` (kanal lock-free blocking dan asinkron).
6. Lapisan domain dan protokol: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls`, dan `hio_req`, serta `hio_http_base` yang digunakan bersama klien dan server (tata bahasa field, Huffman, dan integer berprefiks yang dipakai bersama oleh HTTP/1.1, HTTP/2, dan HTTP/3), `hio_compress` (negosiasi `Accept-Encoding` RFC 9110, kontrak enkoding-dekoding tanpa `dyn`, dan implementasi Zstandard/Brotli/gzip), `hio_h2` (HPACK, enkoding-dekoding frame RFC 9113, dan gerbang broadcast generasi inti tunggal), serta `hio_http1` (pemindaian byte kontrol SIMD, tabel token RFC 9110, pemecahan baris field, jendela pra-baca, dan dekode chunked).
7. Lapisan aplikasi: `hio_srv` (sisi server HTTP/1.1, HTTP/2, dan HTTP/3), `hio_srv_mw` (middleware HTTP umum: IP klien yang tepercaya, CORS, batas ukuran badan permintaan, dan durasi permintaan), `hio_restart` (alih monitor tanpa interupsi dan penerusan eBPF), `hio_quic` (transmisi QUIC), `hio_quic_dcid` (tata letak ID koneksi tujuan QUIC, dibagikan antara stack user-space dan rute restart eBPF), `hio_h3` (HTTP/3 dan QPACK), `hio_cert` (cache sertifikat dinamis inti tunggal), dan `hio_cert_trait` (kontrak pemuatan sertifikat).

8. Lapisan fasad: `hio_macro` (makro prosedural tanpa dependensi, murni berbasis pustaka standar) dan fasad perakitan statis tingkat atas `hio` (nama paket dan nama pustaka keduanya `hio`; simbol penyetelan dan penyambungan internal ditutup dengan `#[doc(hidden)]`).
9. Suite evaluasi: `hio_bench` (benchmark performa lintas runtime) dan `hio_bench_mem` (pembuktian memori koneksi idle dengan proses terisolasi).

Kernel RPC, ekstraktor Cookie perangkat dan kode verifikasi, serta pengenerator kode nol makro dipecah ke repositori independen [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); runtime browser berada di `@i18n.site/icode`. Saat membangun kedua repositori dari sumber secara bersamaan, `hix` perlu di-clone ke direktori setingkat repo ini (`../hix`); saat hanya mengonsumsi crate yang telah dirilis, cukup bergantung pada runtime ini sesuai versi tanpa perlu clone sumber.

## Penggunaan dan Antarmuka

Pemecahan tugas dan evolusi arsitektur dapat dilihat di [issue](https://atomgit.com/anydb/hio/tree/main/issue). Paket fasad memiliki nama paket `hio` dan nama pustaka `hio`.

Facade secara default mengaktifkan `macro`, `epoll`, dan `uring`; contoh inti tunggal di bawah memerlukan fitur `req` (secara implisit membawa `tcp`, `dns`, `tls`, `fs`, serta kompresi `zstd`/`br`/`gzip` lengkap), sedangkan contoh multi-inti memerlukan `tcp`.

Saat `srv` atau `req` diaktifkan, facade secara default menerapkan kompresi beruntun tiga algoritma; untuk mempertahankan hanya satu algoritma, gunakan irisan `compress-zstd`, `compress-br`, atau `compress-gzip`; saat hanya memerlukan negosiasi dan kontrak (tanpa menautkan encoder/decoder apa pun), gunakan `compress`.

Facade juga mempublikasikan `hio::slab` (tabel slot umum), `hio::http` (tata bahasa format wire dan enkoding-dekoding), `hio::compress` (kontrak enkoding konten: `Encoding`, `Codec`, `CodecChain`, `DecodeLimit`, dan konfigurasi masing-masing algoritma), serta `hio::mock` (backend pengujian deterministik); implementasi protokol dan pengujian dapat langsung digunakan ulang tanpa perlu terhubung langsung ke paket lapisan bawah.

Contoh eksekusi single-core minimalis:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Buat klien dan kirimkan permintaan HTTPS, baca body respons lengkap
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Antarmuka praktis

Fasade `hio::tcp` menambahkan fungsi praktis berbasis inti saat ini, sehingga tidak perlu membuat `NetCore` secara manual:

```rust
#[hio::main]
async fn main() -> std::io::Result<()> {
    let listener = hio::tcp::listen("127.0.0.1:8080")?;
    let stream = hio::tcp::connect_host("example.com", 443).await?;
    // ...
    drop((listener, stream));
    Ok(())
}
```

- `listen` / `listen_reused`: mengikat alamat listen di inti runtime saat ini; yang kedua mengaktifkan reuse alamat.
- `connect`: mengkoneksikan ke alamat numerik.
- `connect_host` (memerlukan fitur `dns`): koneksi langsung untuk literal IP; nama domain diresolusi secara berselang-seling A/AAAA dan dilakukan balapan terstagger untuk setiap alamat, sehingga keluarga yang rusak atau alamat mati hanya menambah sebagian kecil dari satu RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: mengambil resolver dalam-thread untuk core saat ini.

Antarmuka praktis untuk sisi buffer dan file:

- `hio::buf::ReadRentExt::append(buf)`: membaca langsung ke sisa kapasitas `Vec` dan memperpanjang panjangnya; jika sisa kapasitas nol, mengembalikan `Ok(0)` tanpa alokasi perantara.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: tulis terarah diubah menjadi penerima bersama; backend mengonfirmasi berdasarkan offset eksplisit, sehingga beberapa tulis pada interval yang tidak saling berpotongan dapat berjalan simultan.

Contoh mendengarkan simetris multi-core (nol overhead antrean lintas-core):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Bind dan gunakan ulang alamat listen
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Terima melalui jendela terkelola, lalu tulis ulang apa adanya (`write` secara adaptif melakukan zero-copy berdasarkan ukuran muatan)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
