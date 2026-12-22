# hio_bench

hio bileşeninin çalışma zamanları arası referans test kiti. `buf`, `slab`, `queue`, `spawn` (çekirdekler arası grid uyandırma ve blokeleyici iş boşaltma dahil), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns`, `mock` referans test gruplarının tümü hio uygulamasına bağlanmış olup rakip ürünlerle aynı makine üzerinde karşılaştırılmaktadır.

Her hedef makine gerçek donanımda yerel olarak çalışır; heterojen emülatör kullanılmaz: derleme yeteneğine sahip makineler yerel derlemeyle çalıştırılır, `build: false` yalnızca çalışma cihazları (ör. `6t`), `build.js` tarafından belirlenen derleme makinesinde çapraz derlenir, çıktı fiili makineye dağıtıldıktan sonra yerel olarak çalıştırılır. Sonuçlar makine başına JSON olarak toplanır, birleştirme sırasında deterministik parmak izi doğrulanır ve sonunda dokümandaki performans bölümüne dönüştürülür.

${ ./bench/overview.md }

## Adalet ve Üst Veri

Her sonuç satırı `meta` içerir: implementasyon kütüphanesi sürümü, derleme özellikleri, çalışma zamanı iş parçacığı sayısı, alt katman olay reaktörü (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), Direct I/O varlığı, SIMD varlığı, atlama nedeni ve `hio` çalışma zamanında fiilen geçerli olan donanım profili özeti `meta.profile`.

Linux makinelerde çekirdek `io_uring` desteklemiyorsa (ör. `6t` üzerindeki Linux 4.9), tüm `hio` senaryoları otomatik `epoll` geri düşüşüyle çalıştırılır; `compio` ve `monoio` bu makinede atlanır, Linux parmak izisini etkilemez. Atlanan satırlar 0 olarak sahte gösterilmez, ham JSON'da `meta.skip_reason` bulunur; detay tablosu yalnızca fiilen ölçülen satırları listeler, atlanan satırlar özetlemeye dahil edilmez. Çalışma zamanında ortaya çıkan arızalar da yalnızca bir satır kaybettirir: vaka ölçüm iş parçacığında hata fırlattığında (ör. çekirdeğin soketi reddetmesi), benchmark çerçevesi bu panic'i yakalar, tüm satırı atlanarak kaydedilir ve neden belirtilir, diğer satırlar ölçülmeye devam eder; çok makine toplama tek bir ortam sorunu yüzünden geçersiz sayılmaz.

Direct I/O satırları kayıt aşamasında hedef dizini fiilen dener: `HIO_BENCH_DIRECT_DIR` ile belirtilen dizin öncelikli ve yalnızca o; belirtilmemişse sırasıyla sistem geçici dizini, `/var/tmp` ve mevcut dizin deneysel olarak kontrol edilir. `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) — herhangi biri başarısız olursa satır atlanır, asla sayfa önbelleğine sessizce geri düşüp `direct = true` etiketiyle işaretlenmez. `compio` için Linux'taki `reactor` alanı `io_uring` olarak kaydedilir.

`meta.profile`, `Runtime::profile()` ve `Runtime::cap()` tarafından raporlanan fiilen geçerli değerleri kaydeder; `preset` ayrı olarak istenen kademeni belirtir. Alanlar: `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` ve `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` ve `poll_us`, `net_busy_poll_us`, `napi`, ayrıca yetenek bitleri `cap_sqpoll` / `cap_iopoll` / `cap_napi`. Çekirdek tarafından reddedilen veya düşürülen `SqPoll` / `IoPoll` / NAPI, geri dönüş sonrası `interrupt` ve `napi = false` olarak belirir; istenen değer fiil gibi yazılmaz.

Tek makine içinde hızlanma oranı, `direct`, iş parçacığı sayısı, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, yetenek biti, `sq_cap` ve `max_blocking`'in tamamı aynı olan gruplar içinde hesaplanır; Direct I/O ile sayfa önbelleğı, tek iş parçacığı ile çok iş parçacığı veya farklı donanım profillerinin satırları aynı ortalamaya karıştırılamaz.

Makine arası özetlemede, makineden bağımsız niyet anahtarı (senaryo, `direct`, iş parçacığı sayısı, `preset`, sorgulama stratejisi, NAPI ve yetenek biti) ile birleştirilir; `page_byte`, `sq_cap`, `max_blocking` yalnızca yerel adalet anahtarında etkilidir. Dolayısıyla farklı makinelerde sayfa boyutu veya halka derinliği farklı olsa bile tek bir geometrik ortalamaya özetlenebilir, birbirine eklenemez birden fazla gruba bölünmez. `profile` içermeyen rakip satırları aynı senaryonun varsayılan `hio` satırının gruplamasını devralır, kontrol grubunun geçerliliği korunur; tamamen `meta` içermeyen geçmiş önbellek ayrı eski veri grubuna atanır, fiil ölçülen profillerle karışık hesaplanmaz. `reqwest` ve `hyper` ayrı satırlar olarak kalır, aynı yüksek/düşük katman istemcisi olarak birleştirilmez. Ham detay tüm satırları ve meta verileri korur, koşula göre yeniden denetim kolaylığı sağlar.

### Donanım Profili ve NAPI Karşılaştırma

`net/tcp_echo_64b` varsayılan `hio` satırının yanı sıra üç ayrı açık profil kontrolü ve bir NAPI kontrolü daha kaydeder, tümü bağımsız uygulama sonekinleri kullanır; bu nedenle mevcut varsayılan satır kimlikleri ve satır anlamları değişmez ve varsayılan ortalamaya girmeleri söz konusu olmaz:

- `hio-latency`: `.preset(ProfilePreset::Latency)`, zaman tekeri dilimi kısaltılır ve uçuştaki bütçe sıkılaştırılır; ön ayar yoklama modu türetmez.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, halka derinliğini artırır ve uçuştaki bütçeyi genişletir.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, halka derinliğini ve engellenen havuz üst sınırını daraltır.
- `hio-napi`: çalışma zamanının profilini okuyan keşif, `napi = true` ayarlar ve soket busy-poll bütçesi verir; sürücü fiili derlemede NAPI kaydını gerçekleştirir. Yalnızca Linux ve çekirdek kaydını kabul ediyorsa (`Runtime::profile().napi` doğruysa) ölçülür; aksi halde satır `meta.skip_reason` ile nedeni kaydeder ve detay tablosuna girmez.

Yukarıdaki kontrol satırları, varsayılan `hio` satırlarıyla ayrıntı tablosunda yan yana gösterilir; özetin geometrik ortalaması yalnızca rakiplerle aynı gruptaki varsayılan satırları sayar, profil ve NAPI satırları varsayılan ortalamaya karışmaz.

Özet, önce tüm karşılaştırılabilir senaryo ve kategorilerin geometrik ortalama hızlandırma oranını verir, ardından senaryo bazında en hızlı hio uygulamasını, en iyi rakibi ve her ikisinin ortanca gecikmesini listeler. Sadece tek makine sonucu, test edilen makineyi açıkça belirtir; çoklu makine özeti gibi gösterilmez.

NAPI varsayılan olarak kapalıdır, açık profil yalnızca kontrol satırlarına etki eder; varsayılan `RuntimeBuilder::new()` hâlâ `Balanced` profilini kullanır. Yeni kontrol satırı kayıt tablosu parmak izini değiştirir, birleştirme sonuçlarında tüm makinelerde aynı derleme ile tam yeniden çalıştırma zorunludur.

## Senaryolar

- `buf`: dağıtımı ve serbest bırakma (64B~1MB dört kademe), tutamaç klonlama, aralık görünümü, yazma doldurma. `hio_buf`, `Vec` ve `bytes` ile karşılaştırılır. Dağıtım, havuzdan alma, aralık görünümü ve `bytes`/`hio_buf` tutamaç klonlaması hiçbir bayta taşımaz, yalnızca saniye başına işlem sayısı raporlanır; yalnızca `Vec`'in tüm blok kopyalaması ve yazma doldurması bayt hızı raporlar.
- `slab`: yuva kayıt/kayıt iptali ve sıcak anahtar arama. `hio_slab`'ın yoğun `Slab`'ı nesil doğrulaması olmayan `slab` ile karşılaştırılır; nesil destekli `GenSlab` ve sayfalı `PagedSlab` ayrıca nesli doğrulayan `slotmap` ile karşılaştırılır, koruma katmanının kendi maliyeti ile rakibin nesil güvenliği için ödediği bedel ayrı ayrı görünür.
- `queue`: tek iş parçacığı gidip geliş, çekirdekler arası tek üretici tek tüketici ve dört üretici dört tüketici yelpaze. Kapasite 1024'lük `SpscRing`, `MpmcRing`, `OneSpsc`, `crossbeam-queue`'ün `ArrayQueue`'siyle karşılaştırılır; tek üretici tek tüketici halka ayrıca `rtrb` ile kontrol edilir; sınırsız segmentli `SpscSeg`, `MpmcSeg`, `SegQueue` ile karşılaştırılır. Çekirdekler arası senaryoda her parti 65536 mesaj, sabit partiye göre zamanlanır; tabloda tek sefer süre ve kuyruk gecikmesi o partinin süresidir, geçirimi saniye başına mesaj sayısına dönüştürülmüştür. Çekirdekler arası parti yalnızca kalıcı iş havuzuna görev gönderir, iş parçacığı yeniden oluşturulmaz.
- `spawn`: boş görev üretimi ve buluşması, verim gidiş-dönüşü, 64 görev toplu üretimi, çekirdekler arası ızgara uzaktan uyandırma, tek seferlik ve 64 eşzamanlı bloklayıcı tahliye. `hio_exec` `tokio` (tek ve çok iş parçacığı), `smol`, `compio` ile karşılaştırılır; Linux'ta ayrıca `monoio`. `spawn/remote_wake` `hio_mesh::Sharded` tarafından dört kalıcı dilim arasında dönüşümlü gönderilir; `spawn/blocking_round` ve `spawn/blocking_batch64`, `hio_exec::spawn_blocking` ile `tokio::task::spawn_blocking` karşılaştırılır, her iki taraf çalışma zamanı varsayılan bloklayıcı havuz genişliğini korur (hio varsayılan üst sınır 16, tokio varsayılan 512). Çok iş parçacıklı `tokio` satırı `tokio::spawn` ile toplu görevi fiilen work-stealing iş parçacıklarına gönderir, `LocalSet` üzerinde boşta dönmez.
- `timer`: uykudan sonra iptal, bin düzeyi eşzamanlı uykuda toplu sonlanma, hazır isteklerin timeout hızlı yolu. Sanal saat senaryosu (`timer/fire_batch_virtual`, hio ile duraklatılmış zamanlı tokio) ve gerçek duvar saati senaryosu (`timer/fire_batch`, diğer çalışma zamanları) farklı senaryo kimliği kullanır; rapor iki saati aynı karşılaştırmaya koymaz. Her senaryonun `Work::Op` toplu sayaçları (parti × eşzamanlık) tüm çalışma zamanlarında tutarlıdır.
- `sync`: çakışmasız karışık kilit, oku-yaz kilidi (paylaşılan okuma ve münhasır yazma), sinyalizör, oneshot, sınırlı mpsc, bildirim ping-pong. `hio_sync` ve `tokio::sync` her ikisi de kendi çalışma zamanı aynı yığında karşılaştırılır.
- `signal`: her turda kendine bir sinyal gönderip teslimi bekler, çekirdek iletimi ve çalışma zamanı uyandırma yolunu ölçer. `hio_signal` `SIGUSR1` kullanır, `tokio::signal` `SIGUSR2` kullanır; iki işleyici aynı süreçte bir arada var olabilir; yalnızca Unix'te bu senaryo kaydedilir.
- `chan`: bloklayıcı tam matris ve aynı yığın asenkron matris.
  - Bloklayıcı matris: kapasite 1, sınırlı 100, sınırsız; `spsc`, `mpsc` (1/2/4/8/16 üretici) ve `mpmc` (2/4/8/16 simetrik yelpaze) kapsamı; ayrıca `select` (sorgulama/rastgele/yönlendirme), ağırlıklı çoklu demleme (`multiplex`), bekleme grubu ve asenkron `oneshot`.
  - Rakipler: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; `hio_chan` tamamı bağlanmıştır. Bloklayıcı parti üretici/tüketici kalıcı süreç düzeyi iş havuzunda kalır, parti içinde yalnızca görev gönderilir.
  - Asemblik matris `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`; ayrıca kapasite 1 park satırı `rt_spsc_park`, `rt_mpsc4_park` ve zorlu asimetrik kontrol satırı `rt_spsc_park_asym`, `rt_mpsc4_park_asym` (implementasyon adı `hio-chan-asym`), geçirim satırı zorlu SC kontrolü `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc` (implementasyon adı `hio-chan-sc`).
  - Taraf seçimi kuralları: Kapasite `<= 256` olduğunda `bounded_async` varsayılan olarak simetrik SC kullanır; park edilmiş satırlardaki `_asym` karşılaştırması diğer tarafı zorlar. `./tool/benchGuard.js`, iki grubun medyan oranını kullanarak regresyon eşiği belirler. `rt_select4_typed_rr` ile `rt_select4_rr` aynı protokolü ve parametreleri kullanır; yalnızca seçici, `TypedSelect` (`Select`'in aynı tipte tür sarmalayıcısı) ile değiştirilir ve böylece tür sarmalayıcısının ek yük getirmediği doğrulanır. `rt_*_local_b100`, `!Send` yerel uç noktalarını kullanır ve yalnızca tek iş parçacıklı `HioCore` üzerine kaydedilir.
  - Rakip ölçütü: `hio_chan` asenkron uç noktalar `hio_exec` üzerinde çalışır; `select` `SelectMode::Rr` kullanır, `multiplex` dört bağımsız halka `Multiplex`, `oneshot` yerel implementasyon. `tokio` spsc/mpsc `tokio::sync::mpsc` kullanır; `rt_select4_rr` ve `rt_multiplex4` her ikisi de dört bağımsız kanalda dönüşümlü başlangıç noktası `tokio::select!` (iptal güvenli, mesaj kaybetmez); `rt_oneshot` `tokio::sync::oneshot`; `rt_mpmc4_b100` mpsc alıcı tarafı kopyalanamaz diye atlanır. `async-channel`, `kanal` ve `crossfire` yerel dört yol asenkron select/multiplex içermiyor; ilgili satırlar fiilen askıda kalan adil `select` kullanır, `rt_oneshot` bağımsız gönderen görev alıcı tarafı askıda tutar, `async-channel`/`kanal` oneshot `bounded(1)` ile tek el değişimi simüle edilir.
- `net`: döngüsel TCP, UDP ve Unix domain senaryoları.
  - Senaryolar: 64B yankı, 64 bağlantı eşzamanlı yankı, 4KiB dört katman vekil, 64KiB boru akışı, bağlantı kurma hızı, UDP ping-pong, 64 paket UDP toplu işleme, `net/udp_managed_64` (aynı döngüsel sunucuda havuzlanmış paket alma ile klasik çağrı tarafı önbellek alma karşılaştırması), Unix domain yankı ve dört çekirdek yankı ızgarası.
  - Rakipler: `std::net`, `tokio`, `smol`, `compio` (Linux'ta ayrıca `monoio`) ve `hio_tcp`/`hio_udp`/`hio_uds`.
  - Tek iş parçacığı modeli: tek bağlantı yankı, dört katman vekil, UDP ping-pong, 64 paket UDP toplu işleme, bağlantı kurma hızı (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) ve iki boru akışı (`net/tcp_pipe_64k`, `net/uds_echo_64k`) istemci ve sunucu görevleri aynı çalışma zamanı iş parçacığını paylaşır; `tokio`/`smol`/`compio` karşı taraf modeliyle tutarlıdır, iş parçacıkları arası uyandırma zamanlama gecikmesini iletim maliyetine dahil etmez. `net/udp_batch_64` hio satırı yalnızca 1 iş parçacığı kullanır, her iki uç bloklayıcı olmayan toplu paket alma ile verim yürütmeyi kullanır, sürücü parka girmez.
  - Çift iş parçacığı modeli: 64 bağlantılı yankı (`net/tcp_echo_multi_64`) ve `net/udp_managed_64`'ün yönetilen/klasik iki satırı bağımsız sunucu iş parçacığını korur; ilki hio'da 2 iş parçacığıyla çalışır (istemci 1 + sunucu 1), `std` satırı kalıcı bir iş havuzu kullanır; teste ilk girişte eşzamanlı görev sayısına göre iş parçacığı oluşturulur, sonrasında tekrarlanan çalıştırmalarda yeniden kullanılır. Yalnızca tek çekirdekli asenkron model ölçülür, aynı çekirdek sayısına sahip modellerle karıştırılarak hesaplanmaz.
  - Uygulama yapısı: `bench/suite/src/case/net/scene.rs`, `NetRt` uyum trait'i aracılığıyla her bir senaryo gövdesini yalnızca bir kez yazar; `tokio`, `smol`, `std`, `compio` (Linux'ta ayrıca `monoio` da bulunur) her biri yalnızca türleri ve gönderme/alma adaptörlerini uygular; `hio` ise özel iş parçacıkları ve grid yapısı nedeniyle bağımsız uygulamasını korur, yalnızca sabitleri ve kayıt defterini yeniden kullanır.
  - Yaşam döngüsü: Kararlı durumdaki senaryolar kaydedilirken yalnızca çalışma zamanı tutamacı oluşturulur; soket açılmaz veya iş parçacığı kurulmaz. İlk `prep` ile bağlantı kurulduktan sonra tekrarlanan çalıştırmalarda yeniden kullanılır; yıkım sırasında bağlantılar kapatılır ve iş parçacıkları geri alınır.
  - Protokol ayrıntıları: hio bağlantıları toplamlar arasında yeniden kullanılır, tüm TCP soketlerinde `TCP_NODELAY` etkinleştirilir, tam `write_all` kullanılır, EOF `got == 0` ile kontrol edilir ve kapatma temizliği yapılır.
- `fs`: 64MiB sıralı okuma (1MiB blok), 4KiB rastgele okuma (sıcak sayfa önbellek), 64MiB sıralı yazma (1MiB blok), açma-kapama dosya, 4×4KiB toplu vektör yazma; ayrıca hio tarafı 4KiB Direct rastgele okuma, 4KiB Direct rastgele yazma ve QD=16 yüksek kuyruk derinliği Direct okuma.
  - Rakipler: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` ve `hio_fs` aynı makinede karşılaştırılır.
  - Önbellek ve temizlik: önbellek zamanlama döngüsü dışında önceden ayrılır ve parti arası yeniden kullanılır; yazma hedefi açıkça `truncate`. Geçici dosyalar RAII bekçisi tarafından silinir: yazma hedefi vaka serbestinde, paylaşım veri dosyası tam tur çalışma sonunda (panic açılımı dahil) topluca silinir. Senaryo adındaki `1m`, `4k` blok uzunluğunu ifade eder; sıralı okuma ve sıralı yazma her 64MiB taşır.
- `req`: HTTP/1.1 ve HTTPS bağlantı yeniden kullanım, 16 eşzamanlı istek ve 64KiB yanıt gövdesi.
  - İstemci: `hio::req`, yüksek katman asenkron `reqwest` (`resp.bytes().await`) ve düşük katman `hyper 1.x`; sunucu zamanlama partisi dışında kalıcıdır, asenkron istemci bloklayıcı arayüze geri düşmez.
  - Adillik: `hyper`'in tokio tek iş parçacıklı (`hyper-ct`) ve 4 işçili çok iş parçacıklı (`hyper-mt`) olmak üzere iki satırı vardır; `hio`/`reqwest` ile aynı döngüsel sunucu, aynı HTTP/1.1 bağlantı yeniden kullanımı ve aynı TLS sağlayıcısı (rustls + Graviola) kullanılır, oturum biletleri devre dışı bırakılır. `reqwest` ile `hyper` ayrı ayrı işaretlenir, birleştirilmez. Her istek için duvar saati süresi (`ns_med`) ve saniye başına istek sayısı raporlanır; büyük yanıt gövdesi satırları bayt cinsinden aktarım hızına göre istatistiklendirilir.
- `tls`: TLS 1.3 tam el sıkışma (`tls/handshake_full`), oturum kurtarma el sıkışma (`tls/handshake_resume`), 4KiB yankı, 16MiB tek yönlü akış. `hio_tls` `hio_tcp` üzerinde `tokio-rustls` ile karşılaştırılır; sunucu bağımsız iş parçacığı ve çalışma zamanı kullanır. Tam el sıkışma grubu oturum biletini devre dışı bırakır; kurtarma grubu sunucu bilet keser, istemci aynı oturum depoyu yeniden kullanır. Yankı ve tek yönlü akış ilk partide bağlantı kurulduktan sonra parti arası sıcak bağlantı yeniden kullanır; yalnızca iletim ölçülür, el sıkışma her örneklemeye karıştırılmaz. Tüm soketler `TCP_NODELAY` etkin.
- `dns`: statik kayıt isabeti, döngüsel UDP tam zincir sorgu, 64 eşzamanlı aynı ad sorgusu ve saf kodlayıcı-çözücü mikro benchmark. `hio_dns`, minimal `tokio` tabanıyla karşılaştırılır: isabet senaryosu çıplak hash tablosu alt sınır olarak; sorgu senaryosunda önbellek kapalı, yalnızca kodlama, gönderme-alma ve çözümleme gerçek maliyeti ölçülür. `dns/singleflight_64`, hio'nun 64 bekleyeni tek uçuştaki sorguya birleştirmesini doğrular; tokio tabanı 64 datagram gönderir. `dns/codec_encode_query` ve `dns/codec_decode_reply_a4` aynı ad ve aynı dört A kaydı paketini kullanır; `hio_dns` yığın kodlayıcı-çözücü `hickory-proto` 0.26 ile karşılaştırılır. `hickory-resolver` ikinci bir önbellek/taşıma/tek uçuş varsayılanları tamamen farklı tam asenkron DNS yığını getireceğinden hâlâ bağlanmaz.
- `mock`: `hio_mock` tam zincir yankı geri dönüşü ve kaos maliyet kat sayısı, rakip yok.

## Benchmark Entegrasyonu

trait bağlanma yüzeyidir: senkron senaryo `SyncCase` implemente eder; asenkron senaryo `Drive` adaptörü üzerinde bir kez yazılır, tüm çalışma zamanlarında örneklenir. Kanal kütüphanesi topolojiye göre `ChanLib` (bloklayıcı), `MpmcLib` (çok tüketici) veya paylaşılan `RtLib` (asenkron uç noktalar; bloklayıcı ve `rt` matrisi aynı flavour setini paylaşır) implemente eder. Rakipler `bench-kütüphaneadı` özelliği ile ayrı kesilir; `bench` özelliği tümünü içerir. `monoio` yalnızca Linux'un `bench-monoio` özelliğinde derlenir, Darwin/Windows bağımlılık grafiğine girmez.

Yerel hızlı yineleme:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

Benchmark ikilisi `bench` derleme profiline sahip: Cargo, bench hedefi için zorla `panic = "unwind"` uygular; `release` profili ise `panic = "abort"` kullanır.

`--filter` senaryo adıyla, `--imp` uygulama adıyla alt dize filtresi yapar, üst üste kullanılabilir. Tek bir uygulama çalıştırmak, `sample`, `perf` analizleriyle kombinasyon için uygundur. `--exact` ikisini tam eşitliğe çevirir: bazı senaryo adları eş senaryonun öneki olabilir (`chan/rt_spsc_b100` ve zorlanmış SC karşılaştırması `chan/rt_spsc_b100_sc`), alt dize filtresi kaçınılmaz olarak iki satırı da seçer; süreç seviyesi sayaç satıra bölünemez, yalnızca tam eşleşmeyle tek satır seçilebilir. `--sec`, tek zamanlama örneğinin hedef saniyesini belirler, yalnız 0.001 ile 1 arası değerleri kabul eder, aralık dışı doğrudan hata koduyla çıkar, sessizce kısaltılmaz; filtre sonrası ölçülebilir vaka yoksa yine sıfırdan farklı kodla çıkar, daha geniş `--filter` ile yeniden denemeyi önerir.

`--out` ile belirtilen rapor dosyası her vaka tamamlandığında yeniden yazılır; tek bir vaka takılırsa tamamlanan vakalar dosyada korunur ve kategorilere göre yeniden çalıştırma sonuçlarıyla birleştirilebilir. Yalnızca normal çıkış tam turun bütünlüğünü temsil eder; toplayıcı hâlâ çıkış kodu ve kayıt tablosu parmak iziyle sonucu geçerli sayar.

Tek tıkla değerlendirme ve belge işleme (ana bilgisayar listesi `~/.config/action/bench.js` dosyasındaki dışa aktarılan dizidedir; yalnızca `--local` çalıştırılırken bu yapılandırma gerekmez):

```sh
./bench/suite/bench/bench.js                        # Tüm ana makineler
./bench/suite/bench/bench.js --local                # Yalnızca yerel makineyi güncelle (varsayılan olarak hostname kullanılır)
./bench/suite/bench/bench.js --local c1             # Yalnızca c1 adlı yerel makinenin önbelleğini güncelle (veya --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # Yalnızca belirtilen ana makineleri yeniden çalıştır ve diğer ana makinelerin mevcut önbelleklerini birleştir
./bench/suite/bench/bench.js --local c1 --offline   # --offline herhangi bir modla birlikte kullanılabilir; S3 yüklemesini atlar ve mevcut SVG bağlantılarını korur
./bench/suite/bench/bench.js --render --offline     # Yalnızca önbelleğe dayanarak grafikleri ve dokümantasyonu yeniden oluştur
```

Her ana bilgisayar bağımsız çalışır: birinin başarısız olması diğerlerini etkilemez; başarısız olan ana bilgisayar, eski sonuçlarla geçerli raporun üzerine yazmaz. Kısmi güncelleme (`--local` / `--host`) varsayılan olarak diğer ana bilgisayarların mevcut önbelleklerini korur ve işleme tamamlandıktan sonra bunları birleştirerek özetler. Linux ana bilgisayarları, `musl` bellek ayırıcısının aktarım hızı verilerini etkilemesini önlemek için kıyaslamayı varsayılan olarak yerel `glibc` (`unknown-linux-gnu`) ile derleyip çalıştırır. Başarısız ana bilgisayar varsa betik, işleme tamamlandıktan sonra başarısızlık nedenlerini listeler ve sıfır olmayan bir kodla çıkar.

## Süreç Seviyesi Kanıtlar

`./tool/perfAudit.js`, kararlı medyanın yanıtlayamadığı kanıtları toplar, çıktıyı `target/perf/<run_id>/<host>/`'a sabitler; çıkışta veya sinyal alında geçici dizini temizler:

```sh
./tool/perfAudit.js hyperfine   # Soğuk başlangıç: net/tcp_conn_rate ve fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` öncelikli olarak `sync; echo 3 > /proc/sys/vm/drop_caches`'i `--prepare` olarak kullanır; çekirdek reddettiğinde daha uzun bir ön ısıtmaya düşer. `asm`, `hio --bench audit_atomic` çıktısını derledikten sonra `objdump` ile belirtilen sembollerin makine kodunu çıkarır (`--package`/`--bench`/`--example` ile hedef değiştirilebilir). `mca`, aynı sembolü `llvm-mca`'ya verip darboğaz tablosu üretir. `strace`, `epoll_wait`/`io_uring_enter`/`read`/`write` gibi sistem çağrılarının sayısını toplar. `--runs` pozitif tam sayı, `--warmup` negatif olmayan tam sayı olarak doğrulanır; `--symbol` virgülle filtrelendikten sonra en az bir sembol kalmalıdır. Sadece gerçekten çalıştırılan alt komutlar ilgili çıktı alt dizinlerini oluşturur. Araç, yerel makinede natif derlemeyi gerektirir; uzak makineler için henüz birleşik bir yönlendirme yoktur, bu betiği SSH üzerinden hedef makinede natif olarak kendiniz çalıştırabilirsiniz (`tool/testRun.js` gibi çalıştırma sarmalayıcıları henüz `perfAudit.js`'e entegre edilmedi, ileride eklenecektir).

## Yükten Bağımsız Birim Başına İş

`./tool/insBench.js`, `perf stat` ile bir senaryonun ne kadar iş yaptığını sayar, ne kadar süre harcadığını ölçmez: komşu süreçler, turbo frekans ve frekanstaki tavanlar `ns_med`'i onlarca yüzde puan kaydırabilir, fakat komut sayısı sabittir. Dolayısıyla "değişiklik gerçekten daha az mı iş yapıyor?" sorusunu bu araçla yanıtlanır; "kullanıcı ne kadar bekliyor?" sorusu için `ns_med` kullanılır.

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` tüm benchmark sürecini kapsar: ısınma, kalibrasyon ve zamanlama örnekleri aynı satırda çalıştırılır; bu nedenle araç `hio_bench`'in örneklem yapısına (`iter`, `lat_iter`, `retry_cnt`) göre sürecin fiilen işlediği birim sayısını yeniden oluşturur ve mesaj başına (veya bayt, işlem başına) komut, döngü, dalış, dalış yanılgısı ve L1 önbellek kaçırma sayısına dönüştürür. `--repeat` medyan alır ve tekrarlama arası varyasyon katsayısını verir; aynı derlemede komut sayısının tekrarlama ölçüm varyasyonu çok küçüktür, oturum arası kalibrasyon merdiveni oranı farklı olduğundan bir miktar sistem sapması olur. `--base`, taban ve güncel ikiliyi tur bazında dönüşümlü ölçer; tek tur sıralı çalıştırmadan daha dayanıklıdır.

`--check`, yerleşik kendi kendine doğrulamayı çalıştırır. Yön: `TypedSelect`, `Select`'in tip kabuğudur; iki satırın birim başına talimat sayısı tolerans dahilinde aynı olmalıdır; seçici uyandırma yolu optimize edildikten sonra, talimat sayısı ve döngü sayısı aynı oranda düşmeli ve `ns_med` değişimiyle aynı yönde olmalıdır.

Bench filtresi varsayılan olarak alt dize eşleşmesi, sayaç süreç seviyesinde olduğundan tek satır ölçülür: çoklu satır isabetinde araç otomatik olarak `--exact` ile yeniden dener, yine seçilemezse hata verir, seyreltilmiş yanlış sayı yerine. `perf_event_paranoid` aşırı yüksekse yine hata koduyla çıkar, sessizce 0 dönmez.

## Metrikler

Her kayıt, bir partinin örneklem penceresini doldurana kadar iterasyon sayısını kalibre eder, ardından on beş örnek zamanlar; raporda ortaç, ortaç mutlak sapma, P05, P95 ve ayrı 128 tekli işlem sondajından elde edilen P50 / P99 / P999 kuyruk gecikmeleri verilir; tek işlem platform saat granülerinden kısa ise, sondaj otomatik olarak bir partideki birkaç işlem üzerinde zamanlayıp çevirir, toplu `lat_iter` olarak kaydedilir, nanosaniye düzeyi işlemlerin 0'a çakılmasını önler. Sabit parti senaryoları (tüm dosya taraması gibi) tek işlem olarak bölünemediğinden, tüm parti örneklerinin üst kuyruğu kullanılır ve alanlar tam bırakılır (`lat_iter` 0 olarak). Geçirgenlik `Work` birimiyle verilir: bayt satırı bant genişliği, mesaj satırı msg/s, işlem satırı sahte bayt hızı vermez. Örneklerin mutlak sapması ortaçtan %10'u aşarsa veya P95 ortaçtan 1.5 katı fazlaysa (geçici duraklama), en fazla iki tekrar grubu ölçülür ve dağılımı daha dar olan seçilir; tekrar sayısı satırla birlikte kaydedilir, paylaşılan makinenin anlık işgali özeti kirletmesin. Aynı senaryoda birden fazla hio uygulaması kayıtlıysa, özet en hızlısını en iyi rakiple karşılaştırır. İlerleme standart hata üzerinden, standart çıktı toplayıcı için saf JSON olarak kalır.

Çekirde arası engelleyen kanal senaryosunda iş parçacığı zamanlama yetkisi işletim sisteminin elindedir; aynı derleme istikrarlı biçimde iki farklı uyandırma kalıbına oturabilir ve tek tur medyanı buna bağlı olarak kat kat değişir. 2 katın altındaki farklar için tek tur üzerinden kesin hükme varılmamalıdır; tekrarlı ölçüm yapılmalı veya `--sec` değeri arttırılıp ardından karşılaştırma yapılmalıdır.

${ ./bench/detail.md }
