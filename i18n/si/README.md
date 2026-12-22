# hio

සහ-ප්‍රතිදාන, න්‍යෂ්ටියකට තනි රේඛාවක්, අඩු-මතක අසමාන්‍ය ධාවක — තත්ත්වය යන්ත්‍ර සහ බහු-පුන්‍ය ජාල ආන්ත්‍රිකයන් සඳහා විශේෂයෙන් නිර්මාණය කරන ලද.

ධාවන න්‍යෂ්ටියක් එක් එක් ආන්තරික වේගය-චක්‍රය සහ මතක-කූඩය ස්වාධීනව ධාවනය කරයි; ඉවිදිති මාර්ගය තුළ පරමාණුක ක්‍රියා සහ අවයව-ප්‍රතිවර්තනය ඉවත් කරන අතර, ඉහළ-සමුපත්තීකරණ ශිඛරය අවම වූ පසු ස්වයංක්‍රීයව නිදහස් භෞතික මතකය මූලික ක්‍රමයට ආපසු යවයි.

## කාර්ය සම්පාදන මනිනී

භෞතික යන්ත්‍ර 11 ක් මත ස්වදේශීයව සම්පාදනය කර, `tokio`, `smol`, `compio`, `monoio` සහ විවිධ චැනල්, පෝලිම් හා බයිට්-බෆර් පුස්තකාල සමඟ එම යන්ත්‍රයේම සංසන්දනය කරන ලදී. Linux (x86_64, aarch64), macOS සහ Windows ආවරණය වන අතර, සංසන්දනය කළ හැකි අවස්ථා 103 ක් ඇත. සියලු අවස්ථාවල ජ්‍යාමිතීය මධ්‍යන්‍ය වේග වර්ධන අනුපාතය ×1.4 වේ (1 ට වඩා විශාල අගයක් hio වේගවත් බව දක්වයි):

| ප්ලාට්ෆෝම් | ට්‍රූ ගණන | ජ්‍යාමිතික සාමාන්‍ය ත්වරණ අනුපාතය |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

සමකාලීනකරණ මූලික ක්‍රියා (×6.6), ඩොමේන් නාම විභේදනය (×4.4), ටයිමර් (×3.8), සංඥා (×3) සහ කාර්ය ව්‍යුත්පත්තිය (×2.6) ඉදිරියෙන් පවතී; චැනල්, නෙට්වර්ක් සහ ඉල්ලුම් ක්ලයන්ට් පදනම් මට්ටමට සමාන වී ඇත (×1), ස්ලොට් තාලිකාව (×0.7) පමණක් තවමත් පසුපසින් පවතී. වැඩිදියුණු කිරීම් [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo) හි සටහන් කර ඇත. වර්ගීකරණ සාරාංශය, දර්ශන අනුව සංසන්දනය සහ උපකරණ අනුව විස්තර [පරීක්ෂණ වාර්තාව](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md) හි දැක්වේ.

## ප්‍රධාන විශේෂතා

- ඒක-නියුක්ලියස් ස්කේජුලිං: 56 බයිට් බයස් කායිටිං ටාස්ක් හිඩ්, 2 KB නියත ඔත්තීකරණ වළ සහ ආක්‍රමණාත්මක අධිකාරී ලිස්ට්, 4 KB බිට්මැප් ස්ථරීකරණ තායිම් වියුල, ඒක-නියුක්ලියස් පිරිනැගූ මතකය 64 KB ට වඩා අඩු, උණුසුම් මාර්ගයේ පරමාණුක අණ ශුන්‍ය.
- භෞතික පිටු නම්‍යශීලී ප්‍රතිසාධනය: 4 KB මයික්‍රෝ-පිටු ද්වි-ස්තර බිට්මැප් ස්ලොට් තාලිකාව සහ ශුන්‍ය විභේදක සහිත `PagedGenSlab` එක්ව, ඒකාකාර පරිමාණ පහළ සීමාවක් භාවිතයෙන් වැරදි සම්මතීන් වළක්වයි; පිටු-සමාලෝක බෆර් පොලයේ පෙළඹවීම් පහට, ස්ලයිඩිං ජල මට්ටම අනුව භෞතික මතකය ස්වයංක්‍රීයව ආපසු ලබා දෙයි. `hio_tcp` හි `idle` මොඩියුලය සමඟ එක්ව, Linux මත නිෂ්ක්‍රිය TCP සම්බන්ධතා 20,000ක් සඳහා සෑම සම්බන්ධතාවක්ම හීප් මත භාවිත කරන්නේ බයිට් 15ක් පමණි (සමස්ත හීප් මතකය 311.2 KiB; විස්තර සඳහා [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) සහ [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem) බලන්න).
- නිවාඩු සම්පූර්ණ උපාංග ධාවක: Linux මාතෘ පෙළ 5.1+ හි `io_uring` මූලිකව භාවිතා කරන අතර කේරනල් offload පවත්වා ගනී; පැරණි පෙළ හෝ සීමිත ඛද්‍යවලදී `epoll` ට ස්වයංක්‍රීයව ආපසු පනී; `RuntimeBuilder::backend` / `Backend` හෝ `HIO_LINUX_BACKEND` මගින් නියම කළ හැක, `Runtime::backend()` මගින් ව්‍යාවහාරික backend එක විමසාගත හැක; macOS විශාල/පුඩි න්‍යූලි සේව මට්ටම් සහ ආවකාශික බයිට දැනුම්දීම් සඳහා අනුකූලයි; Windows ශුන්‍ය බයිට සජීවීතාව පරීක්ෂාව සහ ත්‍රෛඩය රහිත I/O වෘත්ත එකතු කරයි. සෑම උපාංගයක්ම ස්වාධීන පැකේජයක් ලෙස වෙන් වී උඩ්‍යාපනය කරයි.
- උපාංග-අඳුරුකූල සුසුම්: ගොඩනැගුමේදී අඩු-බලශක්ති, cgroup CPU භාරකය සහ NUMA ස්ථානීය නෝඩ් අර්ධිකරණය කරයි; ස්වයංක්‍රීයව interrupt-based wait භාවිතා කර, කේරනල් polling ත්‍රෛඩයෙන් ඈත් වී, ring queue ස්ථානීය නෝඩ් වලට ව්‍යාප්ත කරයි; blocking ත්‍රෛඩ උපාංගය අනුව degrade කරයි (macOS පසුබිම් සේව මට්ටම, Windows EcoQoS, Linux ඉරියදු-හිස් න්‍යූලි සමූහයට සීමා); `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL` මගින් ආධාරක කළ හැක.
- ක්ෂමතා අත්ලක්ෂණික කොටස්කරණය: නෙට්වර්ක් පදනම, ස්ට්‍රීම් ප්‍රවාහනය, ඩේටාග්‍රැම්, ප්‍රාදේශීය සොකට්, ගොනු කියවීම/ලිවීම, ඩොමේන් නාම විභේදනය, සංකේතිත ප්‍රවාහනය, අන්තර්ගත සම්පීඩනය සහ හයිපර්ටෙක්ස්ට් ඉල්ලුම් එකිනෙකින් වෙන් කර ඇත; අවශ්‍යතාව අනුව විශේෂාංග සක්‍රිය කළ හැකි අතර, නොසක්‍රිය මොඩියුල සඳහා ක්‍රමලේඛන වියදමක් නැත.
- ශුද්ධ හිමිකම්-ඉෂ්ටය: සම්පූර්ණ-තලය හිමිකම්-ඉෂ්ටය සහ සුරක්ෂිත-වින්ඩෝ ශුන්‍ය-පිටපත් ආභාසය මත පදනම්; ආරක්ෂිත-ප්‍රවාහ ද්වි-බෆර්-රහිත ස්ථානීය වේදනා/ප්‍රතිවේදනය + න්‍යෂ්ටි-පරිත්‍රාණය සහතික; ඉල්ලුම්-යන්ත්‍රය ඇතුළත් ස්ථාන-පුද්‍යා + වාක්‍ය-පළල දෘශ්‍ය-පරීක්ෂණය.

## තල-පද්ධති පැකේජ-ව්‍යුහය

කාර්ය ප්‍රදේශය අනුපිළිවෙළ අනුව ස්තරගත කර ඇත: ගිවිසුම්, පදනම, POSIX මූලික කොටස්, පසුබිම, කාලසටහන්කරණය, ක්ෂේත්‍ර හා ප්‍රොටෝකෝල, යෙදුම් සහ ෆසාඩ්; තවද රන්ටයිම්-පාර්ශ්වික මූල්‍යාංකන කට්ටලයක් ද ඇත. සෑම ස්තරයක්ම පහළ ස්තරය මත පමණක් රඳා පවතින අතර, සාමාජික ස්වාධීනව නිකුත් කළ හැක.

1. ගිවිසුම් ස්ථරය: `hio_trait` (buffer ඛණ්ඩ කිරීම protocol, hardware topology, cross-core wake-up සහ orthogonal driver traits).
2. මූලික ස්ථරය: `hio_slab` (intrusive linked list සහ micro-page slot table), `hio_buf` (raw pointer ඛණ්ඩ කිරීම, non-atomic slice buffer, 5-මට්ටම් memory pool සහ generic stream combinators), `hio_queue` (cross-process lock-free shared memory ring, sequence lock slot table සහ address wait synchronization).
3. POSIX පදනම් ස්ථරය: `hio_posix` (Linux සහ macOS backend සංයෝජනයෙන් බෙදාගන්නා POSIX wrapper), `hio_linux_sys` (Linux event loop දෙකට සමභාවි system primitive), `hio_fsblock` (blocking file engine, `fs_driver_impl!` මගින් file driver forwarding උලුත්සැක), `hio_reactor` (POSIX event loop දෙකට සමභාවි readiness engine, `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` සහ `uds_driver_impl!` මගින් socket driver forwarding උලුත්සැක).
4. backend ස්ථරය: `hio_uring` (zero-wrapper direct connection `io_uring` ring, multi-shot waiters `multishot` state machine බෙදාගනිමින්), `hio_linux` (`io_uring` සහ `epoll` auto-adaptation), `hio_epoll`, `hio_mac`, `hio_win`, pure-memory deterministic chaos test backend `hio_mock` සහ bare-metal backend `hio_bare`. `hio_epoll` සහ `hio_mac` socket සහ file drivers පදනම් ස්ථර macro මගින් උලුත්සැක වන අතර, event loops, public handles සහ platform system calls පමණක් ඉතිරි වේ.
5. Scheduling ස්ථරය: `hio_exec` (single-core event loop සහ lazy-start blocking pool), `hio_sync` (stack-inlined zero-heap-allocation synchronization primitives), `hio_mesh` (on-demand lazy-allocated cross-core channel mesh), `hio_chan` (blocking සහ async lock-free channel).
6. ක්ෂේත්‍ර සහ ප්‍රොටෝකෝල ස්තරය: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` සහ `hio_req`, මෙන්ම ක්ලයන්ට් සහ සර්වර් දෙකම භාවිත කරන `hio_http_base` (HTTP/1.1, HTTP/2 සහ HTTP/3 සඳහා පොදු ක්ෂේත්‍ර ව්‍යාකරණය, Huffman සහ පූර්ව-පූර්ණ සංඛ්‍යා), `hio_compress` (RFC 9110 `Accept-Encoding` සාකච්ඡාව, ශුන්‍ය `dyn` ක්‍රමලේඛන-වික්‍රමලේඛන ගිවිසුම සහ Zstandard/Brotli/gzip ක්‍රියාත්මක කිරීම්), `hio_h2` (HPACK, RFC 9113 ෆ්‍රේම් ක්‍රමලේඛනය-වික්‍රමලේඛනය සහ එක-කෝර් පරිමාණ ප්‍රචාරණ දොරටුව) සහ `hio_http1` (SIMD පාලන බයිට් ස්කෑන් කිරීම, RFC 9110 token තාලිකාව, ක්ෂේත්‍ර පේළි විභේදනය, පූර්ව-කියවීමේ ජනේලය සහ chunked වික්‍රමලේඛනය).
7. යෙදුම් ස්තරය: `hio_srv` (HTTP/1.1, HTTP/2 සහ HTTP/3 සර්වර්), `hio_srv_mw` (සාමාන්‍ය HTTP මැදිස්ථාන: විශ්වාසදායක ක්ලයන්ට් IP, CORS, ඉල්ලුම් ශරීර ප්‍රමාණ සීමා සහ ඉල්ලුම් කාලය), `hio_restart` (අඩුපාඩු රහිත සවන්දාන බාරදීම සහ eBPF විභේදනය), `hio_quic` (QUIC ප්‍රවාහනය), `hio_quic_dcid` (QUIC ඉලක සම්බන්ධතා ID සැලසුම—පරිශීලක-අවකාශ ස්ටැක් සහ eBPF ප්‍රතිආරම්භ මාර්ගගත කිරීම සඳහා පොදු), `hio_h3` (HTTP/3 සහ QPACK), `hio_cert` (එක-කෝර් ගතික සහතික කැෂ්) සහ `hio_cert_trait` (සහතික ආයාතන ගිවිසුම).

8. ෆසාඩ් ස්තරය: `hio_macro` (ප්‍රමිත පුස්තකාලය මත පමණක් රඳා පවතින, ශුන්‍ය-නිර්භර ප්‍රක්‍රියා මැක්‍රෝ) සහ ඉහළම තලයේ ස්ථිතික සවි කිරීමේ ෆසාඩ් `hio` (පැකේජ නාමය සහ ලයිබ්‍රරි නාමය දෙකම `hio` වන අතර, අභ්‍යන්තර ප්‍රශස්තිකරණ හා සම්බන්ධක සංකේත `#[doc(hidden)]` මඟින් සඟවා ඇත).
9. ඇස්වැමීම කට්ටය: `hio_bench` (අතර-runtime උර්මාර්ධතා මානක) සහ `hio_bench_mem` (පරිනිෂ්ඪිත process නිලම් සම්බන්ධතා මතක සාධකය).

RPC කර්නල්, උපාංග Cookie සහ සත්‍යාපන කේත ව්‍යුත්පාදක, සහ ශුන්‍ය-මැක්‍රෝ කේත ජනකය වෙනම [hix](https://atomgit.com/net3/hix) භාණ්ඩාගාරයට වෙන් කර ඇත (`hix`, `hix_cookie`, `hix_captcha`, `higen`); බ්‍රවුසර ක්‍රියාකාරී පරිසරය `@i18n.site/icode` හි පිහිටයි. මූල කේතයෙන් භාණ්ඩාගාර දෙකම ගොඩනඟන විට, `hix` මෙම භාණ්ඩාගාරයේ සමාන මට්ටමේ ආදේශනයකට (`../hix`) චෙක්අවුට් කළ යුතුය; නිකුත් කළ crate පමණක් භාවිත කරන විට, මූල කේතය චෙක්අවුට් නොකර මෙම ක්‍රියාකාරී පරිසරය සංස්කරණය අනුව රඳා පවත්වාගත හැක.

## භාවිතය සහ අතුරුප්‍රවේෂ

කාර්ය බෙදීම සහ ගෘහ නිර්මාණ පරිණාමය පිළිබඳ විස්තර [issue](https://atomgit.com/anydb/hio/tree/main/issue) හි බලන්න. ෆසේඩ් පැකේජයේ පැකේජ නාමය `hio` වන අතර, පුස්තකාල නාමය `hio` වේ.

මූලික අත්පිටුව `macro`, `epoll`, `uring` ස්වයංක්‍රීයව සක්‍රීය කරයි; පහත එක-කෝර් උදාහරණයට `req` විශේෂාංගය සක්‍රිය කළ යුතුය (එය `tcp`, `dns`, `tls`, `fs` සහ සම්පූර්ණ `zstd`/`br`/`gzip` සම්පීඩන ක්‍රියාත්මක කිරීම් ස්වයංක්‍රීයව ඇතුළත් කරයි). බහු-කෝර් උදාහරණයට `tcp` සක්‍රිය කළ යුතුය.

`srv` හෝ `req` සක්‍රිය කළ විට, මූලික අත්පිටුව ස්වයංක්‍රීයව ඇල්ගොරිතම තුනක් අනුක්‍රමයෙන් සම්පීඩනය කරයි; එක් ඇල්ගොරිතමයක් පමණක් තබාගැනීමට `compress-zstd`, `compress-br` හෝ `compress-gzip` කොටස් භාවිත කළ හැක. සාකච්ඡාව සහ ගිවිසුම පමණක් අවශ්‍ය වන අතර කිසිදු ක්‍රමලේඛක-වික්‍රමලේඛකයක් සම්බන්ධ නොකරන්නේ නම්, `compress` භාවිත කරන්න.

මූලික අත්පිටුව තවදුරටත් `hio::slab` සාමාන්‍ය ස්ලොට් තාලිකාව, `hio::http` රේඛීය-ප්‍රරූප ව්‍යාකරණය සහ ක්‍රමලේඛනය-වික්‍රමලේඛනය, `hio::compress` අන්තර්ගත කේතන ගිවිසුම (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` සහ විවිධ ඇල්ගොරිතම සැකසුම්), සහ `hio::mock` නියතිත පරීක්ෂණ පසුබිම විවෘත කරයි. ප්‍රොටෝකෝල ක්‍රියාත්මක කිරීම් සහ පරීක්ෂණ පහළ පැකේජවලට සෘජුව සම්බන්ධ නොවී කෙළින්ම ප්‍රතිභායිත කළ හැක.

න්‍යෂ්ටි-ඒකක අල්ප-ධාවන උදාහරණය:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // ග්‍රාහකයෙක් නිර්මාණය කර HTTPS ඉල්ලුමක් කළමනාකරණය කර, සම්පූර්ණ ප්‍රතිචාර ශරීරය කියවයි
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### පහසු අතුරුමුහුණත්

`hio::tcp` facade එකට වත්මන් core එක මත පදනම් වූ පහසු functions එක් කර ඇති බැවින්, `NetCore` අතින් සාදා ගැනීමට අවශ්‍ය නැත:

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

- `listen` / `listen_reused`: වත්මන් runtime core එකේ සවන්දීමේ ලිපිනයක් බන්ධනය කරයි; දෙවැන්න ලිපින නැවත භාවිතය සක්‍රීය කරයි.
- `connect`: සංඛ්‍යාත්මක ලිපිනයකට සම්බන්ධ වේ.
- `connect_host` (`dns` විශේෂතාව අවශ්‍ය): IP අක්ෂරාංශ සෘජුව සම්බන්ධ කරයි; ඩොමේන් නාම A/AAAA ලේඛන අනුව විකල්පව විශ්ලේෂණය කර, සෑම ලිපිනයක් සඳහාම කාල-විස්ථාපිත තරගයක් පවත්වයි; අවලංගු හෝ අක්‍රිය ලිපිනයක් නිසා අහිමි වන්නේ RTT එකක කුඩා කොටසක් පමණි.
- `hio::current_resolver` / `hio::try_current_resolver`: වර්තමාන කෝරයේ තන්තු-අභ්‍යන්තර විශ්ලේෂකය ලබා ගනී.

බෆර් සහ ගොනු පැත්තේ පහසු අතුරුමුහුණත්:

- `hio::buf::ReadRentExt::append(buf)`: `Vec` එකේ ඉතිරි ධාරිතාවට කෙලින්ම කියවා එහි දිග වැඩි කරයි; ඉතිරි ධාරිතාව ශුන්‍ය වූ විට `Ok(0)` ලෙස ආපසු දී, අතරමැද මතක වෙන්කිරීමක් සිදු නොකරයි.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: ස්ථානගත ලිවීම දැන් බෙදාගත් receiver එකක් භාවිත කරයි; backend විසින් පැහැදිලි offset එකක් සහිතව ඉදිරිපත් කරන අතර, එකිනෙක නොඅතික්‍රමණය වන ප්‍රදේශ කිහිපයකට ලිවීම් එකවර ක්‍රියාත්මක විය හැක.

බහු-න්‍යෑෂ්ටි සමමිතික-සවන් උදාහරණය (න්‍යෂ්ටි-පරිහීන පෙට්ටි-වියදම ශුන්‍ය):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // ශ්‍රවණ ලිපිපත්‍රය බැඳ ආපසු භාවිතා කරයි
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // කළමනාකෘත ජනකයෙන් පිළිගෙන, පසුව මුල් ආකාරයෙන්ම ආපසු ලියන්න (`write` පටිවල ප්‍රමාණය අනුව ශුන්‍ය-පිටපත්කරණයට ස්වයංක්‍රීයව අනුවර්තනය වේ)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
