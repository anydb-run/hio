# hio

ပလက်ဖောင်းအားလုံးတွင် သုံးနိုင်သော၊ core တစ်ခုလျှင် thread တစ်ခုတည်း၊ memory နည်းလွှာ async runtime ဖြစ်ပြီး storage engine နှင့် multi-path network transport အတွက် အထူးဒီဇင်နယ်ထားသည်။

execution core တစ်ခုစီသည် private event loop နှင့် memory pool ကို အသီးသီး run လုပ်ပြီး hot path တွင် atomic operation နှင့် lock contention ကို ပယ်ဖျက်ကာ high concurrency peak ပြီးသွားချင်း OS သို့ idle physical memory ကို auto return ပြန်လွှတ်သည်။

## စွမ်းဆောင်ရည် benchmark

Physical machine ၁၁ ခုအပေါ် native compile လုပ်ပြီး `tokio`၊ `smol`၊ `compio`၊ `monoio` နှင့် channel၊ queue၊ byte buffer library များနဲ့ တူညီသော machine ပေါ်မှာ compare လုပ်ထားပါတယ်။ Linux (x86_64၊ aarch64)၊ macOS နှင့် Windows ကို ဖြည့်အားထုတ်ပြီး စုစုပေါင်း compare လုပ်နိုင်တဲ့ scenario ၁၀၃ ခု ရှိပါတယ်။ Scenario အားလုံး၏ geometric mean speedup ratio မှာ ×1.4 (၁ ထက်ကြီးရင် hio ပိုမြန်တာ) ဖြစ်ပါတယ်။

| Platform | Host အရေအတွက် | Geometric mean speedup |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

ညီညွှတ်မှုမူဘောင်များ (×6.6)၊ ဒိုမိန်းအမည်ဖြေရှင်းမှု (×4.4)၊ တိုမာများ (×3.8)၊ အချက်ပြများ (×3) နှင့် တာဝန်ပေါင်းသင်းမှု (×2.6) တို့က ဦးဆောင်နေပြီး၊ ချန်နယ်၊ ကွန်ရက်နှင့် တောင်းဆိုမှုကလိုင်းတို့မှာ အခြေခံမှတ်တန်းနှင့် ညီမျှသွားပြီ (×1)။ စလော့ဇယား (×0.7) သာ ဆက်လက်နောက်ကျနေဆဲဖြစ်ပြီး၊ တိုးတက်မှုမှတ်တမ်းများကို [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo) တွင် ဖော်ပြထားသည်။ အမျိုးအစားခွဲခြမ်းစုစည်းမှု၊ အခြေအနေအလိုက်နှိုင်းယှဉ်ချက်နှင့် စက်အလိုက်အသေးစိတ်အချက်အလက်များကို [အကဲဖြတ်အစီရင်ခံစာ](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md) တွင် ကြည့်ပါ။

## အဓိကအင်္ဂါရုများ

- တစ်ကောရ် scheduling: 56-byte offset counting task header, 2 KB fixed ready ring နှင့် intrusive overflow linked list, 4 KB bitmap hierarchical timer wheel; တစ်ကောရ် resident memory 64 KB မျော်ကွာသည်၊ hot path တွင် atomic instruction လုံးဝမပါ။
- ရုပ်ပိုင်းဆိုင်ရာစာမျက်နှာများကိုပျော့ရပ်ခံစွမ်းအားဖြင့်ပြန်လည်ရယူခြင်း—4 KB မိုက်ခရိုစာမျက်နှာအတွက်နှစ်အလွှာဘစ်မက်ပ်စလော့ဇယားနှင့်သုညခွဲခြားမှု `PagedGenSlab` တို့ကိုတစ်သမတ်တည်းမျိုးဆက်အနိမ့်ဆုံးတန်ဖိုးဖြင့်တွဲဖက်သုံးကာမှားယွင်းတိုက်မိမှုကိုကာကွယ်သည်။ စာမျက်နှာတန်းညှိမှုအဆင့်ငါးဆင့်ရှိဘွဖာပူးတွင်ရွေ့လျားနေသောရေမျက်နှာအတိုင်းအတာအရရုပ်ပိုင်းဆိုင်ရာမှတ်ဉာဏ်ကိုအလိုအလျောက်ပြန်လည်အပ်နှံသည်။ `hio_tcp` ၏ `idle` မော်ဂျူးနှင့်တွဲဖက်အသုံးပြုသောအခါ Linux ပေါ်ရှိအသုံးမပြုသည့် TCP ချိတ်ဆက်မှု 20,000 ခုတွင်ချိတ်ဆက်မှုတစ်ခုစီ၏ heap အသုံးပြုမှုသည် 15 ဘိုက်သာဖြစ်သည် (စုစုပေါင်း heap မှတ်ဉာဏ် 311.2 KiB၊ အသေးစိတ်အချက်အလက်များအတွက် [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) နှင့် [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem) ကိုကြည့်ပါ)။
- platform အားလုံး native driver: Linux သည် modern kernel (5.1+) တွင် default အဖြစ် `io_uring` ကို အသုံးပြုပြီး kernel offload ကို ထိန်းသိမ်းထားသည်၊ old kernel သို့မဟုတ် restricted container တွင် `epoll` သို့ အလိုအလျောက် fallback လုပ်သည်၊ `RuntimeBuilder::backend` / `Backend` သို့မဟုတ် `HIO_LINUX_BACKEND` ဖင့် specify လုပ်နိုင်ပြီး၊ `Runtime::backend()` ဖင့် actual backend ကို query လုပ်နိုင်သည်။ macOS သည် big.LITTLE core service level နှင့် event byte hint ကို adapt လုပ်ထားပြီး၊ Windows သည် zero-byte liveness probe နှင့် threadless I/O ring ကို integrate လုပ်ထားသည်။ Platform တစ်ခုချင်းစီကို independent package ဖင့် isolated compile လုပ်သည်။
- Platform အလိုအလျောက် tune လုပ်ခြင်း: build လုပ်သည့်အခါ low-power၊ cgroup CPU quota နှင့် NUMA local node ကို detect လုပ်ပြီး၊ အလိုအလျောက် interrupt wait သို့ ပြောင်းသုံး၊ kernel polling thread မဖြစ်ပေါ်အောင် ကာကွယ်ပြီး local node တွင် ring queue ကို allocate လုပ်သည်။ Blocking thread ကို platform အလိုက် degrade လုပ်သည် (macOS background service level၊ Windows EcoQoS၊ Linux efficiency core set သို့ limit)၊ `HIO_LOW_POWER`၊ `HIO_CGROUP_CPU_QUOTA`၊ `HIO_NO_NUMA_LOCAL` ဖင့် override လုပ်နိုင်သည်။
- စွမ်းရည်များကိုအပြန်အလှန်မသက်ရောက်စေဘဲအပိုင်းခွဲခြား—ကွန်ရက်အခြေခံ၊ စီးဆင်းမှုပို့ဆောင်မှု၊ ဒေတာဂရမ်၊ ဒေသတွင်းဆော့ကက်၊ ဖိုင်ဖတ်ရေး၊ ဒိုမိန်းအမည်ဖြေရှင်းမှု၊ ကြောင်စာပို့ဆောင်မှု၊ အကြောင်းအရာဖိသိပ်ခြင်းနှင့်ဟိုက်ပါတက်စ်တောင်းဆိုမှုတို့ကိုတစ်ခုနှင့်တစ်ခုသီးခြားခွဲထားသည်။ လိုအပ်သည့်လက္ခဏာများကိုသာဖွင့်သုံးနိုင်ပြီးမဖွင့်ထားသောမော်ဂျူးများတွင်ကုဒ်ဖွဲ့စည်းမှုကုန်ကျစရိတ်သုညဖြစ်သည်။
- Pure ownership borrowing - full-stack ownership borrowing + managed window zero-copy model၊ encrypted stream သည် double buffer မသုံးဘဲ in-place encryption/decryption + kernel offloading support၊ request engine သည် inline site key + word-width vector scanning သုံး။

## ပိုင်းခြားထားသော ပက်ကေ့ဂျ်ဖွဲ့စည်းပုံ

Workspace သည် dependency direction အရ အလွှာခွဲထားသည်: contract၊ foundation၊ POSIX base၊ backend၊ scheduling၊ domain နှင့် protocol၊ application၊ facade၊ ထို့ပြင် cross-runtime benchmark suite။ အလွှာတိုင်း အောက်က အလွှာကိုသာ dependency ရှိပြီး၊ နှစ်သက်သူတစ်ဦတစ်ဦ သီးခြား publish လုပ်နိုင်သည်။

1. Contract layer: `hio_trait` (buffer decomposition protocol၊ hardware topology၊ cross-core wakeup နှင့် orthogonal driver traits)။
2. Foundation layer: `hio_slab` (intrusive linked list နှင့် micro-page slot table)၊ `hio_buf` (raw pointer decomposition၊ non-atomic slice buffer၊ five-tier memory pool နှင့် generic stream combinator)၊ `hio_queue` (cross-process lock-free shared memory ring၊ sequence lock slot table နှင့် address wait synchronization)။
3. POSIX အခြေခံအရည်: `hio_posix` (Linux နှင့် macOS backend များ ချိတ်ဆက်သုံးသော POSIX wrapper), `hio_linux_sys` (Linux event loop နှစ်ခု ချိတ်ဆက်သုံးသော system primitive များ), `hio_fsblock` (blocking file engine၊ `fs_driver_impl!` ဖြင့် file driver forwarding ကို ဖန်တီးပေးသည်), `hio_reactor` (POSIX event loop နှစ်ခု ချိတ်ဆက်သုံးသော readiness engine၊ `tcp_driver_impl!`၊ `udp_driver_impl!`၊ `net_driver_impl!` နှင့် `uds_driver_impl!` ဖြင့် socket driver forwarding ကို ဖန်တီးပေးသည်)။
4. Backend အရည်: `hio_uring` (wrapper မပါဘဲ `io_uring` ring ကို တိုက်ရိုက်ချိတ်ဆက်သည်၊ multi-shot waiter များက `multishot` state machine ကို ချိတ်ဆက်သုံးသည်), `hio_linux` (`io_uring` နှင့် `epoll` ကို အလိုအလျောက် ချိန်ညှိပေးသည်), `hio_epoll`, `hio_mac`, `hio_win`, pure-memory deterministic chaos test backend `hio_mock` နှင့် bare-metal backend `hio_bare`။ `hio_epoll` နှင့် `hio_mac` ၏ socket နှင့် file driver များကို အခြေခံအရည် macro များဖြင့် ဖန်တီးပေးပြီး၊ event loop၊ public handle များနှင့် platform system call များသာ ချန်ထားသည်။
5. Scheduling layer: `hio_exec` (single-core event loop နှင့် lazy-start blocking pool)၊ `hio_sync` (stack inline zero-heap-allocation sync primitives)၊ `hio_mesh` (on-demand lazy-allocated cross-core channel mesh)၊ `hio_chan` (blocking နှင့် async lock-free channel)။
6. နယ်ပယ်နှင့်ပရိုတိုကိုအလွှာ—`hio_signal`၊ `hio_net`၊ `hio_tcp`၊ `hio_udp`၊ `hio_uds`၊ `hio_fs`၊ `hio_dns`၊ `hio_tls` နှင့် `hio_req` တို့အပြင်ကလိုင်းနှင့်ဆာဗာတို့အတူတကွအသုံးပြုသည့် `hio_http_base` (HTTP/1.1၊ HTTP/2 နှင့် HTTP/3 တို့တွင်အတူတကွအသုံးပြုသောဖီးလ်ဂရမ်မာ၊ Huffman နှင့်ဦးစွာကိန်းများ)၊ `hio_compress` (RFC 9110 `Accept-Encoding` သဘောတူညီမှု၊ `dyn` သုံးစွဲမှုမရှိသောကုဒ်ဖွင့်/ပိတ်စာချုပ်နှင့် Zstandard/Brotli/gzip အကောင်အထည်ဖော်မှု)၊ `hio_h2` (HPACK၊ RFC 9113 ဖရိမ်ကုဒ်ဖွင့်/ပိတ်မှုနှင့်ကိုယ်တစ်ခုတည်းမျိုးဆက်အဆင့်ဖြန့်ဝေမှုဂိတ်) နှင့် `hio_http1` (SIMD ထိန်းချုပ်ဘိုက်စကင်၊ RFC 9110 token ဇယား၊ ဖီးလ်နှင့်မျဉ်းခွဲခြမ်းမှု၊ ကြိုတင်ဖတ်ရှုမှုပြတင်းပေါက်နှင့် chunked ကုဒ်ဖွင့်မှု) တို့ပါဝင်သည်။
7. အသုံးပြုသူအလွှာ—`hio_srv` (HTTP/1.1၊ HTTP/2 နှင့် HTTP/3 ဆာဗာ)၊ `hio_srv_mw` (ယေဘုယျ HTTP အလယ်အလတ်ဝဲ—ယုံကြည်စိတ်ချရသောကလိုင်း IP၊ CORS၊ တောင်းဆိုမှုအကြောင်းအရာအရွယ်အစားကန့်သတ်ချက်နှင့်တောင်းဆိုမှုကြာချိန်)၊ `hio_restart` (အတားအဆီးမဲ့လေ့လာစောင့်ကြည့်မှုလွှဲပြောင်းခြင်းနှင့် eBPF ခွဲဝေပို့ဆောင်မှု)၊ `hio_quic` (QUIC ပို့ဆောင်မှု)၊ `hio_quic_dcid` (QUIC ပစ်မှတ်ချိတ်ဆက်မှု ID ဖွဲ့စည်းပုံ၊ အသုံးပြုသူအဆင့်စတက်နှင့် eBPF ပြန်လည်စတင်မှုလမ်းကြောင်းရွေးချယ်မှုတို့အတူတကွအသုံးပြုရန်)၊ `hio_h3` (HTTP/3 နှင့် QPACK)၊ `hio_cert` (ကိုယ်တစ်ခုတည်းဒိုင်းနမစ်ဝေဠ္ဍီကာကွယ်ရေးစာရွက်သိုလှောင်မှု) နှင့် `hio_cert_trait` (ဝေဠ္ဍီကာကွယ်ရေးစာရွက်တင်သွင်းမှုစာချုပ်) တို့ပါဝင်သည်။

8. Facade layer: `hio_macro` (pure stdlib zero-dependency procedural macro) နှင့် top-level static assembly facade `hio` (package name နှင့် library name အားလုံး `hio`၊ internal tuning နှင့် wiring symbols တွေကို `#[doc(hidden)]` ဖြင့် အပိတ်အပေါက် ပြုလုပ်ထားသည်)။
9. Evaluation suite: `hio_bench` (cross-runtime performance benchmark) နှင့် `hio_bench_mem` (isolated process idle connection memory proof)။

RPC အနှစ်၊ စက်ပစ္စည်း Cookie နှင့်အတည်ပြုကိန်းထုတ်ယူကိရိယာ၊ မက်ခရိုသုညကုဒ်ထုတ်လုပ်ကိရိယာတို့ကိုသီးခြားရီပိုစီထရီ [hix](https://atomgit.com/net3/hix) (`hix`၊ `hix_cookie`၊ `hix_captcha`၊ `higen`) သို့ခွဲထုတ်ထားပြီး၊ ဘရောက်ဆာရွေ့လျားချိန်ကို `@i18n.site/icode` တွင်ထားရှိသည်။ ရင်းကုဒ်မှရီပိုစီထရီနှစ်ခုကိုတစ်ပြိုင်နက်တည်ဆောက်သောအခါ `hix` ကိုဤရီပိုစီထရီ၏အဆင့်တူဒိုင်ရက်တိုရီ (`../hix`) သို့ check out လုပ်ရမည်။ ထုတ်ဝေပြီးသော crate ကိုသာအသုံးပြုပါကဤရွေ့လျားချိန်ကိုဗားရှင်းအလိုက်အမှီပြုရုံဖြင့်ရင်းကုဒ်ကို check out လုပ်စရာမလိုပေ။

## အသုံးပြုမှုနှင့် interface

အလုပ်ခွဲခြင်းနှင့် architecture evolution အတွက် [issue](https://atomgit.com/anydb/hio/tree/main/issue) ကိုကြည့်ပါ။ Gateway package ၏ package name မှာ `hio` ဖြစ်ပြီး library name မှာ `hio` ဖြစ်ပါတယ်။

မျက်နှာပြင်တွင် `macro`၊ `epoll` နှင့် `uring` တို့ကိုယေဘုယျအားဖြင့်ဖွင့်ထားသည်။ အောက်ပါကိုယ်တစ်ခုတည်းနမူနာအတွက် `req` လက္ခဏာကိုဖွင့်ရမည် (၎င်းက `tcp`၊ `dns`၊ `tls`၊ `fs` နှင့် `zstd`/`br`/`gzip` ဖိသိပ်မှုအပြည့်အစုံကိုအလိုအလျောက်ပါဝင်စေသည်)။ ကိုက်ယူနီယံမဟုတ်သောနမူနာအတွက် `tcp` ကိုဖွင့်ရမည်။

`srv` သို့မဟုတ် `req` ကိုဖွင့်သောအခါမျက်နှာပြင်တွင်ယေဘုယျအားဖြင့်ဖိသိပ်နည်းသုံးမျိုးကိုအစဉ်တပ်ဆင်ထားသည်။ ဖိသိပ်နည်းတစ်မျိုးတည်းကိုသာထိန်းသိမ်းလိုပါက `compress-zstd`၊ `compress-br` သို့မဟုတ် `compress-gzip` အပိုင်းကိုအသုံးပြုနိုင်သည်။ သဘောတူညီမှုနှင့်စာချုပ်သာလိုပြီး (ကုဒ်ဖွင့်/ပိတ်ကိရိယာတစ်ခုမျှမချိတ်ဆက်ဘဲ) အသုံးပြုလိုပါက `compress` ကိုအသုံးပြုပါ။

မျက်နှာပြင်တွင် `hio::slab` ယေဘုယျစလော့ဇယား၊ `hio::http` မျဉ်းပုံစံဂရမ်မာနှင့်ကုဒ်ဖွင့်/ပိတ်မှု၊ `hio::compress` အကြောင်းအရာကုဒ်ပြောင်းစာချုပ် (`Encoding`၊ `Codec`၊ `CodecChain`၊ `DecodeLimit` နှင့်ဖိသိပ်နည်းအသီးသီး၏ချိန်ညှိမှုများ) နှင့် `hio::mock` သေချာမှန်ကန်သောစမ်းသပ်မှုနောက်ခံတို့ကိုလည်းထုတ်ပြန်ပေးထားသည်။ ပရိုတိုကိုအကောင်အထည်ဖော်မှုနှင့်စမ်းသပ်မှုများကိုအောက်အလွှာ package များနှင့်တိုက်ရိုက်မချိတ်ဆက်ဘဲတိုက်ရိုက်ပြန်လည်အသုံးပြုနိုင်သည်။

ကိုရ် တစ်ခုတည်းသော minimal execution example:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // client ကို ဖန်တီးပြီး HTTPS request ကို ပို့ကာ complete response body ကို ဖတ်မည်
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### အလွယ်ကူသော interface

`hio::tcp` facade တွင် current core ပေါ်မူတည်သော လိုက်လက် functions များ ထပ်မံထည့်သွင်းထားပြီး၊ `NetCore` ကို လက်ဖြင့် သဖန်သားရန် မလိုတော့ပါ:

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

- `listen` / `listen_reused` - current runtime core တွင် listen address ကို bind လုပ်ရန်၊ `listen_reused` သည် address reuse ကို ဖွင့်ထားသည်။
- `connect` - numeric address သို့ connect လုပ်ရန်။
- `connect_host` (`dns` feature လိုအပ်): IP literal တွေကို တိုက်ရိုက် ချိတ်ဆက်သည်; domain name တွေကို A/AAAA interleaved resolve လုပ်ပြီး တစ်ခုချင်းစီကို staggered timing ဖြင့် race သုံးစွဲသည်၊ မကောင်းသော family သို့မဟုတ် သေနေသော address တစ်ခုတည်းအတွက် RTT တစ်ခု၏ အပိုင်းအစသာ နေ့ကြောင်းပါသည်။
- `hio::current_resolver` / `hio::try_current_resolver`: current core တွင် thread-local resolver ကို ရယူသည်။

Buffer နှင့် file-side အလွယ်ကူသော interface များ:

- `hio::buf::ReadRentExt::append(buf)` - `Vec` ၏ remaining capacity တွင် တိုက်ရိုက် ဖတ်သွင်းပြီး length ကို ချဲ့ထွင်ကာ၊ remaining capacity သည် zero ဖြစ်သည့်အခါ `Ok(0)` ပြန်သွင်းပြီး၊ intermediate allocation မထွက်စေပါ။
- `AsyncWriteAtRent::write_at(&self, buf, off)` - positioned write ကို shared receiver အဖြစ် ပြောင်းလဲထားပြီး၊ backend သည် explicit offset ဖြင့် submit လုပ်ကာ၊ disjoint intervals များ၏ writes များသည် တစ်ပြိုင်နက် in-flight ဖြစ်နိုင်သည်။

Multi-core symmetric listening example (cross-core queue cost မရှိ) -

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // listening address ကို bind လုပ်ပြီး reuse လုပ်မည်
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // managed window ဖြင့် accept လုပ်ပြီး ပထမဖြစ်သွေးအတိုင်း ပြန်ရေးသိမ်းသည် (`write` သည် payload size အရ zero-copy ကို self-adapt လုပ်သည်)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
