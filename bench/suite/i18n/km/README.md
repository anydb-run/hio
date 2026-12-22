# hio_bench

ឈុតវាយតម្លៃប្រើស្តង់ឆ្លងរ៉ាណាយទីរបស់សមាសភាគ hio។ ក្រុមប្រើស្តង់ `buf`、`slab`、`queue`、`spawn`（រួមទាំងការភ្ញាក់ក្របមាឆ្លងណ្វូ និងការដកការបិទខ្ទប់）、`timer`、`sync`、`signal`、`chan`、`net`、`fs`、`req`、`tls`、`dns`、`mock` គ្រប់ក្រុមសុទ្ធតែត្រូវបានភ្ជាប់ទៅការអនុវត្ត hio ហើយប្រៀបធៀបជាមួយផលិតផលប្រកួតប្រជែងលើម៉ាស៊ីនដូចគ្នា។

ម៉ាស៊ីន target ណាមួយ ដំណើរការលើ hardware ពិត native មិនប្រើ heterogeneous emulator ទេ៖ ម៉ាស៊ីនដែលមានសមត្ថភាព compile នឹង compile និង run នៅ local machine ចំណែកឯ runtime-only device (ដូចជា `6t`) ដែល `build: false` នឹង cross-compile ដោយ build machine ដែល `build.js` បាន designate ហើយ artifact ត្រូវបាន distribute ទៅ real machine រួច native execute។ លទ្ធផលត្រូវបាន collect ជារៀងរាល់ host ជា JSON ពេល merge នឹង verify deterministic fingerprint បន្ទាប់មក render ជា performance section នៅក្នុង documentation។

${ ./bench/overview.md }

## ភាពសុដី និង metadata

ជួរលទ្ធផលនីមួយៗមាន `meta`៖ version នៃ implementation library、compile features、ចំនួន threads នៃ runtime、event reactor ក្រោម ( `io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none` )、តើ direct I/O ទេ、តើ SIMD ទេ、skip reason ព្រមទាំង hardware profile summary ដែល hio runtime បាន activate ជាក់ស្តែង `meta.profile`។

ប្រសិនបើ Linux host មិនគាំទ្រ `io_uring` ក្នុង kernel (ដូចជា Linux 4.9 នៅ `6t`) ទាំងស្រុង hio scenarios នឹង auto-fallback ទៅ `epoll` ដើម្បី run៖ `compio` និង `monoio` នឹង skip នៅ host នេះ មិន impact ដល់ Linux fingerprint។ Skip rows មិន pretend ជា 0 ទេ raw JSON មាន `meta.skip_reason`៖ detail table បង្ហាញតែ rows ដែលបាន measure ជាក់ស្តែង skip rows មិន participate នៅក្នុង aggregation ទេ។ Runtime-exposed failures ក៏ loss តែមួយ row ប៉ុណ្ណា៖ ពេល test case បង្ក panic នៅ measurement thread (ឧទាហរណ៍ kernel បដិសេធពីសស៊ីត) benchmark framework នឹង catch panic នេះ កត់ row ទាំងមូលជា skip និងសរសេរមូលហេតុ rows ផ្សេងទៀតបន្ត measure ពេញលក្ខ multi-host collection មិន invalidated ដោយ environmental issue តែមួយទេ។

Direct I/O rows នឹង probe ទីតាំង target នៅ registration time៖ ទីតាំងដែល `HIO_BENCH_DIRECT_DIR` បាន specify មាន priority និង exclusive បើមិនបាន set នឹង probe ជាលំដាប់ system temp directory、`/var/tmp` និង current directory។ `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) បើណាមួយ fail នឹង skip មិន ever silently fallback ទៅ page cache រួច mark `direct = true` ទេ។ `compio` នៅ Linux ក្នុង `reactor` field បាន record ជា `io_uring`។

`meta.profile` កត់ត្រួតតម្លៃដែល `Runtime::profile()` និង `Runtime::cap()` បានរាយការណ៍ជាតម្លៃពិតប្រាកដ `preset` កត់តម្លៃដែលបានស្នើមួយដោយផ្ទាត់។ វាលរួមមាន `preset`（`balanced` / `latency` / `throughput` / `low_memory`）、`page_byte` និង `io_align`、`perf_cpu_cnt` / `eff_cpu_cnt`、`max_blocking`、`sq_cap`、`poll_mode` និង `poll_us`、`net_busy_poll_us`、`napi` ព្រមទាំង capability bit `cap_sqpoll` / `cap_iopoll` / `cap_napi`។ `SqPoll` / `IoPoll` / NAPI ដែល kernel reject ឬ downshift នឹងបង្ហាញជា `interrupt` ក្រោយ fallback និង `napi = false` មិនសរសេរតម្លៃដែលបានស្នើជាតម្លៃពិតទេ។

ក្នុង single machine ដំបូងបង្អស់ compute speedup នៅក្នុង groups ដែល `direct`、ចំនួន threads、`preset`、`page_byte`、`poll_mode` / `poll_us`、`net_busy_poll_us`、`napi`、capability bits、`sq_cap` និង `max_blocking` ទាំងអស់ដូចគ្នា ហាមឃាត់មិនឱ្យ mix Direct I/O ជាមួយ page cache、single-thread ជាមួយ multi-thread ឬ rows ពី hardware profile ផ្សេងគ្នា នៅក្នុង same averaging ទេ។

Cross-host aggregation បន្ទាប់មក merge តាម host-independent intent keys (scenario、`direct`、ចំនួន threads、`preset`、polling strategy、NAPI និង capability bits) `page_byte`、`sq_cap`、`max_blocking` មាន effect តែនៅ local fairness key ។ ដូច្នេះ hosts ផ្សេងគ្នាដែលមាន page size ឬ ring depth មិនដូចគ្នា ក៏ aggregate ជា single geometric mean បាន ហើយមិន split ជាក្រុមផ្សេងៗដែលមិនអាច add បានទេ។ Competitor rows ដែលមិនមាន `profile` នឹង inherit grouping នៃ default hio row នៃ same scenario ធានាថា control group នៅតែ valid៖ legacy cache ដែលមិនមាន `meta` ទាំងស្រុង នឹង separate ទៅ old-data group មិន mix ជាមួយ measured profile ណាមួយទេ។ `reqwest` និង `hyper` រាល់ row ឯករាជ្យ មិន merge ជា same high-level/low-level client ទេ។ Raw details រក្សា rows ទាំងអស់ និង metadata សម្រាប់ convenient conditional review។

### កម្រិតឧបករណ៍ និងការប្រៀបធៀប NAPI

`net/tcp_echo_64b` ក្រៅពីជួរ `hio` មលដៅ បាន register ជួរប្រៀបធៀបកម្រិតបង្អួច 3 ជួរ និងជួរប្រៀបធៀប NAPI 1 ជួរ ទាំងអស់ប្រើ suffix អនុវត្តដាច់ដោយឡែក ដូច្នេះ ID និងសេម៉ង្ចិកជួរមលដៅដែលមានស្រាប់មិនប្តូរ ហើយមិនចូលទៅក្នុង average មលដៅដែរ៖

- `hio-latency`៖ `.preset(ProfilePreset::Latency)` បង្វាក់ time wheel tick ហើយបង្រួប budget in-flight; preset មិន derive polling mode ទេ។
- `hio-throughput`៖ `.preset(ProfilePreset::Throughput)` បង្កើន ring depth ហើយពង្រីក budget in-flight។
- `hio-lowmem`៖ `.preset(ProfilePreset::LowMemory)` បង្រួប ring depth និង ceiling នៃ blocking pool។
- `hio-napi`៖ អាន runtime profile ដែលបាន probe កំណត់ `napi = true` និង provide socket busy-poll budget ឱ្យ driver ចុះបញ្ជី NAPI នៅពេល actual build។ Measure តែនៅ Linux ហើយ kernel ទទួលការចុះបញ្ជី (`Runtime::profile().napi` ជា true) ។ មិនដូច្នេះ row នេះនឹង record មូលហេតុដោយ `meta.skip_reason` ហើយមិន enter detail table ទេ។

ជួរប្រៀបធៀបខាងលើបង្ហាញស្របជួរ `hio` មលដៅក្នុងតារាងលម្អិត; geometric average នៃ overview រាប់តែជួរមលដៅដែលក្នុងក្រុមដូចផ្នែកប្រកួតប្រជែង ជួរកម្រិត និង NAPI មិន mix ទៅក្នុង average មលដៅទេ។

overview បង្ហាញ geometric average speedup នៃឆាក និង category ដែលអាចប្រៀបធៀបជាមុនសិន រួចរាយជួរជានិច្ចឆាកអនុវត្ត hio លឿនបំផុត ផ្នែកប្រកួតប្រជែងល្អបំផុត និង median ពេលវេលាទាំងពីរភាគី។ លទ្ធផលតែម៉ាស៊ីនតែមួយនឹងបង្ហាញម៉ាស៊ីនដែលបានវាស់ដោយផ្ទាល់ មិន fake ជាសំណុំឆ្លងម៉ាស៊ីនទេ។

NAPI default បិទ explicit profile ក៏ affect តែ control rows ប៉ុណ្ណា៖ default `RuntimeBuilder::new()` នៅតែ use `Balanced` profile។ Adding control rows នឹង change registry fingerprint ពេល merge results ត្រូវ full re-run នៅ host ទាំងអស់តាម same build។

## ករណី

- `buf`៖ allocate / release（4 កម្រិត 64B ដល់ 1MB） clone handle view ចន្លោះ និង write fill។ `hio_buf` ប្រៀបធៀបជាមួយ `Vec` និង `bytes`។ ការ allocate、fetch pool、view ចន្លោះ និង clone handle នៃ `bytes`/`hio_buf` មិន copy byte ទេ គ្រាន់តែរាយ ops/s; តែ `Vec` ទាំង block copy និង write fill ប៉ុណ្ណោះដែលរាយ byte rate។
- `slab`៖ register / unregister កន្លែង និង search key ក្តៅ។ ឯកសារ `Slab` dense នៃ `hio_slab` ប្រៀបធៀបជាមួយ `slab` គ្មាន generation check; `GenSlab` មាន generation និង `PagedSlab` ប្រភេទ page ប្រៀបធៀបជាមួយ `slotmap` ដែល check generation ដូចគ្នា overhead របស់ស្រទាប់ shield ខ្លួន និងតម្លៃដែលផ្នែកប្រកួតប្រជែងបង់សម្រាប់ safety របស់ generation មើលឃើញដាច់ដោយឡែក។
- `queue`៖ single-thread round-trip、cross-core single-producer single-consumer និង four-producer four-consumer fan-out។ Capacity 1024 `SpscRing`、`MpmcRing`、`OneSpsc` compare នឹង `ArrayQueue` នៃ `crossbeam-queue` single-producer single-consumer ring ក៏ compare នឹង `rtrb` ផង៖ unbounded segmented `SpscSeg`、`MpmcSeg` compare នឹង `SegQueue`។ Cross-core scenarios មាន 65536 messages ក្នុងមួយ batch measure តាម fixed batch single-op latency និង tail latency ក្នុង table គឺ batch ពេលវេលា throughput បាន convert ជា messages ក្នុងមួយវិនាទី។ Cross-core batches ផ្ញើ work ទៅ resident worker pool តែមួយ មិន recreate threads ទេ។
- `spawn`៖ empty task creation និង join、yield round-trip、64-task batch creation、cross-core mesh remote wake-up、single និង 64-concurrent blocking offload។ `hio_exec` compare នឹង `tokio` (single-thread និង multi-thread) `smol` `compio` Linux មាន `monoio` ផង៖ `spawn/remote_wake` ដោយ `hio_mesh::Sharded` round-robin ទៅ four resident shards៖ `spawn/blocking_round` និង `spawn/blocking_batch64` ដោយ `hio_exec::spawn_blocking` compare នឹង `tokio::task::spawn_blocking` ទាំងសងខាង preserve default blocking pool width នៃ runtime (hio default cap 16, tokio default 512)។ Multi-thread `tokio` rows តាមរយៈ `tokio::spawn` ផ្ញើ batch tasks ទៅ work-stealing worker threads ជាក់ស្តែង មិន spin នៅ `LocalSet` ទេ។
- `timer`៖ sleep រួច cancel、thousand-level concurrent sleep batch expiry、ready request timeout fast path។ Virtual clock scenarios (`timer/fire_batch_virtual`, hio និង paused-time tokio) និង real wall-clock scenarios (`timer/fire_batch`, ផ្សេងទៀត runtimes) ប្រើ different scenario IDs report មិន put ទាំងពីរ types នៅក្នុង same comparison។ ឯកសារ `Work::Op` batch count (batch × concurrency) នៃរាល់ scenarios បាន keep consistent នៅរាល់ runtimes។
- `sync`៖ mutex គ្មាន contention、read-write lock shared read និង exclusive write、semaphore、oneshot、bounded mpsc、notify ping-pong។ `hio_sync` និង `tokio::sync` រៀបរាយ runtime ផ្ទាល់ខ្លួនប្រៀបធៀប same stack។
- `signal`៖ រាល់ round ផ្ញើ signal មួយដងទៅខ្លួនឯង ហើយរង់ចាំការដឹកជញ្ជូន វាស់ kernel delivery បូក runtime wake path។ `hio_signal` ប្រើ `SIGUSR1`、`tokio::signal` ប្រើ `SIGUSR2` handler ទាំងពីរអាចសុវត្ថិក្នុង process ដូចគ្នា; តែ Unix ទើប register ឆាកនេះ។
- `chan`៖ blocking full matrix និង same-stack async matrix។
  - Blocking matrix៖ capacity 1、bounded 100、unbounded គ្របដណ្តប់ `spsc`、`mpsc` (1/2/4/8/16 producers) និង `mpmc` (2/4/8/16 symmetric fan-out) ក៏មាន `select` (round-robin/random/biased) ថ្លៃ weighted multiplex (`multiplex`) រួច wait groups និង async `oneshot` ផង។
  - Competitors៖ `std`、`crossbeam-channel`、`flume`、`crossfire`、`kanal`、`async-channel`៖ `hio_chan` បាន connect ទាំងអស់។ Blocking batch  producers/consumers resident នៅ process-level worker pool ក្នុង batch ផ្ញើ tasks តែមួយ។
  - Async matrix `chan/rt_*`៖ `rt_spsc_b100`、`rt_mpsc4_b100`、`rt_mpmc4_b100`、`rt_select4_rr`、`rt_select4_typed_rr`、`rt_multiplex4`、`rt_oneshot`、`rt_spsc_local_b100`、`rt_mpsc4_local_b100` ព្រមទាំង capacity 1 park rows `rt_spsc_park`、`rt_mpsc4_park` និង forced asymmetric control rows `rt_spsc_park_asym`、`rt_mpsc4_park_asym` (implementation name `hio-chan-asym`) throughput rows forced SC control `rt_spsc_b100_sc`、`rt_mpsc4_b100_sc` (implementation name `hio-chan-sc`)។
  - ច្បាប់ជ្រើសរើសខាង៖ នៅពេលសមត្ថភាព `<= 256` លំនាំដើមរបស់ `bounded_async` ប្រើ SC ស៊ីមេទ្រី ជួរឈប់របស់ `_asym` បង្ខំខាងម្ខាង; `./tool/benchGuard.js` ប្រើមធ្យមភាពពីរក្រុមដើម្បីកំណត់កម្រិតវិវត្តន៍។ `rt_select4_typed_rr` និង `rt_select4_rr` មានពិធីសាស្ត្រ និងប៉ារ៉ាម៉ែត្រដូចគ្នា គ្រាន់តែប្តូរអ្នកជ្រើសរើសជា `TypedSelect` (សំណាញ់ប្រភេទដូចគ្នានឹង `Select`) ដើម្បីធានាថាសំណាញ់ប្រភេទមិននាំមកនូវការប្រើប្រាស់បន្ថែម; `rt_*_local_b100` ប្រើចំណុចប្រទាក់ក្នុងម៉ាស៊ីន `!Send` កត់ចត្តាតែមួយសរីរាង្គ `HioCore` ប៉ុណ្ណោះ។
  - Competitor methodology៖ `hio_chan` async endpoints ដំណើរការលើ `hio_exec` `select` ប្រើ `SelectMode::Rr` `multiplex` ប្រើ four independent rings នៃ `Multiplex` `oneshot` ប្រើ native implementation។ `tokio` spsc/mpsc ប្រើ `tokio::sync::mpsc` `rt_select4_rr` និង `rt_multiplex4` ទាំងពីរជា four independent channels ក្នុង `tokio::select!` មាន rotating start points (cancel-safe មិន drop messages) `rt_oneshot` ប្រើ `tokio::sync::oneshot` `rt_mpmc4_b100` skip ព្រោះ mpsc receiver មិន clone បាន។ `async-channel`、`kanal` និង `crossfire` មិនមាន native four-way async select/multiplex រាល់ rows ដែលខ្លាំងប្រើ true-suspended fair `select` `rt_oneshot` driven ដោយ separate sender task ដែល suspend receiver `async-channel`/`kanal` oneshot simulated ដោយ `bounded(1)` សម្រាប់ single hand-off។
- `net`៖ loopback TCP、UDP និង Unix domain scenarios។
  - Scenarios៖ 64B echo、64-connection concurrent echo、4KiB L4 proxy、64KiB pipe stream、connection establishment rate、UDP ping-pong、64-packet UDP batch、`net/udp_managed_64` (same loopback server លើ managed pooled receive និង classic caller-buffered receive compare) Unix domain echo និង four-core echo mesh។
  - Competitors៖ `std::net`、`tokio`、`smol`、`compio` (Linux មាន `monoio` ផង) និង `hio_tcp`/`hio_udp`/`hio_uds`។
  - Single-thread model៖ single-connection echo、L4 proxy、UDP ping-pong、64-packet UDP batch、connection establishment rate (`net/tcp_echo_64b`、`net/tcp_proxy_4k`、`net/udp_pingpong`、`net/udp_batch_64`、`net/tcp_conn_rate`) ព្រមទាំង two pipe streams (`net/tcp_pipe_64k`、`net/uds_echo_64k`) ឱ្យ client និង server tasks ចែករំដាប់ runtime thread តែមួយ same peer model ជាមួយ `tokio`/`smol`/`compio` វាស់វែង cross-thread wake-up scheduling latency មិន count នៅក្នុង transfer cost ទេ។ `net/udp_batch_64` hio rows ប្រើ thread តែមួយ ទាំងពីរ endpoints ប្រើ non-blocking batch receive ជាមួយ yield ដើម្បី advance មិន enter driver park ទេ។
  - គំរូស្ត្រីងពីរ៖ 64 ការតភ្ជាប់ឆ្លើយតប (`net/tcp_echo_multi_64`) និង `net/udp_managed_64` ជួរឈរគ្រប់គ្រង/បុរាណទាំងពីររក្សាទុកស្ត្រីងសេវាកម្មឯករាជ្យ; ករណីមុន hio ដំណើរការជា 2 ស្ត្រីង (ក្នុងករណី 1 + សេវាកម្ម 1), ជួរឈរ `std` ប្រើអាជ្ញាប្រណីតប្រតិបត្តិដែលរស់រហូត, ពេលចូលក្នុងតេស្តលើកដំបូងបង្កើតស្ត្រីងតាមចំនួនភារកិច្ចប្រកួតប្រជែង, បន្ទាប់មកយកមកប្រើឡើងវិញជាមួយការតេស្តបន្តបន្ទាប់, វាស់វែងតែគំរូអស៊ីនគ្រោងតែមួយណ្វូ, មិនរាប់រួមជាមួយគំរូដែលមានចំនួនណ្វូដូចគ្នាទេ។
  - រចនាសម្ព័ន្ធការអនុវត្ត៖ `bench/suite/src/case/net/scene.rs` ប្រើ `NetRt` សម្របតាម trait ដើម្បីសរសេរខ្លឹមសារស្ថានភាពនីមួយៗតែម្តង, `tokio`、`smol`、`std`、`compio` (លើ Linux មាន `monoio` ផងដែរ) នីមួយៗអនុវត្តតែប្រភេទ និងឧបករណ៍សម្របការផ្ញើ-ទទួល; `hio` ដោយសារស្ត្រីងពិសេស និងក្របមារក្សាទុកការអនុវត្តឯករាជ្យ, យកតែថេរ និងការងារចុះបញ្ជីមកប្រើឡើងវិញប៉ុណ្ណោះ។
  - វដ្តជីវិត៖ នៅពេលចុះបញ្ជីស្ថានភាពស្ថិតស្ថេរ បង្កើតតែដៃគ្រប់គ្រងរ៉ាណាយទី មិនបើកសូកេត មិនបង្កើតស្ត្រីងទេ; បន្ទាប់ពីបង្កើតខ្សែតភ្ជាប់ក្នុង `prep` លើកដំបូង យកមកប្រើឡើងវិញជាមួយការតេស្តបន្តបន្ទាប់ ពេលបំបែកបិទការតភ្ជាប់ និងស្ដារស្ត្រីងប្រតិបត្តិ។
  - ព័ត៌មានលម្អិត protocol៖ hio connection ប្រើប្រាស់ឡើងវិញរវាង batch ទាំងសរុប TCP socket បើក `TCP_NODELAY` ទាំងសរុប `write_all` EOF ប្រើ `got == 0` ពិនិត្យ និងសម្អាតបិទ។
- `fs`៖ 64MiB sequential read (1MiB blocks) 4KiB random read (hot page cache) 64MiB sequential write (1MiB blocks) file switching 4×4KiB batched vector write បន្ថែម hio side 4KiB Direct random read 4KiB Direct random write និង QD=16 high queue depth Direct read។
  - Competitors៖ `std::fs`、`tokio::fs`、`smol::fs`、`compio::fs` និង `hio_fs` same-machine compare។
  - Buffer និង cleanup៖ Buffers pre-allocated នៅក្រៅ timing loop ហើយ cross-batch reused ចំណុចសរសេរ explicit `truncate`។ Temp files ដោយ RAII guard លុប៖ ចំណុចសរសេរ released ជាមួយ test case ឯកសារ data រួម deleted នៅពេល full run បញ្ចប់ (រួមបញ្ចូល panic unwinding)។ Scenario ឈ្មោះក្នុង `1m`、`4k` ចង្អុលបង្ហាញ block ទំហំ។ Sequential read និង sequential write រាល់ចល័ត 64MiB។
- `req`៖ HTTP/1.1 និង HTTPS keep-alive、16 concurrent requests និង 64KiB response body។
  - Client៖ `hio::req`、high-level async `reqwest` (`resp.bytes().await`) និង low-level `hyper 1.x` ។ Server ដំណើរការ resident នៅក្រៅ timing batch អស៊ីនក client មិន fallback ទៅ blocking API ទេ។
  - ភាពយុត្តិធម៌៖ `hyper` មានពីរជួរ គឺ tokio ខ្សែតែមួយ (`hyper-ct`) និង 4 worker ខ្សែច្រើន (`hyper-mt`) ប្រើម៉ាស៊ីនមេ loopback ដូចគ្នា ការប្រើការតភ្ជាប់ HTTP/1.1 ឡើងវិញដូចគ្នា អ្នកផ្តល់ TLS ដូចគ្នា (rustls + Graviola) ហើយបិទ session ticket ជាមួយ `hio`/`reqwest`; `reqwest` និង `hyper` ត្រូវបានសម្គាល់ដាច់ដោយឡែក មិនរួមគ្នាទេ។ រាយការណ៍ពេលវេលាខ្សែនាឡិកាសម្រាប់មួយសំណើ (`ns_med`) និងចំនួនសំណើក្នុងមួយវិនាទី ចំណែកជួរខ្លឹមសារឆ្លើយតបធំ រាប់តាមអត្រាផ្ទេរបៃត។
- `tls`៖ TLS 1.3 full handshake (`tls/handshake_full`) session resumption handshake (`tls/handshake_resume`) 4KiB echo 16MiB unidirectional stream។ `hio_tls` ដំណើរការលើ `hio_tcp` compare នឹង `tokio-rustls` ។ Server ប្រើ ឯករាជ្យ thread និង runtime  full handshake group disable session ticket resumption group ដោយ server issue ticket client  reuse same session store។ Echo និង unidirectional stream ក្នុង first batch បង្កើត connections រួច cross-batch reuse hot connections  measure តែ transfer មិន mix handshake នៅក្នុង every sample ទេ។ ទាំងស្រុង sockets បើក `TCP_NODELAY`។
- `dns`៖ static record hit、loopback UDP full-path query、64 concurrent same-name queries និង pure codec micro-benchmark។ `hio_dns` compare នឹង minimal `tokio` baseline៖ hit scenarios ប្រើ bare hash table ជា lower bound query scenarios disable cache  measure តែ encoding、sending/receiving និង decoding ជា real overhead។ `dns/singleflight_64` verify ថា hio coalesce 64 waiters ជា single in-flight query tokio baseline នឹង send 64 datagrams។ `dns/codec_encode_query` និង `dns/codec_decode_reply_a4` ប្រើ same name និង same four-A-record packet compare `hio_dns` stack-based codec ជាមួយ `hickory-proto` 0.26។ `hickory-resolver` នឹង introduce ទីពីរ cache/transport/singleflight មាន completely different defaults ជា full async DNS stack ដូច្នេះនៅមិន connect ទេ។
- `mock`៖ `hio_mock` ពេញលំខ្សែ echo regression និង chaos overhead multiplier គ្មានផ្នែកប្រកួតប្រជែង។

## ភ្ជាប់សាកល្បង

trait ជាផ្ទៃភ្ជាប់៖ ករណីស៊ីនកស្វូអនុវត្ត `SyncCase` ករណីអស៊ីនកស្វូសរសេរម្តងនៅលើអាដាបទរ `Drive` រួចធ្វើជាឧទ្ទិសត្តិពេលដំណើរការទាំងអស់ បណ្ណាល័យឆានែលអនុវត្តតាមតូបូឡូជី `ChanLib` (រាំងស្ទះ) `MpmcLib` (ភ្នាងប្រើប្រាស់ច្រើន) ឬ `RtLib` ដែលប្រើរួម (ចុងផ្លូវអស៊ីនកស្វូ រាំងស្ទះ និងម៉ាទ្រីស `rt` ប្រើរួមគ្នា ទម្រង់តែមួយ)។ ផលិតផលប្រកួតប្រជែងកាត់បន្ថយដាច់ដោយឡែកតាមលក្ខណៈ `bench-ឈ្មោះបណ្ណាល័យ` លក្ខណៈ `bench` រួមបញ្ចូលទាំងអស់ រីឯ `monoio` ប្រមូលវេជ្ជបណ្ឌិតតែក្នុងលក្ខណៈ `bench-monoio` នៅលើ Linux ប៉ុណ្ណោះ មិនចូលក្នុងទីតាំងពឹងផ្អែក Darwin/Windows ទេ។

អកទ្ធម័រលឿនលើម៉ាស៊ីនគឺ:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

Benchmark binary ប្រើ `bench` build profile៖ Cargo បាន force `panic = "unwind"` ជា bench target រីឯ `release` profile ប្រើ `panic = "abort"`។

`--filter` តាមឈ្មោះឆាក `--imp` តាមឈ្មោះអនុវត្ត ធ្វើ substring filter អាច stack គ្នា។ ដំណើរការអនុវត្តមួយដាច់ដោយឡែក ងាយស្រួល combine ជាមួយ `sample`、`perf` វិភាគ។ `--exact` ប្តូរទាំងពីរជា exact string match៖ ឈ្មោះឆាកមួយចំនួនជា prefix នៃឆាកដៃគូ（`chan/rt_spsc_b100` និងជួរប្រៀបធៀប force SC `chan/rt_spsc_b100_sc`）substring filter ត្រូវ select 2 ជួរ ដដែល ហើយ process-level counter មិន split ទៅជួរបាន មែនចំណាយ exact match ទើប select មួយជួរបាន។ `--sec` កំណត់ target seconds នៃ timing sample មួយ ទទួលតែ 0.001 ដល់ 1 ឆ្នេរ ត្រូវ error exit មិន silent truncate; ពេល filter រួចមិនមាន test case ដែលវាស់បាន ក៏ exit ដោយ non-zero code ដដែល ហើយបង្ហាញឱ្យប្រើ `--filter` ទូលំទូលាយជាងនេះ ព្យាយាមវិញ។

`--out` បាន specify របស់ report file នឹង rewrite រាល់ពេល មួយ test case បាន complete បើ មួយ test case hang រាល់ cases ដែលបាន complete នៅតែ retain នៅក្នុង file អាច merge ជាមួយ results ពី rerun តាម category។ តែ normal exit ជា full ឆ្នាំ complete ក្នុង collection still ប្រើ exit code រួច registry fingerprint ដើម្បី judge លទ្ធផល ជា valid ឬមិន។

ការវាយតម្លៃ និងការបង្ហាញឯកសារមួយការ៉ាប់ (បញ្ជីម៉ាស៊ីននៅក្នុងអារ៉េដែលបានបញ្ចេញរបស់ `~/.config/action/bench.js`; មិនចាំបាច់ការរក្សាទុកនោះនៅពេលរត់ `--local` តែមួយ)៖

```sh
./bench/suite/bench/bench.js                        # ម៉ាស៊ីនទាំងអស់
./bench/suite/bench/bench.js --local                # ធ្វើបច្ចុប្បន្នភាពតែម៉ាស៊ីនក្នុងស្រុក (ដោយឬក្សយក hostname)
./bench/suite/bench/bench.js --local c1             # ធ្វើបច្ចុប្បន្នភាពតែ cache ម៉ាស៊ីនក្នុងស្រុកឈ្មោះ c1 (ឬ --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # ដំណើរការឡើងវិញតែម៉ាស៊ីនដែលបានកំណត់ ហើយរួម cache ដែលមានស្រាប់ពីម៉ាស៊ីនផ្សេងទៀត
./bench/suite/bench/bench.js --local c1 --offline   # --offline អាចប្រើជាមួយរបៀបណាក៏បាន លើសការឡើង S3 ហើយរក្សាតំណ SVG ដែលមានស្រាប់
./bench/suite/bench/bench.js --render --offline     # បង្កើតរូបតាង និងឯកសារឡើងវិញតាម cache ប៉ុណ្ណោះ
```

ម៉ាស៊ីននីមួយៗដំណើរការឯករាជ្យ៖ ម៉ាស៊ីនណាមួយបរាជ័យមិនប៉ះពាល់ម៉ាស៊ីនផ្សេង ម៉ាស៊ីនដែលបរាជ័យមិនយកលទ្ធផលចាស់ជំនួសរាយការណ៍បច្ចុប្បន្ន; ការធ្វើបច្ចុប្បន្នភាពផ្នែក (`--local` / `--host`) លំនាំដើមរក្សាការរក្សាទុកដែលមានរបស់ម៉ាស៊ីនផ្សេង និងបញ្ចូលផ្តុំបន្ទាប់ពីបង្ហាញប្រកបដោយសុប្បនិហេតុ។ ម៉ាស៊ីន Linux លំនាំដើមប្រើ `glibc` ដើម (`unknown-linux-gnu`) ដើម្បីបង្កើត និងដំណើរការវាយតម្លៃ ជៀសវាងអាលូកេទ័រ `musl` ប៉ះពាល់ទិន្នន័យទម្រាប់។ បើមានម៉ាស៊ីនបរាជ័យ ស្គ្រីប បង្ហាញមូលហេតុបរាជ័យបន្ទាប់ពីបង្ហាញ និងចាកចេញដោយកូដមិនសូន្យ។

## ភស្តុតាងកម្រិត process

`./tool/perfAudit.js` ប្រមូលភស្តុតាងដែលមធ្យមតម្លៃស្ថានភាពស្ថេរមិនអាចឆ្លើយបាន ផ្គត់ផ្គង់ទៅ `target/perf/<run_id>/<host>/` ហើយសម្អាតថតិបណ្តែតពេលបិទ ឬពេលទទួលបានសញ្ញា៖

```sh
./tool/perfAudit.js hyperfine   # ចាប់ផ្តើមត្រជាក់៖ net/tcp_conn_rate  និង fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` ប្រើ `sync; echo 3 > /proc/sys/vm/drop_caches` ជា `--prepare` ជាអាទិភាព បើ kernel បដិសេdh នោះសម្របសម្រួលទៅ warm-up យូរជាងមុន; `asm` build លទ្ធផល `hio --bench audit_atomic` រួចប្រើ `objdump` ដក machine code នៃ symbol ដែលបានកំណត់ (អាចប្រើ `--package`/`--bench`/`--example` ដើម្បីផ្លាស់ target); `mca` បញ្ជូន symbol ដដែលទៅ `llvm-mca` ដើម្បីបញ្ចេញតារាង bottleneck; `strace` រាប់បរិមាណ syscall ដូចជា `epoll_wait`/`io_uring_enter`/`read`/`write` ជាដើម។ `--runs` ផ្ទៀងផ្ទាត់ជាចំនួនគត់វិជ្ជមាន, `--warmup` ផ្ទៀងផ្ទាត់ជាចំនួនគត់មិនអវិជ្ជមាន, `--symbol` បន្ទាប់ពី filter ដោយកoma ត្រូវរក្សាយ៉ាងតិច symbol មួយ; តែ sub-command ដែលបាន execute ជាក់ស្តែងទេបង្កើត output subdirectory ដែលត្រូវនឹង។ ឧបករណ៍ទាមទារ native compile លើម៉ាស៊ីនក្នុង; remote host បច្ចុប្បន្នមិនទាន់មាន unified routing សោះ អាច native execute ស្គ្រីបនេះលើ target machine តាមរយៈ SSH ខ្លួនឯង (`tool/testRun.js` ជាដើម runtime wrapper មិនទាន់ connect ទៅ `perfAudit.js` នឹង connect ក្នុងពេលក្រោយ)។

## ការងារក្នុងមួយឯកតា មិនអាស្រ័យលើ workload

`./tool/insBench.js` ប្រើ `perf stat` រាប់ថា ឆាកមួយនីមួយៗធ្វើការងារច្រើនដ្រឺម មិនមែនវាស់ថាវាចំណាយពេលច្រើនទេ៖ ដៃគូ process、turbo frequency និង frequency ceiling នឹង push `ns_med` រាប់សន់ percentage points ចំណែក instruction count នៅរឹង។ ដូច្នេះពេលកំណត់ថា "ការផ្លាស់ប្តូរត្រូវបានសន្សំសំចៃជាងមុនជាមុន" ប្រើវា ពេលកំណត់ថា "អ្នកប្រើរង់ចាំយ៉ាងណាស់" ទើបប្រើ `ns_med`។

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` គ្របដណ្តប់ entire benchmark process៖ warmup、calibration និង timed samples ទាំងអស់ run same row ដូច្នេះ tool rebuild តាម `hio_bench` sampling structure (`iter`、`lat_iter`、`retry_cnt`) រាល់ ចំនួន units ដែល process actually processed រួច convert ជា instructions、cycles、branches、branch mispredictions និង L1 misses per message (or per byte、per operation)។ `--repeat` ប្រើ median ហើយ give coefficient of variation across repeats។ Same build ក្នុង instruction count repeat measurements មាន very small variance បើ cross-session calibration ladder ផលប្រភាគ មិនដូចគ្នា មាន small systematic bias។ `--base` ប្រើ baseline និង current binary រាល់ round alternating measurement ជា more resistant ទៅ drift ជា single-round sequential run។

`--check` រត់ការផ្ទៀងផ្ទាត់ខ្លួនឯងក្នុងខ្លួន។ ទិសដៅ៖ `TypedSelect` ជា type shell នៃ `Select` ចំនួន instruction ក្នុងមួយឯកតារវាងជួរទាំងពីរគួរតែស៊ីសង់ក្នុងកម្រិត tolerance។ បន្ទាប់ពី optimise ផ្លូវ selector wakeup ចំនួន instruction និង cycle គួរធ្លាក់ចុះ ហើយផ្លាស់ទីក្នុងទិសដៅដូច `ns_med`។

ការម្ចៀររបស់ benchmark តាមលក្ខណៈលំនាំដើមជា substring matching, ការរាប់វិញគ្របដណ្តប់ whole-process, ដូច្នេះមួយពេលអាចវាស់បានតែមួយជួរ៖ ពេលប៉ះជួរច្រើនគ្រួសេត tool នឹងប្តូរទៅ `--exact` ដោយស្វ័យប្រវត្តិ, បើនៅត្រូវបានជ្រើសរើសមិនចុះទើប report error, មិនមែនឱ្យចំនួនដែល dilute មិនត្រឹមត្រូវ។ នៅពេល `perf_event_paranoid` ខ្ពស់ពេកក៏ report error ហើយ exit, មិនមានសំឡេងត្រឡប់ 0 ទេ។

## ប៉ារ៉ាម៉ែត្រ

ជួរនីមួយៗសង្កត់ចំនួនវដ្តសិន រហូតដល់ batch មួយសម្រាល sampling window, បន្ទាប់វាស់ពេល 15 គំរូ, រាយការណ៍ median, absolute median deviation, P05, P95, ក៏ well tail latency P50 / P99 / P999 ពី probe single-op 128 ដង; នៅពេល single-op ខ្លីជាង clock granularity នៃ platform, probe នឹងវាស់ពេល batch មួយចំនួន ops រួចបម្លែង, កត់ត្រូវ batch នៅ `lat_iter`, ដើម្បីកុំឱ្យ ops កម្រិត nanosecond ត្រូវបាន quantize ទៅ 0។ ករណី fixed-batch (ដូច whole-file scan) មិនអាច split single-op បាន, ដូច្នេះប្រើ upper tail នៃ batch sample សិន ហើយ hold fields ពេញលេញ (`lat_iter` ជា 0)។ Throughput ត្រូវបាន output ជាឯកតា `Work`: ជួរ bytes ផ្តល់ bandwidth, ជួរ messages ផ្តល់ msg/s, ជួរ operations មិន fake អត្រា bytes ទេ។ នៅពេល absolute deviation នៃ sample លើស 10% នៃ median, ឬ P95 លើស 1.5 ដង median (sporadic stall), វាស់ឡើងវិញត្រឹម 2 ក្រុម ហើយយកក្រុមដែលមាន dispersion តិចជាង, ចំនួនការវាស់ឡើងវិញត្រូវបានកត់ត្រូវ per row, ដើម្បីកុំឱ្យការចង់ប្រើម៉ាស៊ីន shared ខ្លីៗ អាច pollute summary។ ករណីមាន hio implementations ច្រើនក្នុង scenario ដូចគ្នា, summary យកដែលរហ័សបំផុត ដើម្បីប្រៀបធៀបជាមួយ competitor ល្អបំផុត។ Progress ចេញតាម stderr, stdout រក្សាជា pure JSON សម្រាប់ collector អាន។

នៅករណី cross-core blocking channel, សិទ្ធិ thread scheduling នៅក្នុងដៃ operating system, build ដូចគ្នាអាចស្ថិតស្ថេរនៅក្នុង wakeup pattern ខុសគ្នាពីរ, median មួយវដ្តក៏ផ្លាស់ប្តូរជាដង់។ សមាមាត្រមិនដល់ 2 ដងមិនគួរសន្និដ្ឋានពីមួយវដ្ត, ត្រូវវាស់ឡើងវិញ ឬ raise `--sec` រួចប្រៀបធៀប។

${ ./bench/detail.md }
