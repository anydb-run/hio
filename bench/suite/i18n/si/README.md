# hio_bench

hio සංරචකයේ රැන්ටයිම් හරහා බෙන්චමාර්ක් පරීක්ෂණ කට්ටලයයි. `buf`, `slab`, `queue`, `spawn` (කෝර් හරහා ජාල අවදි කිරීම සහ බ්ලොක් අනප්‍රවාහ අවතල් කිරීම ඇතුළුව), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns`, `mock` යන සෑම බෙන්චමාර්ක් කණ්ඩායමක්ම hio ක්‍රියාන්විතයට සම්බන්ධ කර ඇති අතර, තරඟකරු නිෂ්පාදන සමඟ එකම යන්ත්‍රයකදී සංසන්දනය කරයි.

target host සෑම එකක්ම සැබෑ hardware මත native run කරයි; heterogeneous simulator භාවිතා නොකරයි: compilation capability ඇති host එකක local compile + execute; `build: false` pure runtime devices (උදා: `6t`) `build.js` designated build machine මත cross-compile කර, artifacts real machines වෙත distribute කර native execute කරයි。Results host අනුව JSON ලෙස collect කරනු ලැබේ; merge විට deterministic fingerprint verify කරනු ලැබේ; final එය document හි performance section ලෙස render කරනු ලැබේ。

${ ./bench/overview.md }

## සමානතාව සහ මෙටාදත්ත

result row සෑම එකකම `meta` ඇත: implementation library version, compilation features, runtime thread count, underlying event reactor (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), Direct I/O ඇත/නැත, SIMD ඇත/නැත, skip reason, සහ `hio` runtime actually effective hardware tier summary `meta.profile`。

Linux host kernel `io_uring` support නොකළ විට (උදා: `6t` හි Linux 4.9), `hio` scenarios සියල්ල automatic `epoll` fallback හරහා run; `compio` සහ `monoio` එම host මත skip වේ, Linux fingerprint ට බලපෑමක් නොවේ。Skipped rows 0 ලෙස display නොකරයි; original JSON හි `meta.skip_reason` ඇත; detail table real measured rows පමණක් list කරයි, skipped rows summary වලට ඇතුළත් නොවේ。Runtime expose වන faults එක row පමණක් lose: measurement thread වල case error throw (උදා: kernel socket refuse) විට, benchmark framework එය catch කර row skip ලෙස record කර reason specify කරයි, remaining rows complete measurement; multi-host collection environment issue එකකින් invalidate නොවේ。

Direct I/O rows registration period target directory actual test කරයි: `HIO_BENCH_DIRECT_DIR` designated directory priority + exclusive; unset විට system temp directory, `/var/tmp` සහ current directory අනුපිළිවෙළෙන් probe; `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) මොහු වලින් එකක් fail වූ විට skip, absolutely silent fallback to page cache while marking `direct = true` නොකරයි。`compio` on Linux `reactor` field `io_uring` ලෙස record කරයි。

`meta.profile` හි `Runtime::profile()` සහ `Runtime::cap()` විසින් වාර්තා කරන සැබෑවක් ලෙස ව්‍යාප්ත අගයන් සටහන් කර ඇත; `preset` ඉල්ලන අන්දම වෙනම සටහන් කරයි. ක්ෂේත්‍ර: `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` සහ `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` සහ `poll_us`, `net_busy_poll_us`, `napi`, සහ හැකියාව අංක `cap_sqpoll` / `cap_iopoll` / `cap_napi`. ඛණ්ඩිකාලය ප්‍රතික්ෂේප හෝ අඩු කළ `SqPoll` / `IoPoll` / NAPI පහරැවුමෙන් පසු `interrupt` සහ `napi = false` ලෙස පෙනේ; ඉල්ලන අගයන් සත්‍ය ලෙස ලියා නොමැත.

Single machine මත first `direct`, thread count, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, capability bits, `sq_cap` සහ `max_blocking` all identical groupings වල within speedup ratio compute; Direct I/O vs page cache, single-thread vs multi-thread, different hardware tier rows same average put නොකරයි。

Cross-host summary machine-independent intent keys (scenario, `direct`, thread count, `preset`, polling strategy, NAPI සහ capability bits) වලින් merge; `page_byte`, `sq_cap`, `max_blocking` local fairness keys වල only effective; therefore different hosts page size or ring depth වෙනස් වුවද summary one geometric mean ලෙස produce, separate non-additive groups වලට split නොවේ。`profile` නොමැති competitor rows same scenario default `hio` row grouping follow, control group still valid; completely no `meta` historical cache separate old data group ලෙස assign, real measured tier සමඟ mix නොකරයි。`reqwest` සහ `hyper` each independent row, single high/low-level client ලෙස merge නොකරයි。Original detail all rows + metadata retain, conditional re-verification facilitate。

### ඛණ්ඩ අන්දම් සහ NAPI සංසන්දනය

`net/tcp_echo_64b` දෙපළ `hio` රේඛාවෙන් වෙනම, දක්ෂණ අන්දම සංසන්දන තුනක් සහ NAPI සංසන්දනය එකක් තවත් ලියාපදිංචි කර ඇත; සියල්ලම ස්වායත්ත ක්‍රියාත්මක-කිරීම ඉවසුරු භාවිතා කරන අතර, පවතින දෙපළ රේඛා ID සහ රේඛා අර්ථ නිර්වචනය වෙනස් නොවන අතර, දෙපළ මධ්‍යමයකට ඇතුළත් නොවේ:

- `hio-latency`：`.preset(ProfilePreset::Latency)`，කාල රථ tick ප්‍රමාණය සෙම්පොඩි කර in-flight budget එක තද කරයි; preset එක polling mode එක derive කරන්නේ නැත.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, වළලු ගැඹුර වැඩි කිරීම සහ ගමනින්-ඉවසිලි බාජ්මට් විශාල කිරීම.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, වළලු ගැඹුර සහ අවහිර ඉවසිලි උපරිම අඩු කිරීම.
- `hio-napi`: runtime tier probe කර, `napi = true` set කර socket busy-poll budget assign, driver actual build time NAPI register කරයි。Linux only සහ kernel register accept (`Runtime::profile().napi` true) විට measure; otherwise row `meta.skip_reason` reason record කර, detail table ට enter නොකරයි。

ඉහත සංසන්දන රේඛා දෙපළ `hio` රේඛාව සමඟ පිට-පිට විස්තර වගුපුවේ පෙනේ; දළ විශ්ලේෂණයේ ඝාතක මධ්‍යමය තරඹකරුවන් සමාන කණ්ඩායමේ දෙපළ රේඛා පමණක් ගණන් කරන අතර, අන්දම සහ NAPI රේඛා දෙපළ මධ්‍යමයකට මිශ්‍ර නොවේ.

දළ විශ්ලේෂණය මුලින්ම සියලු සංසන්දනය-හැකි තත්ත්වයන් සහ වර්ගීකරණ හි ඝාතක මධ්‍යම වේග-වර්ධන අනුපාතය ලබා දෙන අතර, සෑම තත්ත්වයකටම ඉක්මන්ම hio ක්‍රියාත්මක කිරීම, හොඳම තරඹකරු සහ දෙපාක්ෂික මධ්‍යාත්මක කාලය ලැයිස්තු කරයි. හමුපුදුම එකක් පමණක් ඇති ප්‍රතිඵලය මිනුම් හමුපුදුම සෘජුවම සටහන් කරන අතර, බහු-හමුපුදුම එකතුවක් ලෙස අභිමත නොකරයි.

NAPI default off, explicit tier only control row apply; default `RuntimeBuilder::new()` still `Balanced` tier වලින් go。New control rows registry fingerprint change, merge results all hosts same build full re-run අවශ්‍යයි。

## සන්දර්භ

- `buf`: අලවනය/විමෝචනය (64B–1MB අන්දම් 4), හැන්ඩල් පිටපත්, පරාස දර්ශනය, ලිඛිත පිරවීම. `hio_buf` `Vec` සහ `bytes` සමඟ සංසන්දනය. අලවනය, ඉවසිලි-ගතකිරීම, පරාස දර්ශනය සහ `bytes`/`hio_buf` හැන්ඩල් පිටපත් අකුරු ගෙන යන අතර, තත්පරයකට ක්‍රියා ගණන පමණක් වාර්තා කරයි; `Vec` හි සම්පූර්ණ-කොටස් පිටපත් සහ ලිඛිත පිරවීම පමණක් අකුරු වේගය වාර්තා කරයි.
- `slab`: පැති ලියාපදිංචි/ඉවත් කිරීම සහ උණුසුම්-මූලිකය විසිලේෂණය. `hio_slab` හි ඝන `Slab` පරපුර පරීක්ෂාව නොමැති `slab` සමඟ සංසන්දනය; පරපුර ඇති `GenSlab` සහ පිටපත්-පදනම් `PagedSlab` පරපුර පරීක්ෂාව එකම කරන `slotmap` සමඟ වෙනම සංසන්දනය; ආරක්ෂණ ස්ථරයේ පමුණුවීම සහ තරඹකරු පරපුර ආරක්ෂණය සඳහා ගෙවන මිල වෙනම පෙනේ.
- `queue`: single-thread round-trip, cross-core single-producer single-consumer සහ four-producer four-consumer fan-out。Capacity 1024 `SpscRing`, `MpmcRing`, `OneSpsc` vs `crossbeam-queue` `ArrayQueue`; single-producer single-consumer ring additionally `rtrb` vs; unbounded segmented `SpscSeg`, `MpmcSeg` vs `SegQueue`。Cross-core scenario per batch 65536 messages, fixed batch timing; table single latency + tail latency that batch latency, throughput per-second messages ලෙස convert。Cross-core batch resident worker pool tasks only deliver, thread rebuild නොකරයි。
- `spawn`: empty task generate + join, yield round-trip, 64 task batch generate, cross-core grid remote wakeup, single + 64 concurrent blocking offload。`hio_exec` vs `tokio` (single-thread + multi-thread), `smol`, `compio`; Linux එතරහට `monoio`; `spawn/remote_wake` `hio_mesh::Sharded` four resident sharded inter rotation deliver; `spawn/blocking_round` සහ `spawn/blocking_batch64` `hio_exec::spawn_blocking` vs `tokio::task::spawn_blocking`, both sides runtime default blocking pool width retain (hio default limit 16, tokio default 512)।Multi-thread `tokio` row `tokio::spawn` batch tasks work-stealing worker threads real deliver, `LocalSet` වල spin නොකරයි。
- `timer`: sleep assemble + cancel, thousand-level concurrent sleep batch expiry, ready request timeout fast path。Virtual clock scenario (`timer/fire_batch_virtual`, hio + paused time tokio) vs real wall-clock scenario (`timer/fire_batch`, remaining runtimes) different scenario ID; report two clock types same comparison නොකරයි; each scenario `Work::Op` batch count (batch × concurrency) all runtimes maintain consistent。
- `sync`: සංශෝෂණ-රහිත ප්‍රති-කර්ම මුහුදු, කියැවීම/ලිඛිත මුහුදු ඉතා-කියැවීම සහ ඒකාය-ලිඛිත, සංඥා-මාත්‍රා, oneshot, සීමා-ගත mpsc, දැනුම් දීම ping-pong. `hio_sync` සහ `tokio::sync` එක එක රනවේලා ස්ථර සමඟ සංසන්දනය.
- `signal`: සෑම වටයකම තමාට සංඥාවක් යවා ලැබීම බලා, ඛණ්ඩිකාල යවීම + රනවේලා ධාවනය මාර්ගය මිනුම් කරයි. `hio_signal` `SIGUSR1` භාවිතා කරයි, `tokio::signal` `SIGUSR2` භාවිතා කරයි, සංඥා-කර්මකරු සෙට් දෙක එකම ක්‍රියාවලිය තුළ එකට පවතී; Unix පමණි එම තත්ත්වය ලියාපදිංචි කරනේ.
- `chan`: බ්ලොක්කිං පූර්ණ මෙට්‍රික්ස් සහ එකම ස්ටැක් අසිංක්‍රීය මෙට්‍රික්ස්.
  - Blocking matrix: capacity 1, bounded 100, unbounded; `spsc`, `mpsc` (1/2/4/8/16 producers) සහ `mpmc` (2/4/8/16 symmetric fan-out) cover; additionally `select` (polling/random/biased), weighted multiplex (`multiplex`), wait group + async `oneshot`।
  - තරඟකරුවන්: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; `hio_chan` සියල්ල ඒකාබද්ධ කර ඇත. බ්ලොක්කිං බැට්ච් නිෂ්පාදක/භාජකයන් ක්‍රියාවලි-පිටිස්තම් වර්කර් පූල් හි නිරන්තරව පවතී; බැට්ච් තුළ කාර්යයන් පමණක් යවයි.
  - අසිංක්‍රීය මෙට්‍රික්ස් `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, සහ ධාරිතාව 1 වන පාක් පේළි `rt_spsc_park`, `rt_mpsc4_park` සහ පැනීරූ අසමමිතික සංසන්දන පේළි `rt_spsc_park_asym`, `rt_mpsc4_park_asym` (අර්ධකරණ නාමය `hio-chan-asym`), මාරු වේගය පේළි වල පැනීරූ SC සංසන්දන `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc` (අර්ධකරණ නාමය `hio-chan-sc`).
  - පැත තෝරාගැනීමේ නීති: ධාරිතාව `<= 256` වන විට `bounded_async` පෙරනිමිව සමමිතික SC මගින් යයි; අල්ලා තබන පේළියේ `_asym` සංසන්දනය අනෙක් පැත සිහින කරයි; `./tool/benchGuard.js` දෙකේ මධ්‍යක අනුපාත වලින් ප්‍රතිචක්‍ර සීමාව සකසයි. `rt_select4_typed_rr` සහ `rt_select4_rr` එකම ප්‍රොටොකෝලය සහ එකම පරාමිති අනුගමනය කරයි, තෝරුම්කරු `TypedSelect` (`Select` හි සමාන-වර්ග ආකාරික කවචය) වෙත මාරු කිරීම පමණි, ආකාරික කවචය අමතර වියදමක් ගෙන නොමැති බව තහවුරු කිරීම සඳහා; `rt_*_local_b100` `!Send` ප්‍රාදේශීය අවසන්-ඉවුදු භාවිතා කරයි, එක-ඊතල `HioCore` මත පමණක් ලියාපදිංචි වේ.
  - Competitor scope: `hio_chan` async endpoints `hio_exec` on run; `select` `SelectMode::Rr`; `multiplex` four independent ring `Multiplex`; `oneshot` native implementation; `tokio` spsc/mpsc `tokio::sync::mpsc`; `rt_select4_rr` + `rt_multiplex4` all four independent channels rotation start point `tokio::select!` (cancel-safe, no message loss); `rt_oneshot` `tokio::sync::oneshot`; `rt_mpmc4_b100` mpsc receiver non-clone නිසා skip; `async-channel`, `kanal`, `crossfire` native four-way async select/multiplex no; corresponding rows real-suspend fair `select`; `rt_oneshot` independent send task drive receiver suspend; `async-channel`/`kanal` oneshot `bounded(1)` single transfer simulate।
- `net`: ලූප්-බැක් TCP, UDP සහ Unix දූය ඉඩපිටි.
  - ඉඩපිටි: 64B එකෝ, 64 සම්බන්ධතා සමාන්තර එකෝ, 4KiB සතර-ස්තර ඒජන්ට්, 64KiB පයිප් ප්‍රවාහය, සම්බන්ධතා නිර්මාණ වේගය, UDP පිං-පොං, 64 පැකෙට් UDP සොල්දා, `net/udp_managed_64` (එකම ලූප්-බැක් සේවාදායකය මත කළමනාකරණය කළ පූල් රිසීව් සහ සාම්ප්‍රදායික ආයාචක බෑෆර් රිසීව් සංසන්දනය), Unix දූය එකෝ සහ හතර-කර් එකෝ ජාලය.
  - තරඟකරුවන්: `std::net`, `tokio`, `smol`, `compio` (Linux සඳහා `monoio` ද ඇත) සහ `hio_tcp`/`hio_udp`/`hio_uds`.
  - Single-thread model: single-connection echo, 4-layer proxy, UDP ping-pong, 64-packet UDP batch, connection establishment rate (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) + two pipe streams (`net/tcp_pipe_64k`, `net/uds_echo_64k`) client + server tasks same runtime thread share; `tokio`/`smol`/`compio` peer model match; cross-thread wakeup scheduling latency transfer cost into නොකරයි।`net/udp_batch_64` hio row thread 1 only; both ends non-blocking batch receive + yield advance; driver park enter නොකරයි।
  - ද්වි-තැන්පත් ආකෘතිය: සම්බන්ධතා 64 ප්‍රතිධ්වනි (`net/tcp_echo_multi_64`) සහ `net/udp_managed_64` හි පාලිත/සම්භාව්‍ය පෝලිම් දෙක ස්වාධීන සේවාදායක තැන්පත් රඳා පවත්වයි; පළමුවැන්නේ hio හැසිරීම තැන්පත් 2 (පාරිභෝගික 1 + සේවාදායක 1), `std` පෝලිම ස්ථිර වැඩ පොකුරක් භාවිත කරයි — පරීක්ෂණයට පළමු වරට ඇතුළු වන විට සමකාලීන කාර්ය සංඛ්‍යාව අනුව තැන්පත් නිර්මාණය කර, ඉන්පසු පුනරාවර්තන පරීක්ෂණ හරහා ඒවා ප්‍රයෝජනයට ගනී; එක් කෝර අසමමිතික ආකෘතිය පමණක් මනින අතර, එකම කෝර් සංඛ්‍යාවක් ඇති ආකෘති සමඟ මිශ්‍රණය නොකෙරේ.
  - ක්‍රියාන්විත ව්‍යුහය: `bench/suite/src/case/net/scene.rs` විසින් `NetRt` අනුවර්තන trait භාවිතයෙන් සෑම දර්ශනයක්ම එක් වරක් පමණක් ලියයි; `tokio`, `smol`, `std`, `compio` (Linux සඳහා අමතරව `monoio` ද ඇත) එකින් එක විසින් වර්ග සහ ප්‍රේෂණ-ග්‍රහණ අනුවර්තක පමණක් ක්‍රියාන්විත කරයි. `hio` විශේෂිත තැන්පත් සහ ජාලය නිසා ස්වාධීන ක්‍රියාන්විතයක් පවත්වාගෙන යන අතර, නියත සහ ලියාපදිංචි කොටස් පමණක් ප්‍රයෝජනයට ගනී.
  - ජීවන චක්‍රය: ස්ථායී දර්ශන ලියාපදිංචි කරන විට රැන්ටයිම් හැන්ඩ්ලර් පමණක් නිර්මාණය කරන අතර, සොකට් නොවේ, තැන්පත් ද නිර්මාණය නොකෙරේ. පළමු `prep` විසින් දාමය නිර්මාණය කළ පසු එය පුනරාවර්තන පරීක්ෂණ හරහා ප්‍රයෝජනයට ගනී; විනාශ කිරීමේදී සම්බන්ධතා වසා වැඩ තැන්පත් යළි ලබාගනී.
  - ප්‍රෝටෝකෝල විස්තර: hio සම්බන්ධතා සමූහ අතරේ ප්‍රති භාවිතය, TCP සැක්ට් සියල්ල සඳහා `TCP_NODELAY` ඉදිරිපත් කරයි, සම්පූර්ණ `write_all`, EOF `got == 0` නිරීක්ෂණයෙන් පරීක්ෂා කර සවි ආවර්තනය කරයි.
- `fs`: 64MiB අනුපිළිවෙල කියවීම (1MiB ඡාය), 4KiB අහඹු කියවීම (උණස් පිටපත් කැෂ්), 64MiB අනුපිළිවෙල ලියවීම (1MiB ඡාය), ගණන් විවෘත/විවෘත-සීමා, 4×4KiB බැට්ච් වෛකෝර ලියවීම, සහ hio පැත්තේ 4KiB Direct අහඹු කියවීම, 4KiB Direct අහඹු ලියවීම සහ QD=16 ඉහළ කතර ගැඹුර Direct කියවීම.
  - තරඟකරුවන්: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` සහ `hio_fs` එකම යන්ත්‍රය මත සංසන්දනය.
  - Buffer + cleanup: buffers timing loop outside pre-allocate + cross-batch reuse; write target explicit `truncate`।Temp files RAII guard delete: write target case release මැද delete; shared data files entire round end (including panic unwind) unified delete।Scenario names `1m`, `4k` block length refer; sequential read + write each 64MiB transfer।
- `req`: HTTP/1.1 සහ HTTPS දිගු සම්බන්ධතා නැවත භාවිතය, 16 සමාන්තර ඉල්තීම් සහ 64KiB ප්‍රතිචාර ප්‍රමිතිය.
  - Client: `hio::req`, high-level async `reqwest` (`resp.bytes().await`) + low-level `hyper 1.x`; server timing batch outside resident; async clients blocking interface fallback නොකරයි।
  - සාධාරණත්වය: `hyper` වෙත tokio single-threaded (`hyper-ct`) සහ worker 4ක multi-threaded (`hyper-mt`) යන පේළි දෙක ඇත. `hio`/`reqwest` සමඟ එකම loopback server, එකම HTTP/1.1 connection reuse, එකම TLS provider (rustls + Graviola) භාවිත කරන අතර session ticket අක්‍රිය කර ඇත; `reqwest` සහ `hyper` වෙන වෙනම label කර ඇති අතර එකට නොගනී. ඉල්ලීම් සෑම එකකටම wall-clock elapsed time (`ns_med`) සහ requests per second වාර්තා කරනු ලැබේ; විශාල response body පේළි byte throughput අනුව සංඛ්‍යානගත කරනු ලැබේ.
- `tls`: TLS 1.3 full handshake (`tls/handshake_full`), session resumption handshake (`tls/handshake_resume`), 4KiB echo, 16MiB unidirectional stream।`hio_tls` `hio_tcp` on run vs `tokio-rustls`; server independent thread + runtime; full handshake group session ticket disable; resumption group server ticket issue + client same session store reuse; echo + unidirectional stream first batch connection establish + cross-batch hot connection reuse; only transfer timing; handshake per-sample mix නොකරයි।All sockets `TCP_NODELAY` enable।
- `dns`: ස්ථිතික සටහන් ඔව්, ලූප්-බැක් UDP සම්පූර්ණ පෙළපැයුම විමසුම්, 64 සමාන්තර එකම නාමය විමසුම් සහ පිරිසිදු කෝඩ්/ඩෙකෝඩ් මයික්‍රෝ-බෙන්ච්මාර්ක්. `hio_dns` ඉතා සරල `tokio` මූලික රේඛාව සමඟ සංසන්දනය: ඔව් ඉඩපිටි සඳහා නිරාවරණ හැෂ් ඩික්ෂනරිය පහළ සීමාව ලෙස භාවිතා කරයි, විමසුම් ඉඩපිටි සඳහා කැෂ් අවලංගු කර, කෝඩ්, සම්ප්‍රේෂණ/ප්‍රතිග්‍රාහණ සහ ඩෙකෝඩ් හැකිම වියදම පමණක් මනින; `dns/singleflight_64` hio 64 මාන්තෘකරුවන් එකම ගමන්-මග විමසුමක් වශයෙන් සංයෝජනය කරන බව තහවුරු කරයි, tokio මූලික රේඛාව එබැවින් 64 දත්තපත්‍ර යවයි. `dns/codec_encode_query` සහ `dns/codec_decode_reply_a4` එකම නාමය සහ එකම හතර A සටහන් පණිවිඩය භාවිතා කර `hio_dns` ස්ටැක්-ඉහළ කෝඩ්/ඩෙකෝඩ් `hickory-proto` 0.26 සමඟ සංසන්දනය කරයි. `hickory-resolver` කැෂ්/සම්ප්‍රේෂණ/සිංගල්-ෆ්ලයිට් මූලික අගයන් සම්පූර්ණයෙන් වෙනස් දෙවන සම්පූර්ණ අසිංක්‍රීය DNS ස්ටැක් එකක් ආයාතු කළ හැක, එබැවින් තවමත් ඒකාබද්ධ නොකරයි.
- `mock`: `hio_mock` සම්පූර්ණ-මාර්ග පිටු-පසු ප්‍රති-පරීක්ෂණ සහ අවිද්‍යුත් පමුණුවීම ගුණාංකය, තරඹකරු නොමැත.

## Benchmark සම්බන්ධය

trait is connection surface: sync scenarios `SyncCase` implement; async scenarios `Drive` adapter write once, all runtimes instantiate; channel library topology `ChanLib` (blocking), `MpmcLib` (multi-consumer) or shared `RtLib` (async endpoints, blocking + `rt` matrix same flavour) implement।Competitors `bench-library` feature separate trim; `bench` feature all include; `monoio` Linux only `bench-monoio` feature compile; Darwin/Windows dependency graph enter නොකරයි।

භාගයාල ඉතා ඉක්මන් ඉතරාය:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

බෙන්ච්මාර්ක් ද්විතරය `bench` සංයෝජන මට්ටම භාවිතා කරයි: Cargo bench ඉලක්ක සඳහා `panic = "unwind"` භාරගනී කරයි, එහෙත් `release` මට්ටම `panic = "abort"` භාවිතා කරයි.

`--filter` තත්ත්ව නාමය අනුව, `--imp` ක්‍රියාත්මක නාමය අනුව අර්ධ-අතුර පෙරහැරීම, එකතු කළ හැක. ක්‍රියාත්මකකරු එකක් තනිවම ධාවනය කර `sample`, `perf` විශ්ලේෂණය සමඟ එක්කර ගැනීමට පහසුයි. `--exact` දෙකම සම්පූර්ණ-අතුර සමානතාවයට වෙනස් කරයි: තත්ත්ව නාමයන් කිහිපයක් සහල් තත්ත්වයේ පෙර-කොටසයි (`chan/rt_spsc_b100` සහ එහි අභියෝජිත SC සංසන්දනය `chan/rt_spsc_b100_sc`), අර්ධ-අතුර පෙරහැරීම අවස්ථාගතව රේඛා දෙකම එකවර තෝරයි, ක්‍රියාවලි-ස්ථරය ගණනය රේඛාවට බෙදීම නොහැක, සම්පූර්ණ-අතුර ගැළපුම මගින් රේඛාවක් තනිවම තෝරා ගත යුතුයි. `--sec` තනි කාල-නමුනාදානයක අරමුණු තත්පර සැකසයි, 0.001 සහ 1 අතර අගයන් පමණි පිළිගන්නේ, සීමාව ඉක්මවූ විට සෘජුව දෝෂ පිටවීම, නිහඬ කපාදැමීම නොකරයි; පෙරහැරීම පසු මිනිය හැකි අවස්ථා කිසිවක් නොමැති විට ද ශුන්‍ය-නොවන කේතයෙන් පිටවේ, දැනුම් දීම අනුව වර්ධිත `--filter` නැවත උත්සාහය කරයි.

`--out` designated report file each case complete මැද rewrite once; single case hang විට completed cases file retain; category re-run results merge; only normal exit full round complete; collector still exit code + registry fingerprint result usable verify।

එක-ක්ලික් මිනුම සහ දේවල් ලේඛන ප්‍රතිරූපණය (මාස්ටර ලැයිස්තුව `~/.config/action/bench.js` හි අපනයන වේචකයේ ඇත; `--local` පමණක් දියුණු කිරීමේදී එය අවශ්‍ය නොවේ):

```sh
./bench/suite/bench/bench.js                        # සියලුම host
./bench/suite/bench/bench.js --local                # පමණක් local යාවත්කාලීන කරයි (default hostname ගනී)
./bench/suite/bench/bench.js --local c1             # c1 නම් local cache පමණක් යාවත්කාලීන කරයි (හෝ --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # designated host පමණක් නැවත run කර අනෙකුත් hostවල existing cache එකට කරයි
./bench/suite/bench/bench.js --local c1 --offline   # --offline ඕනෑම mode එකකට එක් කළ හැක; S3 upload මඟහැර දැනට ඇති SVG link අපතේ දමයි
./bench/suite/bench/bench.js --render --offline     # cache මත පමණක් පදනම්ව charts සහ docs නැවත render කරයි
```

සෑම මාස්ටරක් ස්වාධීනව ක්‍රියා කරයි: එකක් අසාර්ථක වීම අනිත් මාස්ටරට බලපෑමක් නොකරයි, අසාර්ථක වූ මාස්ටර පැරණි ප්‍රතිඵල වලින් වර්තමාන වාර්තාව නොමිනුනේ; ක්ෂේම යාවත්කරණය (`--local` / `--host`) පෙරනිමිව අනිත් මාස්ටරේ පවතින කැශ් එතු කර ප්‍රතිරූපණය අවසන් වූ පසු එතු කිරීම සිදු කරයි. Linux මාස්ටර පෙරනිමිව නිවර්තන `glibc` (`unknown-linux-gnu`) සමඟ සංයෝජනය කර මිනුම දියුණු කරයි, `musl` ව්‍යාප්තිකර්තේ මාන දත්ත මත බලපෑම වළක්වා. අසාර්ථක මාස්ටර පවතින ප්‍රමාණයක් තිබේ නම්, ව්‍යාපෘතිය ප්‍රතිරූපණය අවසන් වූ පසු අසාර්ථක හේතු ලැයිස්තුගත කර අ-ශුන්‍ය නිව්තාරක කෝඩ් එකෙන් අවසන් වේ.

## ක්‍රියාවලි-ස්ථර ආධාර

`./tool/perfAudit.js` ස්ථායී-තත්ත්ව මධ්‍යාත්මක පිළිතුරු නොදෙන ආධාර ලබා ගනී, ප්‍රත්‍යා නියමිත ලෙස `target/perf/<run_id>/<host>/` වෙත යවයි, පිටවීම හෝ සංඥාවක් ලැබුණු විට තාවකාලික ලියනය පිරිසිදු කරයි:

```sh
./tool/perfAudit.js hyperfine   # සිටි-ආරම්භය: net/tcp_conn_rate සහ fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` විශේෂයෙන් `sync; echo 3 > /proc/sys/vm/drop_caches` ට `--prepare` ලෙස ප්‍රථම වාසිය දෙයි; කෝර් එක විරෝධතාව දැක්වූ විට දිගු උෂ්මකරණයකට පහත බැසේ; `asm` `hio --bench audit_atomic` නිෂ්පාදනය ගොඩනගා, `objdump` මගින් නියෝජිත සංකේතවල මෙවලම් කේතය ඉවත් කරයි (`--package`/`--bench`/`--example` භාවිතයෙන් ඉලක්කය වෙනස් කළ හැක); `mca` එම සංකේතය `llvm-mca` ට පිරිදෙන බෝටලනෙක්ක වගුවක් ප්‍රතිදානය කරයි; `strace` `epoll_wait`/`io_uring_enter`/`read`/`write` වැනි පද්ධති ආදාන සංඛ්‍යාව ගණනය කරයි. `--runs` ධන පූර්ණ සංඛ්‍යාවක් ලෙස, `--warmup` අපූර්ණ පූර්ණ සංඛ්‍යාවක් ලෙස පරීක්ෂා කරනු ලැබේ; `--symbol` කුරුලු පෙරහලෙන් පසු අවම වශයෙන් එක් සංකේතයක් රැකිය යුතුය; සැබවින්ම ධාවනය වන උප විධිය මිස අදාළ නික්මුම් උප මැෆටිතුවන් නිර්මාණය කරයි. මෙවලම දේශීය මූලික ගොඩනැගීම අවශ්‍ය කරයි; දුරස් ආයතන වර්තමානයේ එකඟ මාර්ගයක් නොමැති අතර, SSH මගින් ඉලක්ක ආයතනයේ දේශීයව මෙම ස්ක්‍රිප්ට් ධාවනය කළ හැක (`tool/testRun.js` වැනි ධාවන අවලෝකනයන් `perfAudit.js` ට තවමත් සම්බන්ධ නොවේ, පසුව සම්බන්ධ කෙරෙනු ඇත).

## භාර-වෙන් ඒකක-කාර්යයකට

`./tool/insBench.js` `perf stat` මගින් තත්ත්වයක් කොපමණ කාර්යය සිදු කරයිද ගණනය කරයි, කොපමණ කාලය ගත වී ඇතද මිනුම් නොකරයි: අසල්‍යාමී ක්‍රියාවලි, turbo සංඛ්‍යාතය සහ සංඛ්‍යාත උපරිම `ns_med` කිහිප දේශක ප්‍රතිශත වෙනම් දක්වා ඔරලා, නියම-ගණන නොවෙනස්. එබැවින් "වෙනස් සැබවින්ම වඩා ඉරිත ද" නිර්ණය කිරීමේදී ඒක භාවිතා කරයි, "භාවිතකරු කොතරම් බලා ඉන්නේ ද" නිර්ණය කිරීමේදී `ns_med` භාවිතා කරයි.

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` සම්පූර්ණ බෙන්ච්මාර්ක් ක්‍රියාවලිය ආවරණය කරයි: උදව්, සකසාගත සහ කාල-මනින නියැදියන් සියල්ල එකම පේළිය චලනය කරයි, එබැවින් මෙවලම `hio_bench` හි නියැදි ව්‍යුහය (`iter`, `lat_iter`, `retry_cnt`) අනුව ක්‍රියාවලිය තාක්ෂණිකව සැලකූ ඒකක ගණන නැවත ගොඩනඟා කර, පණිවිඩයකට (හෝ බයිටයකට, ක්‍රියාවකට) ආදේශ, චක්‍ර, ෂාක්, ෂාක් දුර්විනිගදි සහ L1 අඩුව බවට බොලවයි. `--repeat` මධ්‍යන්‍යය ගනී සහ පුනරාවර්තන අතර විචලන අගය ලබා දෙයි; එකම ගොඩනඟවීම යටතේ ආදේශ ගණනේ පුනරාවර්තන මනිනා විචලනය ඉතා අල්පය, සංවාද අතර සකසාගත රැම්ප් ප්‍රතිශතය වෙනස් නිසා සමහර පද්ධති දුර්විනිගදි තිබේ. `--base` මූලික රේඛාව සහ ද්විතරය ඉතරායෙන් ඉතරායට මනිනු ඇත, එක ඉතරායක අනුපිළිවෙල චලනය වඩා විපර්යාස ප්‍රතිරෝධීය.

`--check` ගොනු කළ ස්වයං පරීක්ෂාව ධාවනය කරයි. දිශාව: `TypedSelect` යනු `Select` හි ප්‍රභේද ආවරණයකි; එකින් එක මානයක ආදේශ ගණන සාධාරණත්වය තුළ සමාන විය යුතුය; චෝදනාකරු අවදි කිරීමේ මාර්ගය ඉමාද්දිය කළ පසු, ආදේශ ගණන සහ චක්ර ගණන එකම ආකාරයෙන් අඩු විය යුතුය, සහ `ns_med` වෙනස්වීම් දිශාව සමඟ.

මූලික-පරීක්ෂණ පෙරහැරීම දෙපළ අර්ධ-අතුර ගැළපුම, ගණනය සම්පූර්ණ-ක්‍රියාවලිය බැවින්, වරයකට රේඛාවක් පමණි මිනිය හැක: බහු-රේඛා ගැටුමකදී මෙවලම ස්වයංක්‍රීයව `--exact` වෙනස් කර නැවත උත්සාහය කරයි, තවම තෝරාගත නොහැකි නම් දෝෂයක් පෙන්වයි, විසුරුවා දැමූ වැරදි සංඛ්‍යා ලබා දීම නොකරයි. `perf_event_paranoid` අධික විට ද දෝෂ සමඟ පිටවේ, නිහඬව 0 පරතරම් නොකරයි.

## Metrics

එක් එක් ප්‍රවේෂය ඒකකයක් සම්පූර්ණ කළ හොත්තේ දක්වා ඡේදනා සංඛ්‍යාව ඡේදනා කර, ඉන්පසු ඉනිග 15 ක් විනිමය කර, මධ්‍යමය, මධ්‍යම පරිනත මාපාංගය, P05, P95 සහ විමුක්තව 128 ක් තනි සාධන පරිමාණයෙන් ලද P50 / P99 / P999 අග්‍රාන්ත විලම්බය වාර්තා කරයි; තනි සාධනය මූලික ආරංචික කණ්ඩායම් සංයුතියට වඩා කෙටි නම්, පරිමාණයක් ඒකකයක් විනිමය කර ඊට පසු ගණනය කර, සමූහයක් ලෙස `lat_iter` හි ඉදිරිපත් කරයි — නැනෝ තත්පර මට්ටමේ සාධන 0 ලෙස ආරංචික වී නොවනු ලෙස. නිරිඛිණ සමූහ තත්ත්ව (සම්පූර්ණ ගොනු පිළිගැනීම් වැනි) තනි සාධන වෙන් කළ නොහැකි බැවින්, ඒකකයේ ඉහළ අග්‍රාන්තය වෙනුවට භාවිතා කර ක්ෂේත්‍ර සම්පූර්ණව තබා ගනී (`lat_iter` 0). ධාවනය `Work` ඒකකයෙන් නිකුත් කරයි: බයිට රැය බව්ඨාවේ ධාවනය, ලිපි රැය msg/s, ක්‍රියා රැය බයිට වේගය ව්‍යාජ නොකරයි. සාම්පලයේ පරිනත මාපාංග මධ්‍යමයෙන් 10% ඉක්මවා, හෝ P95 මධ්‍යමයෙන් 1.5 ගුණයක් ඉක්මවා (ඉවහල් පරීක්ෂා) නම්, උපරිමයෙන් සමූහ දෙකක් නැවත මිනී සහ විසිරීම අඩු සමූහය තෝරා ගනී; නැවත මිනී සංඛ්‍යාව රැය සමඟ වාර්තා කර, බෙදාගනු ලබන යන්ත්‍රයේ තාවකාලික භාවිතය ඒකාබද්ධය අවදි වී නොවනු ලෙස කරයි. එකම තත්ත්වයකට hio ක්‍රමවේදයක් වඩා හැඳුන්වා දී ඇත්නම්, ඒකාබද්ධය වර්ධිතම එක තෝරා ගනී සහ ඉහළම ප්‍රතිදාව සමඟ සංසන්දනය කරයි. ප්‍රයත්තය සම්මත දෝෂයෙන් ගමන් කර, සම්මත ප්‍රතිදාව පිරිසිදු JSON ලෙස තබා ගනී එකතුවකට කියවීම සඳහා.

ප්‍රතිසමාන අවහිර සංචාලක තත්ත්වයේ තිරිගු කාර්ය සටහන් බලය ව්‍යවස්ථා ආරංචිකයේ ඇත; එකම ඉදිකිරීම නිර්විරෝධයෙන් අද්‍යාපන රටා දෙකකින් එකකට මාරු විය හැකි අතර, එක පුරවල් මධ්‍යමය ඒ අනුව ගුණාන්තයක් වෙනස් වේ. 2 ගුණයට අඩු වෙනසක් එක පුරවලින් නිගමනය කර ගත යුතු නොවේ; නැවත එකතු කර හෝ `--sec` වැඩි කළ පසු සංසන්දනය කරයි.

${ ./bench/detail.md }
