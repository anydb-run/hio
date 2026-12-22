# hio

Platformlar arası, hər çekirək üçün tək başlıq, aşağı yaddaşlı async icra mühiti – xüsusilə saxlama mühərrikləri və çoxmənzilli şəbəkə ötürməsi üçün dizayn edilmişdir.

Hər icra çekirəyi müstəqil olaraq öz şəxsi hadisə dövrünü və yaddaş hovuzunu işlədir, isti yollarda atomik əməliyyatları və blok kontentasiyasını aradan qaldırır, yüksək eyni vaxtlılıq zirvələri azaldıqdan sonra isə boş fiziki yaddaşı avtomatik əməliyyat sistemə qaytarır.

## Performans qiymətləndirməsi

11 fiziki maşında nativ kompilyasiya aparılıb, `tokio`, `smol`, `compio`, `monoio` və müxtəlif kanal, növbə, bayt buferi kitabxanaları ilə eyni maşında müqayisə olunub. Linux (x86_64, aarch64), macOS və Windows əhatə olunub, ümumilikdə 103 müqayisə oluna bilən ssenari mövcuddur. Bütün ssenarilər üzrə sürətlənmə əmsalının həndəsi ortası ×1.4-dir (1-dən böyük olması hio-nun daha sürətli olduğunu bildirir):

| Platform | Cihaz sayı | Həndəsi orta sürətlənmə əmsalı |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Sinqronizasiya primitivləri (×6.6), domen adlarının həll edilməsi (×4.4), zamanlayıcılar (×3.8), siqnallar (×3) və tapşırıq törəməsi (×2.6) sahələrində qabaqcıllıq qorunur; kanallar, şəbəkə və istək müştəriləri baz göstəricisi ilə bərabərləşib (×1), yalnız yuva cədvəli (×0.7) hələ də geridə qalır. Təkmilləşdirmə qeydləri [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo) bölməsində yerləşir. Təsnifat xülasəsi, ssenari üzrə müqayisə və modul detalları üçün [sınaq hesabatına](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md) baxın.

## Əsas xüsusiyyətlər

- Tək Çekirək Planlaşdırması: 56 bayt sürüşməli sayğac vəzifə başlığı, 2 KB sabit hazırlıq halqası invaziv daşma zəncirlənmiş siyahısı ilə birləşdirilmiş, 4 KB bit xəritəsi qatlı vaxt təkəri, tək çekirəkdə daimi yaddaş 64 KB-dan aşağı, isti yolda atomar əmrlər sıfır.
- Fiziki səhifələrin çevik geri qaytarılması: 4 KB-lik mikro səhifələr üçün iki səviyyəli bitmape yuva cədvəli və sıfır fərqləndiricili `PagedGenSlab` monoton nəsillərin aşağı həddi ilə yanlış uyğunlaşmaları qarşısını alır; beş səviyyəli səhifə hizalama bufer havuzu sürüşən su səviyyəsinə uyğun fiziki yaddaşı avtomatik geri qaytarır. `hio_tcp` modulunun `idle` modulu ilə birlikdə Linux-da boş vəziyyətdə olan 20,000 TCP bağlantısının hər biri yalnız 15 bayt yığın sahəsi tutur (ümumi yığın yaddaşı 311.2 KiB; ətraflı məlumat üçün [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) və [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem) bölmələrinə baxın).
- Yerli bütün platforma sürücüləri: Linux müasir kernel (5.1+) üçün standart olaraq `io_uring` istifadə edir və kernel offload xüsusiyyətini qoruyur, köhnə kernel və ya məhdud konteynerlərdə isə avtomatik `epoll`-a geri keçir; backend `RuntimeBuilder::backend` / `Backend` və ya `HIO_LINUX_BACKEND` ilə müəyyən edilə bilər, əsl backend isə `Runtime::backend()` ilə sorğulanır; macOS-da böyük/kiçik çekirək xidmət səviyyələrinə və hadisə bayt göstərişlərinə uyğunlaşdırma; Windows-da sıfır bayt canlılıq yoxlaması və threadsiz giriş-çıxış halqalarının birləşdirilməsi. Hər platforma müstəqil paketləmə ilə izolyasiya olunmuş şəkildə kompilyasiya olunur.
- Platforma uyğunlaşdırmalı optimallaşdırma: build zamanı aşağı güc rejimi, cgroup CPU kvotası və NUMA lokal düyünü aşkarlanır; avtomatik olaraq irq gözləməsinə keçilir, kernel pollinq xətindən qaçınılır və lokal düyündə halqa növbəsi bölüşdürülür; bloklanmış xətlər platformaya görə endirilir (macOS arxa plan xidmət səviyyəsi, Windows EcoQoS, Linux-da enerji səmərəli çekirək toplusuna məhdudlaşdırma); `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL` ilə üstünə yazıla bilər.
- Qabiliyyətlərin ortoqonal bölünməsi: şəbəkə təməli, axınla ötürmə, datagrammalar, yerli domen soketləri, fayl oxu-yazma, domen adlarının həll edilməsi, şifrələnmiş ötürmə, məzmun sıxılması və hipermedia istəkləri bir-birindən ayrılıb; xüsusiyyətlər tələb olunduğu halda aktivləşdirilir, aktivləşdirilməmiş modullar isə heç bir kompilyasiya yükü yaratmır.
- Saf sahiblik icarəsi: bütün stek sahiblik icarəsi və idarə olunan pəncərə sıfır kopyalama modelinə əsaslanır; şifrəli axınlar buferləməsiz yerində şifrələmə/açma tətbiq edir və kernel offload dəstəkləyir, istəək mühərriki düz sayt açarları və söz genişliyi vektor skanlaması işlədir.

## Qatlı paket quruluşu

İş sahəsi asılılıq istiqaməti üzrə qatlaşdırılıb: müqavilə, baza, POSIX əsasları, arxa plan, planlaşdırma, domen və protokollar, tətbiqlər, interfeys; əlavə olaraq fərqli çalışma mühitləri üzrə sınaq dəsti var. Hər qat yalnız özündən aşağı qatlardan asılıdır, üzvlər müstəqil şəkildə yayımlana bilər.

1. Müqavilə qatı: `hio_trait` (bufffer parçalanma protokolu, donanım topologiyası, cross-core oyatma və ortogonal sürücü xüsusiyyətləri).
2. Təməl qat: `hio_slab` (intruziv zəncirvari siyahılar və mikro-səhifə slot cədvəlləri), `hio_buf` (çıplaq pointer parçalanması, atomik olmayan dilim buferləri, beş səviyyəli yaddaş hovuzları və ümumi axın kombinatorları), `hio_queue` (cross-process qıfalsız paylaşılan yaddaş halqaları, ardıcıllıq qıfalı slot cədvəlləri və ünvan gözləmə sinxronizasiyası).
3. POSIX əsas səviyyəsi: `hio_posix` (Linux və macOS backend-lərinin ortaq POSIX sarğısı), `hio_linux_sys` (iki Linux hadisə dövrünün ortaq sistem primitivləri), `hio_fsblock` (bloklanan fayl motoru, `fs_driver_impl!` ilə fayl sürücüsü ötürməsi yaradılır), `hio_reactor` (iki POSIX hadisə dövrünün ortaq hazırlıq mühərriki, `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` və `uds_driver_impl!` ilə soket sürücüsü ötürmələri yaradılır).
4. Backend səviyyəsi: `hio_uring` (sıfır sarğıla birbaşa `io_uring` həlqəsinə bağlantı, çox atış gözləyiciləri `multishot` hal maşını paylaşıb), `hio_linux` (`io_uring` və `epoll` avtomat uyğunlaşdırma), `hio_epoll`, `hio_mac`, `hio_win`, saf yaddaşda deterministik xaos test backend-i `hio_mock` və əsas cihaz backend-i `hio_bare`. `hio_epoll` və `hio_mac`-in soket və fayl sürücüləri əsas səviyyəsi makroları ilə yaradılır, yalnız hadisə dövrü, ictimai əlma və platforma sistem çağırışları qorunur.
5. Planlaşdırma qatı: `hio_exec` (tək çekirək hadisə dövrü və tənbəl başlanğıc bloklanmış hovuz), `hio_sync` (stəkdə inline, sıfır heap təyinatı sinxronizasiya primitivləri), `hio_mesh` (tələbə görə tənbəl təyinat cross-core kanal şəbəkəsi), `hio_chan` (bloklanmış və asinxron qıfalsız kanallar).
6. Domen və protokol qatları: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` və `hio_req`; həmçinin müştəri və server tərəfindən ortaq istifadə olunan `hio_http_base` (HTTP/1.1, HTTP/2 və HTTP/3 üçün ortaq sahə qrammatikası, Huffman və prefiks tam ədədləri), `hio_compress` (RFC 9110 `Accept-Encoding` danışıqları, `dyn`-dən asılı olmayan kodlaşdırma/çözülmə müqaviləsi və Zstandard/Brotli/gzip reallaşdırmaları), `hio_h2` (HPACK, RFC 9113 çərçivələrinin kodlaşdırılması/çözülməsi və bir nüvəli nəsillər üzrə yayım qapıları) və `hio_http1` (SIMD ilə idarə olunan bayt skanlaması, RFC 9110 token cədvəli, sahə-sətir bölünməsi, əvvəlcədən oxu pəncərəsi və chunked kodun çözülmesi).
7. Tətbiq qatı: `hio_srv` (HTTP/1.1, HTTP/2 və HTTP/3 serverləri), `hio_srv_mw` (ümumi HTTP vasitəçiləri: etibarlı müştəri IP-ləri, CORS, istək gövdəsinin ölçü məhdudiyyəti və istək müddəti), `hio_restart` (kəsintisiz dinləmə ötürməsi və eBPF ilə yönləndirmə), `hio_quic` (QUIC ötürməsi), `hio_quic_dcid` (QUIC-in məqsədli bağlantı ID strukturu; istifadəçi səviyyəli yığın və eBPF yenidən başladılma yönləndirməsi arasında paylaşılır), `hio_h3` (HTTP/3 və QPACK), `hio_cert` (bir nüvəli dinamik sertifikat keşişi) və `hio_cert_trait` (sertifikat yükləmə müqaviləsi).

8. İnterfeys qatı: `hio_macro` (tamamilə standart kitabxanaya əsaslanan, heç bir asılılığı olmayan prosedural makrolar) və yuxarı səviyyəli statik quraşdırma interfeysi `hio` (paket adı və kitabxana adı hər ikisi `hio`dur; daxili optimallaşdırma və qoşulma simvolları `#[doc(hidden)]` ilə gizlədilib).
9. Test dəsti: `hio_bench` (işçi mühitləri arası performans benchmark-ı) və `hio_bench_mem` (izolyasiya olunmuş prosesin boş bağlantı yaddaş sübutu).

RPC nüvəsi, cihaz Cookie və doğrulama kodu çıxarıcıları, makro-sıfır kod generatoru ayrıca [hix](https://atomgit.com/net3/hix) repozitoriyasına köçürülüb (`hix`, `hix_cookie`, `hix_captcha`, `higen`). Brauzer iş mühiti `@i18n.site/icode` paketində yerləşir. Hər iki repozitoriyanı mənbə kodundan qurarkən `hix` repozitoriyasını əsas repozitoriyanın səviyyəsindəki `../hix` qovluğuna çıxarmalısınız; yalnız yayımlanmış crate-lərdən istifadə edildikdə isə bu iş mühitinə versiya asılılığı kimi müraciət edilir və mənbə kodunun çıxarılmasına ehtiyac qalmır.

## İstifadə və interfeys

Tapşırıqların bölməsi və arxitekturanın inkişafı [issue](https://atomgit.com/anydb/hio/tree/main/issue) üzərində təsvir olunub. Qapı paketinin adı `hio`, kitabxanasının adı isə `hio`-dur.

Giriş qatında `macro`, `epoll` və `uring` standart olaraq aktivləşdirilir; aşağıdakı bir nüvəli nümunə üçün `req` xüsusiyyəti aktivləşdirilməlidir (bu, `tcp`, `dns`, `tls`, `fs` və tam `zstd`/`br`/`gzip` sıxılma dəstlərini dolayısı ilə əlavə edir). Çoxnüvəli nümunə üçün isə `tcp` xüsusiyyəti aktivləşdirilməlidir.

`srv` və ya `req` aktivləşdirildikdə giriş qatı standart olaraq üç sıxılma alqoritmini ardıcıl işlədir. Yalnız bir alqoritm saxlanmaq istənildikdə `compress-zstd`, `compress-br` və ya `compress-gzip` dilimlərindən istifadə edilə bilər; yalnız danışıqlar və müqavilələr tələb olunduğunda (heç bir kodlaşdırma/çözülmə alqoritminə bağlanmadan) `compress` istifadə edilməlidir.

Giriş qatı ayrıca `hio::slab` ümumi yuva cədvəlini, `hio::http` xətti formatı qrammatikasını və kodlaşdırma/çözülmə alqoritmlərini, `hio::compress` məzmun kodlaşdırma müqaviləsini (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` və müxtəlif alqoritm konfiqurasiyaları), eləcə də `hio::mock` deterministik sınaq arxa ucunu açıq şəkildə təqdim edir. Protokol reallaşdırmaları və sınaqlar aşağı səviyyəli paketlərə birbaşa bağlanmadan birbaşa yenidən istifadə edilə bilər.

Tək çekirək minimal icra nümunəsi:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Müştəri yaradılır və HTTPS sorğu göndərilir, tam cavab gövdəsi oxunur
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Rahat interfeyslər

`hio::tcp` fasadına mövcud kernelə əsaslanan rahat funksiyalar əlavə edildi, beləliklə `NetCore`-nun əl ilə yaradılması zəruri olmur:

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

- `listen` / `listen_reused`: cari runtime kernelində dinləmə ünvanını bağlayır; ikincisi ünvanın yenidən istifadəsini ələ keçirir.
- `connect`: ədədi ünvanla bağlantı qurur.
- `connect_host` (`dns` xüsusiyyəti tələb olunur): IP ədədini birbaşa bağlayır; domen adları A/AAAA qeydləri üzrə növbələşərək həll edilir və hər ünvan üçün sürətli bağlantı sınağı fərqli vaxtlarda aparılır. Etibarsız ailə və ya işləməyən ünvan yalnız bir RTT-nin kiçik bir hissəsini itirir.
- `hio::current_resolver` / `hio::try_current_resolver`: cari nüvədəki treddaxili həll edicini əldə edir.

Bufer və fayl tərəfində rahat interfeyslər:

- `hio::buf::ReadRentExt::append(buf)`: birbaşa `Vec`-in qalan tutumuna oxuyur və uzunluğu uzadır; sərbəst tutum sıfır olduqda `Ok(0)` qaytarır, ara yaddaş ayırması yaratmır。
- `AsyncWriteAtRent::write_at(&self, buf, off)`: mövqeləndirilən yazma paylaşılan qəbulediciyə keçir; backend açıq ofset üzrə yerləşdirir və keçişməyən müxtəlif aralıqlara dair bir neçə yazma eyni anda yolda ola bilər。

Çox çekirək simmetrik dinləmə nümunəsi (sıfır çekirəklərarası növbə xərcləməsi):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Dinləmə ünvanı bağlanır və yenidən istifadə edilir
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // İdarə olunan pəncərə ilə qəbul edilib, sonra eyni formatda geri yazılır (`write` yükləmənin ölçüsünə uyğun olaraq sıfır köçürməni avtomatik seçir)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
