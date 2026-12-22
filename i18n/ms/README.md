# hio

Masa jalan tak segerak rentas platform dengan satu utas bagi setiap teras dan penggunaan memori rendah, direka khusus untuk enjin storan serta penghantaran rangkaian berbilang laluan.

Setiap teras pelaksanaan menjalankan gelung peristiwa dan kolam memori peribadi secara bebas, menghapuskan operasi atom dan pertikaian kunci pada laluan panas, serta mengembalikan memori fizikal yang terbiar kepada sistem pengendalian secara automatik selepas puncak gelombang keserempakan tinggi reda.

## Penilaian Prestasi

Kompilan natif pada 11 mesin sebenar, diperbandingkan dengan `tokio`, `smol`, `compio`, `monoio` serta pelbagai pustaka saluran, barisan, dan penimbal byte pada mesin yang sama, merangkumi Linux (x86_64, aarch64), macOS dan Windows, dengan jumlah 103 senario yang boleh diperbandingkan. Nispet pecutan purata geometri semua senario ialah ×1.4 (nilai melebihi 1 bermakna hio lebih laju):

| Platform | Bilangan hos | Purata geometri nisbah pecutan |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Primitive penyegerakan (×6.6), penyelesaian nama domsin (×4.4), pemasa (×3.8), isyarat (×3) dan penjadian tugas (×2.6) mendahului; saluran, rangkaian dan klien permintaan telah menyamai garis asas (×1); hanya jadual slot (×0.7) masih ketinggalan. Item penambahbaikan direkodkan dalam [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Ringkasan mengikut kategori, perbandingan setiap senario dan butiran mengikut mesin tersedia dalam [laporan penilaian](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Ciri Teras

- Penjaduan teras tunggal: kepala tugasan kiraan bias 56 bait, cincin sedia tetap 2 KB digandingkan dengan senarai pincang invasi, roda masa berstrata petikan bit 4 KB, memori sentiasa ada teras tunggal kurang 64 KB, dan laluan panas sifar arahan atom.
- Pulih balik elastik halaman fizikal: jadual slot bitmap dua lapisan halaman mikro 4 KB dan `PagedGenSlab` tanpa diskriminator, digabungkan dengan batas bawah generasi monotonik untuk mengelak padanan palsu, dan kolam penimbal selari halaman lima tahap memulihkan memori fizikal secara automatik mengikut paras tinggi susur; bersama modul `idle` bagi `hio_tcp`, 20,000 sambungan TCP menganggur di Linux hanya menggunakan 15 bait heap per sambungan (311.2 KiB jumlah memori heap, lihat [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) dan [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Pemacu platform penuh asli: Linux menggunakan `io_uring` secara lalai dalam teras moden (5.1+) dan mengekalkan offload teras, automatik turun ke `epoll` pada teras lama atau kontena terhad, boleh ditentukan melalui `RuntimeBuilder::backend` / `Backend` atau `HIO_LINUX_BACKEND`, dan backend sebenar boleh dipersoalkan melalui `Runtime::backend()`; macOS disesuaikan dengan tahap perkhimatan teras besar/kecil dan petuanan bait peristiwa; Windows mengintegrasikan pengekalan hayat sifar-bait dan gelung I/O tanpa benang. Setiap platform dibungkus secara berasingan dengan penterjemahan terasing.
- Penalaan adaptif platform: semasa pembinaan, mengesan mod kuasa rendah, kuota CPU cgroup dan nod NUMA setempat, secara automatik bertukar kepada menunggu interupsi, mengelakkan benang pengurnaian teras dan mengagihkan gelung kuar pada nod setempat; benang penyekatan diturunkan mengikut platform (tahap perkhimatan latar belakang macOS, EcoQoS Windows, Linux dihadkan kepada set teras kecekapan tenaga), boleh dicacah menggunakan `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- Potongan keupayaan ortogonal: asas rangkaian, penghantaran aliran, datagram, soket domain tempatan, baca/tulis fail, penyelesaian nama domsin, penghantaran terenkripsi, mampatan kandungan dan permintaan hiperteks saling terbebas; ciri dibuka mengikut keperluan, modul yang tidak diaktifkan tiada kos kompaun.
- Peminjaman pemilikan tulen: keseluruhan tindanan berdasarkan model sifar salinan bagi peminjaman pemilikan dan tetingkap terurus; aliran tersulit menggunakan penyulitan dan penyahsulitan di tempat tanpa penimbalan berganda serta menyokong penyahmuatan kernel, manakala enjin permintaan menggunakan kunci tapak sebaris dan imbasan vektor selebar kata.

## Struktur Pakej Berlapis

Ruang kerja disusun mengikut lapisan berdasarkan arah kebergantungan: kontrak, tapak asas, asas POSIX, bahagian belakang, penjadualan, domain dan protokol, aplikasi, serta muka depan; terdapat juga kit penilaian rentas masa jalanan. Setiap lapisan hanya bergantung pada lapisan di bawahnya, dan ahlinya boleh dikeluarkan secara bebas.

1. Lapisan kontrak: `hio_trait` (protokol penguraian penimbal, topologi perkakasan, pembangkitan merentas teras dan ciri pemacu ortogonal).
2. Lapisan asas: `hio_slab` (senarai tercampur dan jadual slot mikro-halaman), `hio_buf` (penguraian penuding mentah, penimbal hirisan bukan-atomik, kolam memori lima gred dan penggabung aliran am), `hio_queue` (gelung memori kongsi bebas kunci merentas proses, jadual slot kunci jujukan dan penyegerakan menunggu alamat).
3. Lapisan asas POSIX: `hio_posix` (pembungkus POSIX yang dikongsi oleh backend Linux dan macOS), `hio_linux_sys` (primitif sistem yang dikongsi oleh dua gelung peristiwa Linux), `hio_fsblock` (enjin fail yang menyekat, menjana penerusan pemacu fail menggunakan `fs_driver_impl!`), `hio_reactor` (enjin kesediaan yang dikongsi oleh dua gelung peristiwa POSIX, menjana penerusan pemacu soket menggunakan `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` dan `uds_driver_impl!`).
4. Lapisan backend: `hio_uring` (menyambung terus ke ring `io_uring` tanpa sebarang pembungkus, dengan penunggu multi-shot berkongsi mesin keadaan `multishot`), `hio_linux` (penyesuaian automatik antara `io_uring` dan `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, backend ujian kekacauan deterministik sepenuhnya dalam memori `hio_mock` dan backend bare metal `hio_bare`. Pemacu soket dan fail bagi `hio_epoll` serta `hio_mac` dijana oleh makro lapisan asas; hanya gelung peristiwa, handle awam dan panggilan sistem platform dikekalkan.
5. Lapisan penjadualan: `hio_exec` (gelung peristiwa teras-tunggal dan kolam penyekat permulaan lambat), `hio_sync` (primif penyegerakan dalam-dalam stak sifar alokasi timbunan), `hio_mesh` (jejaring saluran merentas teras alokasi lambat mengikut keperluan), `hio_chan` (saluran penyekat dan asinkron bebas kunci).
6. Lapisan domain dan protokol: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` dan `hio_req`, serta `hio_http_base` yang dikongsi antara klien dan pelayan (tatabahasa medan, Huffman dan integer awalan yang dikongsi oleh HTTP/1.1, HTTP/2 dan HTTP/3), `hio_compress` (rundingan RFC 9110 `Accept-Encoding`, kontrak pengkodan/penyekodan `dyn` sifar dan realisasi Zstandard/Brotli/gzip), `hio_h2` (HPACK, pengkodan/penyekodan bingkai RFC 9113 dan pintu siaran generasi teras tunggal) dan `hio_http1` (pindai bait kawalan SIMD, tabel token RFC 9110, pemisahan baris medan, tetingkap baca awal dan penyekodan chunked).
7. Lapisan aplikasi: `hio_srv` (pelayan HTTP/1.1, HTTP/2 dan HTTP/3), `hio_srv_mw` (perantara HTTP am: IP klien dipercayai, CORS, had saiz badan permintaan dan masa permintaan), `hio_restart` (serah terima pendengaran tanpa gangguan dan pembahagian trafik eBPF), `hio_quic` (pengangkutan QUIC), `hio_quic_dcid` (susun atur ID sambungan tujuan QUIC, dikongsi antara teras ruang pengguna dan laluan eBPF restart), `hio_h3` (HTTP/3 dan QPACK), `hio_cert` (kalan sijil dinamik teras tunggal) dan `hio_cert_trait` (kontrak pemuatan sijil).

8. Lapisan muka depan: `hio_macro` (makro prosedur tanpa kebergantungan yang menggunakan pustaka standard semata-mata) dan muka depan pemasangan statik peringkat atasan `hio` (nama pakej dan nama pustaka kedua-duanya `hio`; penalaan dalaman dan simbol pendawaian ditutup dengan `#[doc(hidden)]`).
9. Suite evaluasi: `hio_bench` (benchmark prestasi rentang runtime) dan `hio_bench_mem` (bukti memori sambungan kosong dalam proses terasing).

Teras RPC, kuki peranti dan ekstraktor kod pengesahan, serta penjana kod tanpa makro dipecahkan ke dalam repo berdiri [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); runtime pelayar terletak di `@i18n.site/icode`. Apabila membina kedua-dua repo dari kod sumber secara serentak, `hix` perlu dikeluarkan ke dalam direktori sebaris dengan repo ini (`../hix`); apabila hanya menggunakan crate yang telah diterbitkan, bergantung pada runtime ini mengikut versi sahaja tanpa perlu mengeluarkan kod sumber.

## Penggunaan dan Antara Muka

Pembahagian tugas dan evolusi seni bina, sila rujuk [issue](https://atomgit.com/anydb/hio/tree/main/issue). Nama pakej MenMianBao ialah `hio`, dan nama perpustakaan ialah `hio`.

Façade mengaktifkan `macro`, `epoll` dan `uring` secara lalai; contoh teras tunggal di bawah memerlukan pemicatan ciri `req` (yang membawa secara implisit `tcp`, `dns`, `tls`, `fs` dan mampatan lengkap `zstd`/`br`/`gzip`), manakala contoh pelbagai teras memerlukan pemicatan `tcp`.

Apabila `srv` atau `req` diaktifkan, façade mengaktifkan mampatan tiga algoritma berantai secara lalai; untuk mengekalkan satu algoritma sahaja, gunakan potongan `compress-zstd`, `compress-br` atau `compress-gzip`; jika hanya memerlukan rundingan dan kontrak (tanpa memautkan mana-mana pengkod/penyekod), gunakan `compress`.

Façade turut mendedahkan `hio::slab` jadual slot am, `hio::http` tatabahasa format wayar dan pengkodan/penyekodan, `hio::compress` kontrak pengkodan kandungan (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` dan konfigurasi setiap algoritma), serta `hio::mock` backend ujian tertentu; realisasi protokol dan ujian boleh digunakan semula secara langsung tanpa perlu menyambung terus ke pakej lapisan bawah.

Contoh pelaksanaan teras tunggal yang paling ringkas:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Cipta klien dan hantar permintaan HTTPS, baca keseluruhan badan respons
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Antara muka mudah

Fasad `hio::tcp` menambah fungsi senang berasaskan teras semasa, elak perlu cipta `NetCore` secara manual:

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

- `listen` / `listen_reused`: ikat alamat pendengaran pada teras masa larian semasa, yang terakhir mengaktifkan penggunaan semula alamat.
- `connect`: sambung alamat numerik.
- `connect_host` (memerlukan ciri `dns`): sambungan terus kepada literal IP; nama domain diselesaikan secara berselang-seli untuk A/AAAA dan perlumbaan berjarak masa dijalankan untuk setiap alamat, manakala alamat yang rosak atau mati hanya kehilangan sebahagian kecil daripada satu RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: memperoleh penyelesai dalam bebenang untuk teras semasa.

Antara muka mudah untuk penimbal dan sisi fail:

- `hio::buf::ReadRentExt::append(buf)`: baca terus ke kapasiti baki `Vec` dan kembangkan panjang, kembali `Ok(0)` apabila kapasiti baki sifar, tanpa alokasi tengah.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: tulisan bertukar kepada penerima dikongsi, belakang menghantar mengikut penyetempatan tersurat, berbilang tulisan selang tidak bersilang boleh berjalan serentak.

Contoh pendengaran simetri berbilang teras (sifar overhed baris gilir silang teras):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Ikat dan guna semula alamat pendengar
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Terima tetingkap yang diuruskan, kemudian tulis semula seperti asal (`write` menyesuaikan salinan sifar secara automatik mengikut saiz muatan)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
