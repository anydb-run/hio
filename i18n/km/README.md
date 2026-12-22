# hio

រុនទីមកអាសុង ម៉ែម៉ូរីទាប មួយធានីក្នុងមួយខ្សែសរសេរកូដ ឆ្លងតាមផ្លាតកម្មវិធី ដែលបានរចនាឡើងសម្រាប់ម៉ាស៊ីនរក្សាទុកទិន្នន័យ និងការដឹកជញ្ជូនបណ្តាញច្រើនផ្លូវ។

ខ្សែសរសេរកូដដំណើរការនីមួយៗ ដំណើរការឯករាជ្យពង្រាយព្រឹត្តិករណីផ្ទាល់ខ្លួន និងអាងរក្សាទុកម៉ែម៉ូរី ផ្លូវក្តៅលុបបំបាត់សកម្មភាពអាតូមិក និងការប្រជែងលោក ហើយស្វ័យប្រវត្តិបញ្ជើញម៉ែម៉ូរីរូបរាងសរីរាង្គទទេទៅប្រព័ន្ធរដ្ឋប្រាកបប្រាស់ បន្ទាប់ពីកំពូលអត្រាចម្លើងច្រើនថយចុះ។

## ការវាយតម្លៃផលិតភាព

ប្រមូលផលដើមបទលើឧបករណ៍ពិត 11 គ្រឿង ប្រៀបធៀបលើឧបករណ៍ដូចគ្នាជាមួយ `tokio` `smol` `compio` `monoio` និងវេស្ដារី channel queue និង buffer bytes ផ្សេងៗ គ្របដណ្តប់លើ Linux (x86_64, aarch64) macOS និង Windows សរុបមាន 103 ករណីអាចប្រៀបធៀប។ មធ្យមធរណីមាត្រនៃអត្រាព្រលានចម្រើនសម្រាប់គ្រប់ករណីគឺ ×1.4 (ធៀបជាង 1 មានន័យថា hio លឿនជាង)៖

| ផ្លាតហ្វរម | ចំនួនម៉ាស៊ីន | មធ្យមធរណីមាត្រផលធៀបល្បឿន |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

បច្ចេកវិទ្យាសមកាលកម្ម（×6.6）、ការបកស្រាយឈ្មោះដែន（×4.4）、ម៉ោងវេលា（×3.8）、សញ្ញា（×3）និងការបង្កើតតាសក្នុងស៊េរី（×2.6）នាំមុខ បំពង់ បណ្ដាញ និងក្លាយ៉ងស្នើសុំបានតាមទាន់ស្តង់ដារវាយតម្លៃ（×1） មានតែតារាងស្លត（×0.7）ប៉ុណ្ណោះដែលនៅតែតាម កំណត់ត្រាការកែលម្អស្ថិតនៅក្នុង [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo)។ សង្ខេបតាមប្រភេទ ការប្រៀបធៀបតាមស្ថានការណ៍ និងព័ត៌មានលម្អិតតាមម៉ាស៊ីន មើល [របាយការណ៍វាយតម្លៃ](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md)។

## លក្ខណៈសំខាន់

- ការរៀបចំមួយស្កូរ៖ ក្បាលទំហាន់មានការរាប់តម្រង់ 56 បាយត, ម្លិះត្រៀមខ្លួនថេរ 2 KB ដ៏សម្របសម្រួលជាមួយលីសខ្វើលចូលជិត, កង់ពេលវេលាប្រឡាក់ផែនរូប 4 KB, អង្គរចង់មួយស្កូរក្រោម 64 KB, ផ្លូវក្តៅគ្មានបញ្ញាអតូមិក។
- ការយកឡើងវិញទំព័ររូបវន្តដោយបត់បែន៖ តារាងស្លតប៊ីតម៉ាបពីរស្រទាប់សម្រាប់ទំព័ររងទំហំ 4 KB និង `PagedGenSlab` ដែលគ្មានលក្ខណៈកំណត់ រួមគ្នាជាមួយដែនក្រោមតាមជំនាន់ដែលកើនឡើងជាបន្តបន្ទាប់ ដើម្បីទប់ទល់នឹងការត្រូវគ្នាខុស ប៉ូលស្តុកបំពេញសម្រាប់ការតម្រឹមទំព័រប្រាំកម្រិតនឹងដោះទំនិញវិញនូវអង្គចងចាំរូបវន្តដោយស្វ័យប្រវត្តិតាមកម្រិតទឹករំកិល ដោយសហការជាមួយម៉ូឌុល `idle` របស់ `hio_tcp` តភ្ជាប់ TCP ដែលស្ងប់ស្ងាត់ចំនួន 20,000 លើ Linux ប្រើប្រាស់អង្គចងចាំ heap ត្រឹមតែ 15 បៃត៍ក្នុងមួយតភ្ជាប់（311.2 KiB អង្គចងចាំ heap សរុប មើលលម្អិត [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) និង [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)）។
- ដំណើរការកម្មវិធីបើក native សម្រាប់គ្រប់មូលដ្ឋាន៖ Linux ប្រើ `io_uring` ជាលំនាំដើមនៅ kernel ទំនើប (5.1+) រក្សា kernel offload, ហើយត្រឡប់ទៅ `epoll` ដោយស្វ័យប្រវត្តិក្នុង kernel ចាស់ ឬកុងទឺណែរមានកម្រិត; អាចកំណត់តាម `RuntimeBuilder::backend` / `Backend` ឬ `HIO_LINUX_BACKEND`, ហើយស្វែងរក backend ពិតជាក់ស្តែងតាម `Runtime::backend()`; macOS តម្រូវឱ្យសមស្របនឹងកម្រិតសេវា core ធំ/តូច និង tips អំពី byte ព្រឹត្តិការណ៍; Windows រួមបញ្ចូល 0-byte liveness probe និង ring I/O មិនប្រើ thread។ មូលដ្ឋាននីមួយៗបែងចែកជា package ដាច់ដោយខ្លួនឯង ហើយ compile ដាច់ដោយខ្លួនឯង។
- ការតម្រូវឱ្យសមស្របតាមមូលដ្ឋាន៖ នៅពេល build រកឃើញ low power, cgroup CPU quota និង NUMA local node, ប្តូរទៅប្រើ interrupt wait ដោយស្វ័យប្រវត្តិ, ជៀសវាង kernel polling thread ហើយបែងចែក ring queue នៅ local node; blocking thread ត្រូវបានបង្វាក់ចុះតាមមូលដ្ឋាន (macOS background service level, Windows EcoQoS, Linux កំណត់ទៅ energy-efficient core set), អាច override ដោយ `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`។
- ការបំបែកសមត្ថភាពតាមបណ្ដោយឯករាជ្យ៖ គ្រឹះបណ្ដាញ ការផ្ទេរលំហូរ ដាតាហ្គ្រាម សូកែតដែនក្នុងម៉ាស៊ីន ការអាននិងសរសេរឯកសារ ការបកស្រាយឈ្មោះដែន ការផ្ទេរដោយមានការអ៊ិនគ្រីប ការបង្ហាប់មាតិកា និងការស្នើសុំហ៊ីពើតិចស្ទ័រ ត្រូវបានបំបែកពីគ្នា អាចបើកមុខងារតាមតម្រូវការ ម៉ូឌុលដែលមិនត្រូវបានបើកនឹងមិនបង្កការចំណាយក្នុងការកុំប៊ីលទេ។
- ការជួលម្ចាស់កម្មវិធីសុទ្ធនាម៖ គ្រាដទាំងអស់ផ្អែកលើការជួលម្ចាស់កម្មវិធី និងគំរូគ្មានចម្លងទំព័រសម្រគម, កម្លាំងអ៊ែនក្រៀងប្រើការប្រែសម្រួលឥតគិតថ្លៃគ្មានរងកម្មវិធីពីរ និងគាំទ្រដកចេញពីក្រណាត, ម៉ាស៊ីនស្នើសុំប្រើគន្លឹះស្ថានីសម្តើង និងការស្កេនវិចង្គត់ទំទង់កម្រិតពាក្យ។

## រចនាសាមញ្ញម៉ូឌុលស្តុកស្តា

ផ្ទៃការងារចាត់ជាស្រទាប់តាមទិសដៅនៃភាពពឹងផ្អែក៖ សិទ្ធិកិច្ច មូលដ្ឋាន មូលដ្ឋាន POSIX ផ្នែកខាងក្រោយ ការកំណត់ពេលវេលា វិស័យ និងពិធីការ កម្មវិធី ទ្វារចូល ព្រមទាំងមានឈុតវាយតម្លៃឆ្លងកាត់បរិយាកាសដំណើរការផង។ រាល់ស្រទាប់ពឹងផ្អែកតែលើស្រទាប់ខាងក្រោមប៉ុណ្ណោះ សមាជិកនីមួយៗអាចចេញផ្សាយដោយឯករាជ្យ។

1. ក្រទមន្ទាត់៖ `hio_trait` (protocol បំបែក buffer, តុបតាំង hardware, រំលើក cross-core និង orthogonal driver trait)។
2. ក្រមូលដ្ឋាន៖ `hio_slab` (intrusive linked list និង micro page slot table), `hio_buf` (raw pointer បំបែក, non-atomic slice buffer, 5 កម្រិត memory pool និង general-purpose stream combinator), `hio_queue` (cross-process lock-free shared memory ring, sequence lock slot table និង address wait synchronization)។
3. ក្រាម POSIX មូលដ្ឋាន៖ `hio_posix` (ក្របខ័ណ្ឌ POSIX ដែល backend Linux និង macOS ចែករំលែក) `hio_linux_sys` (ឯកតានិទ្ធិប្រព័ន្ធដែល event loop Linux ទាំងពីរចែករំលែក) `hio_fsblock` (file engine បណ្តាប់ បង្កើត file driver forwarding ដោយ `fs_driver_impl!`) `hio_reactor` (readiness engine ដែល event loop POSIX ទាំងពីរចែករំលែក បង្កើត socket driver forwarding ដោយ `tcp_driver_impl!` `udp_driver_impl!` `net_driver_impl!` និង `uds_driver_impl!`)។
4. ក្រាមខាងក្រោយ៖ `hio_uring` (តភ្ជាប់ `io_uring` ring ដោយផ្ទាល់ ឥតក្របខ័ណ្ឌ multi-shot waiter ចែករំលែក state machine `multishot`) `hio_linux` (auto-adaptation `io_uring` និង `epoll`) `hio_epoll` `hio_mac` `hio_win` backend សាកល្បង chaos ដាក់ជាក់លាក់ខាង memory `hio_mock` និង bare-metal backend `hio_bare`។ Socket និង file driver នៃ `hio_epoll` និង `hio_mac` ត្រូវបានបង្កើតដោយ macro នៃក្រាមមូលដ្ឋាន រក្សាតែ event loop public handle និង platform system call។
5. ក្រស្ថិតិទិស័យ៖ `hio_exec` (single-core event loop និង lazy-start blocking pool), `hio_sync` (stack-inline zero-heap-allocation synchronization primitive), `hio_mesh` (lazy-allocation cross-core channel mesh តាមតម្រូវការ), `hio_chan` (blocking និង asynchronous lock-free channel)។
6. ស្រទាប់ដែននិងពិធីការ៖ `hio_signal`、`hio_net`、`hio_tcp`、`hio_udp`、`hio_uds`、`hio_fs`、`hio_dns`、`hio_tls` និង `hio_req` ព្រមទាំង `hio_http_base` ដែលក្លាយ៉ងនិងម៉ាស៊ីនមេចែករំលែករួមគ្នា（វេនាគមវិជ្ជាវាលរួមរបស់ HTTP/1.1、HTTP/2 និង HTTP/3、Huffman និងលេខខ្លីតាមប្រូហ្វិក）、「hio_compress」（ការចរចា `Accept-Encoding` តាម RFC 9110、កិច្ចសន្យាអ៊ិនគូដ/ឌិកូដដែលគ្មាន `dyn` និងការអនុវត្ត Zstandard/Brotli/gzip）、「hio_h2」（HPACK、ការអ៊ិនគូដ/ឌិកូដហ្វ្រេមតាម RFC 9113 និងកាតស្ទូចប្រចាំជំនាន់សម្រាប់ការផ្សព្វផ្សាយតាមស្នូលតែមួយ） និង `hio_http1`（ការស្កេនបៃត់បញ្ជាដោយ SIMD、តារាង token តាម RFC 9110、ការបំបែកខ្សែវាល、បង្អួចអានជាមុន និងការឌិកូដ chunked）។
7. ស្រទាប់អនុវត្ត៖ `hio_srv`（ម៉ាស៊ីនមេ HTTP/1.1、HTTP/2 និង HTTP/3）、「hio_srv_mw」（មីដលវែរ HTTP ទូទៅ៖ IP ក្លាយ៉ងដែលអាចទុកចិត្តបាន、CORS、ការដាក់ដែនទំហំខ្លឹមសារស្នើសុំ និងរយៈពេលស្នើសុំ）、「hio_restart」（ការប្រគល់ត្រួតពិនិត្យដោយគ្មានការផ្អាក និងការបែងចែកតាម eBPF）、「hio_quic」（ការផ្ទេរ QUIC）、「hio_quic_dcid」（ការរៀបចំលំនឹង ID តភ្ជាប់គោលដៅ QUIC សម្រាប់ស្តេកស្ថានីយប្រើប្រាស់ និងការបញ្ជាផ្លូវឡើងវិញតាម eBPF ចែករំលែក）、「hio_h3」（HTTP/3 និង QPACK）、「hio_cert」（កាស្សែតវិញ្ញាបនបត្រឌីណាមិកសម្រាប់ស្នូលតែមួយ） និង `hio_cert_trait`（កិច្ចសន្យាផ្ទុកវិញ្ញាបនបត្រ）។

8. ស្រទាប់ facade៖ `hio_macro` (procedural macro គ្មាន dependency ប្រើ stdlib សុទ្ធ) និង facade static ផែសំណងកំពូល `hio` (ឈ្មោះ package និងឈ្មោះ library មួយដ៏ `hio`, សញ្ញា tuning និង wiring ខាងក្នុងត្រូវបានសម្ងាត់ដោយ `#[doc(hidden)]`)។
9. កម្មវិធីវិភាគ៖ `hio_bench` (ស្តង់ដារសមត្ថភាពឆ្លងរ៉ាណាយម) និង `hio_bench_mem` (ចម្បតិភាព memory តំណភ្ជាប់ទទួលទុកក្នុងដំណើរការបែងចែក)។

ស្នូល RPC、ឧបករណ៍ Cookie ឧបករណ៍ និងឧបករណ៍ពិន្ទយកកូដបញ្ជាក់ ព្រមទាំងឧបករណ៍បង្កើតកូដដែលគ្មានម៉ាក្រូ ត្រូវបានបំបែកទៅក្នុងឃ្លាំងឯករាជ្យ [hix](https://atomgit.com/net3/hix)（`hix`、`hix_cookie`、`hix_captcha`、`higen`） បរិយាកាសដំណើរការរបស់កម្មវិធីរុករកស្ថិតនៅ `@i18n.site/icode`។ នៅពេលកសាងឃ្លាំងទាំងពីរពីកូដប្រភពមួយក្នុងពេលតែមួយ ត្រូវប្រមូល `hix` ទៅក្នុងថតកម្រិតដូចគ្នានឹងឃ្លាំងនេះ（`../hix`） ប្រសិនបើត្រូវការត្រឹមតែប្រើ crate ដែលបានចេញផ្សាយ ត្រូវដាក់ឱ្យពឹងផ្អែកលើបរិយាកាសដំណើរការនេះតាមកំណែ ដោយមិនចាំបាច់ប្រមូលកូដប្រភពទេ។

## ការប្រើប្រាស់ និងឯកសារ

ការបែងចែកការងារ និងការវិវត្តន៍សាជីវកម្ម សូមមើល [issue](https://atomgit.com/anydb/hio/tree/main/issue)។ ឈ្មោះខ្នាតរបស់ខ្នាតមុខស្នាមគឺ `hio` ហើយឈ្មោះបណ្ណាគារគឺ `hio`។

ផ្ទាំងមុខបើកប្រើ `macro`、`epoll` និង `uring` ជាធម្មតា ឧទាហរណ៍ស្នូលតែមួយខាងក្រោមត្រូវបើកមុខងារ `req`（ដែលនាំមកជាបន្តបន្ទាប់ `tcp`、`dns`、`tls`、`fs` និងការបង្ហាប់ `zstd`/`br`/`gzip` ពេញលេញ） ខណៈឧទាហរណ៍ស្នូលច្រើនត្រូវបើក `tcp`។

នៅពេលបើក `srv` ឬ `req` ផ្ទាំងមុខនឹងតភ្ជាប់ការបង្ហាប់តាមអាល់ហ្គរីទឹមបីជាដើម ប្រសិនបើត្រូវការរក្សាតែអាល់ហ្គរីទឹមតែមួយ អាចប្រើស្លាយស៍ `compress-zstd`、`compress-br` ឬ `compress-gzip` ប្រសិនបើត្រូវការត្រឹមតែការចរចានិងកិច្ចសន្យា（ដោយមិនតភ្ជាប់ឧបករណ៍អ៊ិនគូដ/ឌិកូដណាមួយ） ត្រូវប្រើ `compress`។

ផ្ទាំងមុខក៏បង្ហាញជាសាធារណៈផងដែរ `hio::slab` តារាងស្លតទូទៅ、「hio::http」វេនាគមវិជ្ជានិងការអ៊ិនគូដ/ឌិកូដទម្រង់ខ្សែ、「hio::compress」កិច្ចសន្យាកូដមាតិកា（`Encoding`、`Codec`、`CodecChain`、`DecodeLimit` និងការកំណត់រចនាសម្ព័ន្ធសម្រាប់អាល់ហ្គរីទឹមនីមួយៗ） និង `hio::mock` ខាងក្រោយសម្រាប់ការធ្វើតេស្តដែលផ្តល់លទ្ធផលដាច់ជាប់ ការអនុវត្តពិធីការនិងការធ្វើតេស្តអាចយកមកប្រើឡើងវិញដោយផ្ទាល់ ដោយមិនចាំបាច់តភ្ជាប់ទៅកញ្ចប់ស្រទាប់ក្រោមផ្ទាល់ទេ។

ឧទាហរណ៍ដំណើរការអប្បបរមាមួយខ្សែសរសេរកូដ៖

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // បង្កើត client ហើយដាក់ HTTPS request អាន response body ពេញលេញ
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### អ៊ីនទ័ររហ័ស

មមាមប្រាស់ facade `hio::tcp` បានបន្ថែមមមាមប្រាស់សម្រួលក្នុងដើមនៃ core បច្ចុប្បន្ន ដើម្បីកុំត្រូវបង្កើត `NetCore` ដោយដៃ៖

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

- `listen` / `listen_reused`៖ បំពង់អាសយយុតា listen នៅ core runtime បច្ចុប្បន្ន, អង្គភាពទីពីរបើកការប្រើប្រាស់វិញអាសយយុតា។
- `connect`៖ ភ្ជាប់អាសយយុតាចំនួន។
- `connect_host` (ត្រូវការ feature `dns`): IP literal ភ្ជាប់ផ្ទាល់; ឈ្មោះ domain បែង A/AAAA វេន-វេន ហើយប្រកប race ម៉ូតខុសគ្នាសម្រាប់រាល់ address, family ខូច ឬ address ដាច់បាត់បង់តែផ្នែកតូចមួយ RTT ប៉ុណ្ណោះ។
- `hio::current_resolver` / `hio::try_current_resolver`: ទទួល resolver ក្នុង thread នៃ core បច្ចុប្បន្ន។

អ៊ីនទ័ររហ័សខាង buffer និង file:

- `hio::buf::ReadRentExt::append(buf)`៖ អានចូលផ្ទាល់ក្នុងតម្ថកម្រាស់ដែលនៅសល់នៃ `Vec` ហើយពង្រីកប្រវែង, ពេលតម្ថកម្រាស់ទទេស្មើ 0 ត្រឡប់ `Ok(0)`, មិនបង្កើតការចែកចាយកណ្ដាល។
- `AsyncWriteAtRent::write_at(&self, buf, off)`៖ write ត្រឹមត្រូវប្តូរទៅ receiver រួម, backend ប្រកាសតាម offset ច្បាស់លាស, write ច្រើននៃ interval មិនដាក់បង្វ្ញអាចនៅក្នុងសំណង់ពេលតែមួយ។

ឧទាហរណ៍ស្តាប់ឆ្លុះចម្រាស ច្រើនខ្សែសរសេរកូដ (គ្មានការខ្ពស់ក្របដ្យូងឆ្លងខ្សែសរសេរកូដ)៖

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // bind និង reuse listen address
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // ទទួល window ដែល managed រួចសរសេរត្រឡប់វិញដដែល (`write` ប្រើ zero-copy សម្របខ្លួនតាមទំហំ payload)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
