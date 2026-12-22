# hio_bench

ຊຸດການວັດແທກປະສິດທິພາບຂ້າມ runtime ສຳລັບສ່ວນປະກອບ hio. ກຸ່ມ benchmark ແຕ່ລະກຸ່ມ `buf`, `slab`, `queue`, `spawn` (ລວມທັງການປຸກເຊີແບບ cross-core grid ແລະ ການ unload blocking), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns`, `mock` ລ້ວນແຕ່ໄດ້ຖືກເຊື່ອມຕໍ່ກັບ hio ແລ້ວ, ປຽບທຽບກັບຄູ່ແຂ່ງໃນເຄື່ອງດຽວກັນ.

ທຸກ target host ຈະ run ໂດຍ native ໃນ hardware ຕົວຈິງ, ບໍ່ໃຊ້ heterogeneous emulator: host ທີ່ມີ capacity ສຳລັບ compile ຈະ compile ແລະ run ໃນເອກະລັກ; ອຸປະກອນ run-ເທົ່ານັ້ນ ທີ່ `build: false` (ເຊັ່ນ `6t`) ຈະຖືກ cross-compile ດ້ວຍ build machine ທີ່ `build.js` ລະບຸ, artifact ແຈຳເປັນໄປທາງ host ຕົວຈິງ ແລ້ວ run ໂດຍ native. ຜົນລັກສະນະເກັບເປັນ JSON ຕາມ host, ເວລາ merge ຈະ verify deterministic fingerprint, ທ້າຍທ້າຍ render ເປັນຕົວຈິກຣຳປະຕິບັດໃນ document.

${ ./bench/overview.md }

## ຄວາມທ້ຽມທ່າ ແລະ metadata

ແຕ່ລະແຖວຂອງຜົນມີ `meta`: ເຮຊັນຂອງ library ທີ່ຈັດຕັ້ງ, compile feature, ຈຳນວນ thread ໃນ runtime, event reactor ລຳດັບຕ່າງ (ເຊັ່ນ `io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), ເປັນ Direct I/O ຫຼືບໍ່, ເປັນ SIMD ຫຼືບໍ່, ເຫດຜົນ skip, ແລະ summary ຂອງ hardware tier ທີ່ hio runtime ໃຊ້ຕົວຈິງ `meta.profile`.

ຖ້າ Linux host ມີ kernel ທີ່ບໍ່ support `io_uring` (ເຊັ່ນ `6t` ທີ່ Linux 4.9), scene `hio` ທັງໝົດຈະ run ໂດຍ auto `epoll` fallback; `compio` ແລະ `monoio` ຈະຖືກ skip ໃນ host ນັ້ນ, ບໍ່ມີຜົນຕໍ່ fingerprint ຂອງ Linux. ແຖວທີ່ skip ຈະບໍ່ເດືອດເປັນ 0, JSON ຕົ້ນມີ `meta.skip_reason`; ຕາຕະລາງລາຍລະອຽດສະແດງພຽງແຖວທີ່ວັດແທກຕົວຈິງ, ແຖວທີ່ skip ບໍ່ເຂົ້າໃນ aggregation. Failure ທີ່ປາກເປັນໄລຍະ runtime ກໍ່ສູນເສຍແຖວດຽວ: ເມື່ອ test case ທີ່ measure thread ມີ panic (ເຊັ່ນ kernel ລະຫັດ socket), benchmark framework ຈະ catch panic ນັ້ນ, ໝາຍເກນແຖວທັງໝົດເປັນ skip ແລະ ຂຽນເຫດຜົນ, ແຖວອື່ນສືບຕໍ່ວັດແທກໄປ, multi-host collection ບໍ່ຈະ invalid ເພາະ environment issue ໜຶ່ງທີ່.

ແຖວ Direct I/O ຈະ probe ແທ່ນ target ໃນໄລຍະ registration: ແທ່ນທີ່ `HIO_BENCH_DIRECT_DIR` ລະບຸ ຈະມີ priority ແລະ exclusive, ເມື່ອບໍ່ໄດ້ set ຈະ probe ແທ່ນ temp ຂອງ system, `/var/tmp` ແລະ ແທ່ນປັດຈຸບັນ ຕາມລຳດັບ; ຖ້າ `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) ພົ່ງໜຶ່ງ fail ຈະ skip, ບໍ່ເລີຍ silently fallback ໄປ page cache ແລ້ວຍັງ mark `direct = true`. `compio` ທີ່ Linux ບ່ອນ `reactor` ຈະບັນທຶກເປັນ `io_uring`.

`meta.profile` ບັນທຶກຄ່າທີ່ສະທ້ອຍໃຊ້ຈິງທີ່ `Runtime::profile()` ແລະ `Runtime::cap()` ສະແດງ, `preset` ຈະບັນທຶກ tier ທີ່ຖືກຮ້ອງຫາສະເພາະ. ຕົວເລກລວມມັດ `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` ແລະ `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` ແລະ `poll_us`, `net_busy_poll_us`, `napi`, ແລະ capability bits `cap_sqpoll` / `cap_iopoll` / `cap_napi`. `SqPoll` / `IoPoll` / NAPI ທີ່ kernel ຍ້າກ ຫຼື ຫຼຸດລະດັບ ຈະສະແດງຜ່າ tier ທີ່ເຊື່ອມຮວມ ແລະ `napi = false`, ຈະບໍ່ຕັ້ງຄ່າທີ່ຮ້ອງຫາເປັນຄ່າຈິງ.

ໃນ host ດຽວກັນ ຈະຄິດໄລ່ speedup ໃນ group ທີ່ `direct`, ຈຳນວນ thread, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, capability bits, `sq_cap` ແລະ `max_blocking` ທັງໝົດເທົ່າກັນກ່ອນ, ຖາມໂຖກປ່ອນ Direct I/O ກັບ page cache, single-thread ກັບ multi-thread, ຫຼືແຖວທີ່ hardware tier ຕ່າງກັນ ເຂົ້າໃນ average ດຽວກັນ.

ການ aggregation ລະຫວ່າງ host ຈະ merge ຕາມ intent key ທີ່ບໍ່ກ່ຶ່ງກັບ host (scene, `direct`, ຈຳນວນ thread, `preset`, polling strategy, NAPI ແລະ capability bits), `page_byte`, `sq_cap`, `max_blocking` ລັງ effective ໃນ fairness key ຂອງ host ດຽວກັນ; ດັ່ງນັ້ນ host ທີ່ page size ຫຼື ring depth ຕ່າງກັນກໍ່ສາມາດ aggregate ເປັນ geometric mean ໜຶ່ງ, ບໍ່ຖືກ split ເປັນ groups ຫຼາຍໆທີ່ບໍ່ສາມາດບວກກັນໄດ້. ແຖວຄູ່ແຂ່ງທີ່ບໍ່ມີ `profile` ຈະ follow group ຂອງແຖວ `hio` default ໃນ scene ດຽວກັນ, ເພື່ອໃຫ້ control group ຍັງຄົບຖ້ວນ; ແຖວ historical cache ທີ່ບໍ່ມີ `meta` ທັງໝົດ ຈະຖືກໄວ້ໃນ legacy data group ແຍກ, ບໍ່ mix ກັບ tier ວັດແທກຕົວຈິງໃດໆ. `reqwest` ແລະ `hyper` ເກີນແຕ່ກັນເປັນແຖວຕ່າງຫາກ, ບໍ່ລວມເປັນ high-level/low-level client ແດວກັນ. ລາຍລະອຽດຕົ້ນສະບັບເກີນທັງໝົດ ແລະ metadata, ເພື່ອໃຫ້ audit ຕາມເງື່ອນໄຂໄດ້.

### Hardware tier ແລະ NAPI ຕົວປຽບ

`net/tcp_echo_64b` ນອກຈາກລາຍການ hio ເອັດຕະໂນມັດແລ້ວ, ຍັງ register ຕື່ມ 3 tier ຕົວປຽບຕົກແທ້ ແລະ 1 ຕົວປຽບ NAPI, ທັງໝົດໃຊ້ suffix ຂອງການຈັດການແຕກຕ່າງກັນ, ດັ່ງນັ້ນ ID ຂອງລາຍການເອັດຕະໂນມັດ ແລະ ຄວາມໝາຍຂອງລາຍການ ບໍ່ປ່ຽນ, ແລະ ບໍ່ຈະເຂົ້າໄປໃນການລວມເອັດຕະໂນມັດ:

- `hio-latency`: `.preset(ProfilePreset::Latency)`, ຫຼຸດຫວ່າງຂອງ time wheel ແລະ ແຕະ in-flight budget; preset ບໍ່ຢ່າງຈາກ poll mode.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, ຕື້ມ ring depth ແລະ ກ້າວໃຊ້ງ່າງ.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, ຫຼຸດ ring depth ແລະ blocking pool ceiling.
- `hio-napi`: ນຳ read runtime tier ທີ່ probe, ຕັ້ງ `napi = true` ແລະ ໃຫ້ socket busy-poll budget, ໃຫ້ driver ນຳຈັດຕັ້ງ NAPI ໃນໄລຍະ build ຕົວຈິງ. ວັດແທກພຽງແຕ່ເມື່ອ Linux ແລະ kernel ຍອມ register (`Runtime::profile().napi` ເປັນ true); ບໍ່ດັ່ງນັ້ນ ແຖວນີ້ຈະໄດ້ຮັບ `meta.skip_reason` ຂຽນເຫດຜົນ, ແລະບໍ່ເຂົ້າໃນຕາຕະລາງລາຍລະອຽດ.

ລາຍການປຽບຂ້າງເທິງຈະສະແດງຢູ່ລັບງານຂ້າງລາຍການ hio ເອັດຕະໂນມັດ; ຂໍ້ມູນລວມ geometric mean ຈະຄຳນວນພຽງແຕ່ລາຍການເອັດຕະໂນມັດທີ່ຢູ່ໃນກຸ່ມດຽວກັບຜູ້ສ່ວນ, tier ແລະ NAPI ບໍ່ຈະຖືກແປກເຂົ້າ.

ຂໍ້ມູນລວມຈະໃຫ້ geometric mean speedup ຂອງ scene ແລະ ກຸ່ມທັງໝົດທີ່ປຽບທຽບໄດ້ກ່ອນ, ຕໍ່ໄປຈະລາຍລາຍການແຕ່ລະ scene ຂອງ hio ທີ່ໄວສຸດ, ຜູ້ສ່ວນດີສຸດ ແລະ ເວລາ median ຂອງທັງສອງ. ຜົນຈາກເຮືອກວມໜຶ່ງເທົ່ານັ້ນຈະບັນທຶກຊື່ເຮືອກວມທີ່ວັດແທກໄວ້, ບໍ່ເຮັດໃຫ້ເບິ່ງຄືເປັນຫຼາຍເຮືອກວມ.

NAPI ເປັນ disabled ໂດຍ default, explicit tier ກໍ່ act ຕໍ່ແຖວປຽບທຽບເທົ່ານັ້ນ; `RuntimeBuilder::new()` ຕົ້ນຕໍ່ຍັງ walk ຜ່ານ `Balanced` tier. ແຖວປຽບທຽບໃໝ່ຈະ change registry fingerprint, ເມື່ອ merge ຜົນຕ້ອງ run ໃໝ່ full ໃນທຸກ host ໂດຍ build ດຽວກັນ.

## ແຜ່ນກ່າວ

- `buf`: ແຕ່ງແລະຫຼຸດ (4 tier 64B～1MB), handle clone, range view, ຂຽນໃສ່ buffer. `hio_buf` ປຽບທຽບກັບ `Vec` ແລະ `bytes`. ການແຕ່ງ, ເອົາ pool, range view ແລະ handle clone ຂອງ `bytes`/`hio_buf` ບໍ່ຍ້າຍ byte, ສະແດງພຽງ ops/s; ມີພຽງ `Vec` bulk copy ແລະ ຂຽນໃສ່ buffer ທີ່ສະແດງ byte rate.
- `slab`: slot register ແລະ unregister ແລະ hot key lookup. `hio_slab` dense `Slab` ປຽບທຽບກັບ `slab` ທີ່ບໍ່ມີ generation check; `GenSlab` ທີ່ມີ generation ແລະ `PagedSlab` ວາງ page ຈະປຽບທຽບກັບ `slotmap` ທີ່ກວດ generation ເທົ່າກັນ, overhead ຂອງ protection layer ເອງ ແລະ overhead ທີ່ຜູ້ສ່ວນຕ້ອງຊຳລະເພື່ອ generation safety ຈະເຫັນໄດ້ແຕ່ກະ.
- `queue`: round-trip ໃນ single-thread, cross-core SPSC ແລະ 4P4C fan-out. `SpscRing`, `MpmcRing`, `OneSpsc` capacity 1024 ປຽບທຽບກັບ `ArrayQueue` ຂອງ `crossbeam-queue`, SPSC ring ກໍ່ປຽບທຽບກັບ `rtrb`; unbounded segmented `SpscSeg`, `MpmcSeg` ປຽບທຽບກັບ `SegQueue`. ສູນກາງ cross-core ແຕ່ລະ batch 65536 messages, timing ຕາມ fixed batch, single-pass latency ແລະ tail latency ໃນຕາຕະລາງແມ່ນຄ່າຂອງ batch ນັ້ນ, throughput ທຳແໜ່ງ convert ເປັນ messages/s. Cross-core batch ນຳຈັກ work ໄປໃນ resident work pool ເທົ່ານັ້ນ, ບໍ່ rebuild thread.
- `spawn`: empty task spawn ແລະ join, yield round-trip, 64-task batch spawn, cross-core mesh remote wake, blocking offload ໜຶ່ງ ແລະ 64-concurrent. `hio_exec` ປຽບທຽບກັບ `tokio` (single-thread ແລະ multi-thread), `smol`, `compio`, Linux ມີ `monoio` ດ້ວຍ; `spawn/remote_wake` ໃຊ້ `hio_mesh::Sharded` ນຳຈັກ work ໄປລະຫວ່າງ 4 resident shards; `spawn/blocking_round` ແລະ `spawn/blocking_batch64` ໃຊ້ `hio_exec::spawn_blocking` ປຽບທຽບກັບ `tokio::task::spawn_blocking`, ທັງສອງສູດ preserve runtime default blocking pool width (hio default cap 16, tokio default 512). ແຖວ multi-thread `tokio` ໃຊ້ `tokio::spawn` ນຳ batch work ໄປໃນ work-stealing threads ຕາມຄຳນຳ, ບໍ່ spin ໄວ້ໃນ `LocalSet`.
- `timer`: cancel ຫຼັງຈາກ sleep setup, bulk expiry ຂອງ concurrent sleeps ຕຶ່ນໜຶ່ງ, fast-path timeout ສຳລັບ request ທີ່ ready. ສູນກາງ virtual clock (`timer/fire_batch_virtual`, hio ແລະ tokio ທີ່ pause ໄປ) ແລະ ສູນກາງ real wall-clock (`timer/fire_batch`, runtime ອື່ນ) ໃຊ້ scene ID ຕ່າງກັນ, ລາຍການບໍ່ນຳ clock ທັງສອງເຂົ້າໃນ comparison ດຽວກັນ; `Work::Op` batch count (batch × concurrency) ຂອງແຕ່ລະ scene ຄົມໃນ runtime ທັງໝົດ.
- `sync`: uncontended mutex, rwlock shared read ແລະ exclusive write, semaphore, oneshot, bounded mpsc, notification ping-pong. `hio_sync` ແລະ `tokio::sync` ຈະປຽບທຽບໃນ same-stack runtime ຂອງມັນເອງ.
- `signal`: ແຕ່ລະຮອບຈະ send signal ໃຫ້ຕົນເອງ 1 ຄັ້ງ ແລະ ຢາກກະຈັດ, ວັດແທກ kernel delivery ແລະ runtime wake path. `hio_signal` ໃຊ້ `SIGUSR1`, `tokio::signal` ໃຊ້ `SIGUSR2`, ສອງ handler ສາມາດຢູ່ດຽວກັນໃນ process ເດືອ; ທຳມະສິດ Unix ຈະ register scene ນີ້.
- `chan`: blocking full matrix ແລະ async matrix ທີ່ໃຊ້ stack ດຽວກັນ.
  - Blocking matrix: capacity 1, bounded 100, unbounded, ປົກກຸ້ມ `spsc`, `mpsc` (1/2/4/8/16 producers) ແລະ `mpmc` (2/4/8/16 symmetric fan-out), ຈາກນັ້ນ `select` (round-robin/random/priority), weighted multiplexing (`multiplex`), wait groups ແລະ async `oneshot`.
  - ຄູ່ແຂ່ງ: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; `hio_chan` ຖືກຕິດຕັ້ງທັງໝົດ. Producers/consumers ຂອງ blocking batch ຕົ້ນຕໍ່ຢູ່ໃນ process-level work pool, ໃນ batch ນຳຈັກ work ເທົ່ານັ້ນ.
  - Async matrix `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, ລວມ park rows capacity 1 `rt_spsc_park`, `rt_mpsc4_park` ແລະ control rows ທີ່ບັງຄັບ asymmetric `rt_spsc_park_asym`, `rt_mpsc4_park_asym` (ຊື່ການຈັດຕັ້ງ `hio-chan-asym`), throughput rows ທີ່ບັງຄັບ SC control `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc` (ຊື່ການຈັດຕັ້ງ `hio-chan-sc`).
  - ກົດໜ່ວຍເລືອກຂ້າງ: ເມື່ອຄວາມສາມາດ `<= 256`, `bounded_async` ໂດຍຄັ້ງຈຳເລັດຈະໃຊ້ SC ຊຸດສົມ, ແຖບຢຸດຂອງ `_asym` ປຽບທຽບຈະບັງຄັບໃຊ້ຂ້າງອື່ນ; `./tool/benchGuard.js` ໃຊ້ອັດຕາສ່ວນກາງຂອງສອງກຸ່ມເພື່ອກຳນົດຂີດຈຳກັດການກັບຄືນ. `rt_select4_typed_rr` ແລະ `rt_select4_rr` ໃຊ້ໂພທອກອນດຽວກັນ ປ້ຳກົນດຽວກັນ, ທຸງແທນ selector ເປັນ `TypedSelect` (shell ປະເພດດຽວກັບ `Select`) ເພື່ອຢັ້ງຢືນວ່າ shell ປະເພດບໍ່ໄດ້ນຳເອົາຄ່າໃຊ້ຈ່າຍເພີ່ມເຕີມມາ; `rt_*_local_b100` ໃຊ້ endpoint ສ່ວນຕົວ `!Send`, ລົງທະບຽນສະເພາະໃນ `HioCore` ເສັ້ນດຽວ.
  - ຂໍ້ກຳນົດຂອງຄູ່ແຂ່ງ: `hio_chan` async endpoints ໄຫຼ່ໃນ `hio_exec`, `select` ໃຊ້ `SelectMode::Rr`, `multiplex` ໃຊ້ `Multiplex` ທີ່ມີ 4 rings ຕ່າງກັນ, `oneshot` ໃຊ້ native implementation; spsc/mpsc ຂອງ `tokio` ໃຊ້ `tokio::sync::mpsc`, `rt_select4_rr` ແລະ `rt_multiplex4` ທັງສອງໃຊ້ `tokio::select!` ທີ່ມີ 4 channels ຕ່າງກັນ ແລະ ປ່ຽນ rotation start (cancel-safe, ບໍ່ drop message), `rt_oneshot` ໃຊ້ `tokio::sync::oneshot`, `rt_mpmc4_b100` ຖືກ skip ເພາະ mpsc receiver ບໍ່ສາມາດ clone ໄດ້; `async-channel`, `kanal` ແລະ `crossfire` ບໍ່ມີ 4-way async select/multiplex ຕົ້ນສະບັບ, ແຖວສະແດງໃຊ້ truly-suspending fair `select`, `rt_oneshot` ໂດຍ independent sender task ນຳ receiver suspend, oneshot ຂອງ `async-channel`/`kanal` ໃຊ້ `bounded(1)` ສ້າງ single handoff.
- `net`: loopback TCP, UDP ແລະ Unix domain scenes.
  - Scenes: 64B echo, 64-connection concurrent echo, 4KiB L4 proxy, 64KiB pipe flow, connection establishment rate, UDP ping-pong, 64-packet UDP batch, `net/udp_managed_64` (ປຽບທຽບ managed pooled receive ກັບ classic caller-buffered receive ທີ່ loopback server ດຽວກັນ), Unix domain echo ແລະ 4-core echo mesh.
  - ຄູ່ແຂ່ງ: `std::net`, `tokio`, `smol`, `compio` (Linux ມີ `monoio` ດ້ວຍ) ແລະ `hio_tcp`/`hio_udp`/`hio_uds`.
  - Single-thread model: single-connection echo, L4 proxy, UDP ping-pong, 64-packet UDP batch, connection establishment rate (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) ແລະ pipe flow ດັ່ງກ່າວ 2 (`net/tcp_pipe_64k`, `net/uds_echo_64k`) ໃຫ້ client ແລະ server tasks ຮ່ວມ runtime thread ເດີ່ກັນ, ຄົມກັບ peer model ຂອງ `tokio`/`smol`/`compio`, ເພື່ອບໍ່ນຳ cross-thread wake scheduling latency ເຂົ້າໃນ transfer cost. ແຖວ hio ຂອງ `net/udp_batch_64` ໃຊ້ thread ໜຶ່ງເທົ່ານັ້ນ, ທັງສອງສູດໃຊ້ non-blocking batch receive ບວກ yield, ບໍ່ເຂົ້າ driver park.
  - ແບບຈຳລອງ 2 ເທຣດ: ການ echo 64 ການເຊື່ອມຕໍ່ (`net/tcp_echo_multi_64`) ແລະ `net/udp_managed_64` ແບບຈັດການ/ແບບດັງເດີມ ສອງແຖວຍັງຄຸ້ມກັບເທຣດເຊີບເວີແຍກອອກ; ກໍລະນີທຳອິດ hio ເຮັດວຽກ 2 ເທຣດ (ລູກຄ້າ 1 + ເຊີບເວີ 1), `std` ໃຊ້ work pool ທີ່ຄຸ່ມຢູ່, ຄັ້ງທຳອິດເຂົ້າສູ່ການທົດສອບຈະສ້າງເທຣດຕາມຈຳນວນໂຕວຽກ concurrent, ຫຼັງຈາກນັ້ນນຳໃຊ້ຊ້າງ batch, ວັດແທກແບບຈຳລອງ async single-core ເທົ່ານັ້ນ, ບໍ່ປະສົມກັບແບບຈຳລອງຈຳນວນ core ເທົ່າກັນ.
  - ໂຄງສ້າງການຈັດການ: `bench/suite/src/case/net/scene.rs` ໃຊ້ `NetRt` ຕົວປັບໃຫ້ເຂົ້າກັບ trait ເພື່ອຂຽນຕົວເຊີນແຕ່ລະສະຖານະການພຽງຄັ້ງດຽວ, `tokio`, `smol`, `std`, `compio` (Linux ຍັງມີ `monoio`) ແຕ່ລະໂຕພຽງແຕ່ຈັດການ type ແລະ ຕົວປັບການສົ່ງ-ຮັບ; `hio` ເຫດຍ້ອນເທຣດສະເພາະ ແລະ grid ຈຶ່ງຈັດການເປັນເອກະລາດ, ນຳໃຊ້ຊ້າງພຽງ constant ແລະ ລາຍການລົງທະບຽນ.
  - ວົງຈອນຊີວິດ: ເມື່ອລົງທະບຽນສະຖານະການ steady-state ຈະສ້າງພຽງ runtime handle ເທົ່ານັ້ນ, ບໍ່ເປີດ socket ແລະ ບໍ່ສ້າງເທຣດ; ຫຼັງຈາກ `prep` ຄັ້ງທຳອິດສ້າງ chain ແລ້ວຈະນຳໃຊ້ຊ້າງ batch, ເມື່ອທຳລາຍຈະປິດການເຊື່ອມຕໍ່ ແລະ ກູ້ຄືນເທຣດງານ.
  - ລາຍລະອຽດໂປຣຕອໂຄລ: ການເຊື່ອມຕໍ່ hio ແມ່ນຖືກນຳໃຊ້ຊຶ່ງກັນໄປລະຫວ່າງ batch (cross-batch reuse), TCP socket ທັງໝົດກະຕຸ້ນໃຊ້ `TCP_NODELAY`, ຂຽນເຕັມ `write_all`, ກວດສອບ EOF ດ້ວຍ `got == 0` ແລ້ວຈັດການປິດ.
- `fs`: 64MiB sequential read (1MiB blocks), 4KiB random read (hot page cache), 64MiB sequential write (1MiB blocks), file toggle, 4×4KiB batch vector write, ຈາກນັ້ນ hio ມີ 4KiB Direct random read, 4KiB Direct random write ແລະ QD=16 high-queue-depth Direct read.
  - ຄູ່ແຂ່ງ: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` ແລະ `hio_fs` ປຽບທຽບໃນ host ດຽວກັນ.
  - Buffer ແລະ cleanup: buffers ເກີນ pre-allocate ນອກ timing loop ແລະ ໃຊ້ຊ້ານລະຫວ່າງ batch, write targets ຖືກ `truncate` ທຳແໜ່ງ explicit. Temp files ຖືກ delete ໂດຍ RAII guard: write targets release ເມື່ອ case ເຜົນ, shared data files ຖືກ delete ທາງການ unified ໃນ end ຂອງ run ທັງໝົດ (ລວມ panic unwind). `1m`, `4k` ໃນ scene name ໝາຍເຖິງ block length; sequential read ແລະ sequential write ລ້ວງ move 64MiB.
- `req`: HTTP/1.1 ແລະ HTTPS keep-alive connection reuse, 16 concurrent requests ແລະ 64KiB response body.
  - Client: `hio::req`, high-level async `reqwest` (`resp.bytes().await`) ແລະ low-level `hyper 1.x`; server ຕົ້ນຕໍ່ຢູ່ນອກ timing batch, async clients ບໍ່ fallback ໄປ blocking APIs.
  - ຄວາມເປັນທຳມະດາ: `hyper` ມີ 2 ແຖວຄື tokio single-thread (`hyper-ct`) ແລະ 4 worker multi-thread (`hyper-mt`), ແລະ ໃຊ້ loopback server ໂຕດຽວກັບ `hio`/`reqwest`, ໃຊ້ HTTP/1.1 connection reuse ໂຕດຽວກັນ, ໃຊ້ TLS provider ໂຕດຽວກັນ (rustls + Graviola) ແລະ ຍັກເລີກ session ticket; `reqwest` ແລະ `hyper` ແຍກ label ອອກໜ່າຍໆ, ບໍ່ລວມເຂົ້າກັນ. ລາຍງານ wall-clock time ຕໍ່ request (`ns_med`) ແລະ ຈຳນວນ request ຕໍ່ວິນາທີ, ແຖວທີ່ມີ response body ໃຫຍ່ຈະນັບຕາມ byte throughput.
- `tls`: TLS 1.3 full handshake (`tls/handshake_full`), session resumption handshake (`tls/handshake_resume`), 4KiB echo, 16MiB one-way flow. `hio_tls` ໄຫຼ່ເທິງ `hio_tcp` ປຽບທຽບກັບ `tokio-rustls`; ຕົ້ນ server ໃຊ້ thread ແລະ runtime ແຍກກັນ, ກຸ່ມ full handshake ປິດ session ticket, ກຸ່ມ resume server ໃຫ້ ticket ແລະ client ໃຊ້ session store ເດີ່ກັນ; echo ແລະ one-way flow ສ້າງ connection ໃນ batch ທຳອິດ ແລ້ວໃຊ້ຊ້ານ hot connection ລະຫວ່າງ batch ຕໍ່ໄປ, ວັດແທກພຽງ transfer ເທົ່ານັ້ນ, ບໍ່ນຳ handshake ເຂົ້າໃນແຕ່ລະ sample. Sockets ທັງໝົດ enable `TCP_NODELAY`.
- `dns`: static record hit, loopback UDP full-path query, 64 concurrent same-name queries ແລະ pure codec microbenchmark. `hio_dns` ປຽບທຽບກັບ `tokio` minimal baseline: hit scene ໃຊ້ raw hash table ເປັນ lower bound, query scene ປິດ cache ວັດແທກ codec, send/receive ແລະ decode cost ຕົວຈິງເທົ່ານັ້ນ; `dns/singleflight_64` ຢືນຢັນວ່າ hio ລວມ 64 waiters ເປັນ in-flight query ໜຶ່ງ, tokio baseline ອອກ 64 datagrams. `dns/codec_encode_query` ແລະ `dns/codec_decode_reply_a4` ໃຊ້ name ແລະ 4 A records ດຽວກັນ, ປຽບທຽບ `hio_dns` stack codec ກັບ `hickory-proto` 0.26. `hickory-resolver` ຈະນຳເຂົ້າ full async DNS stack ທີ່ cache/transport/singleflight default ຕ່າງກັນທັງໝົດ, ດັ່ງນັ້ນຍັງບໍ່ຈັດຕັ້ງ.
- `mock`: `hio_mock` full-path echo regression ແລະ chaos overhead multiplier, ບໍ່ມີຜູ້ສ່ວນແຂ່ງຂັນ.

## ເຊື່ອມຕໍ່ benchmark

trait ເປັນຕົວແປກະຈາຍ: sync scenes ຈັດຕັ້ງ `SyncCase`, async scenes ຂຽນໃນ `Drive` adapter ໜຶ່ງຄັ້ງ ແລ້ວ instantiate ໃນ runtime ທັງໝົດ, channel libraries ຈັດຕັ້ງຕາມ topology ເປັນ `ChanLib` (blocking), `MpmcLib` (multiple consumers) ຫຼື shared `RtLib` (async endpoints, blocking ແລະ `rt` matrix ໃຊ້ flavour ດຽວກັນ). ຄູ່ແຂ່ງຕັດຕາມ `bench-库名` feature ແຍກກັນ, `bench` feature ລວມທັງໝົດ; `monoio` ສ້າງພຽງໃນ Linux `bench-monoio` feature ເທົ່ານັ້ນ, ບໍ່ເຂົ້າໃນ Darwin/Windows dependency graph.

ຮີບໄວໃນຄອມພິວເຕີນີ້:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

ໂປຣເກຣມ benchmark ໃຊ້ proﬁle ກະປະ `bench`: Cargo ຈະບັງຄັບ `panic = "unwind"` ສຳລັບ target bench, ສ່ວນ proﬁle `release` ໃຊ້ `panic = "abort"`.

`--filter` ຕັດຕາມ scene ນຳ ໂດຍ substring, `--imp` ຕັດຕາມ implementation ນຳ ໂດຍ substring, ສາມາດ overlay ດ້ວຍກັນ. ລະໜາຍ implementation ໜຶ່ງດຽວ ໃຫ້ເຄື່ອນໄຫວກັບ `sample`, `perf` ອາໄວຊະນິດໄດ້ງ່າຍ. `--exact` ປ່ຽນທັງສອງເປັນ exact match: ນຳ scene ໜຶ່ງຄື prefix ຂອງ scene ທີ່ຢູ່ຂ້າງຄ້າງ (`chan/rt_spsc_b100` ແລະ ລາຍການປຽບ forced SC ຂອງມັນ `chan/rt_spsc_b100_sc`), substring filter ຈະຕັດທັງສອງລາຍການສະເໝີ, ແຕ່ process-level count ບໍ່ສາມາດແຍກລົງລາຍການໄດ້, ຕ້ອງໃຊ້ exact match ເພື່ອຕັດພຽງ 1 ລາຍການ. `--sec` ກຳນົດ target seconds ຂອງ timing sample ໜຶ່ງ, ຮັບພຽງຄ່າລະຫວ່າງ 0.001 ຫາ 1, ນອກເຂດ error ແລະ exit ຕະຫຼອດ, ບໍ່ truncate ບິນ; ເມື່ອ filter ແລ້ວບໍ່ມີ test case ທີ່ວັດແທກໄດ້ ກໍ່ exit ດ້ວຍ non-zero code ເຊັ່ນກັນ, ແລະ ຕາມ hint ໃຫ້ປ່ຽນໃຊ້ `--filter` ທີ່ກວ້າງກວ່າ retry.

`--out` ລະບຸ report file ຈະ rewrite ໜຶ່ງຄັ້ງຫຼັງຈາກ case ໜຶ່ງຢ່າງຮ້າໄລຍະສຸດ, ເມື່ອ case ໜຶ່ງ hang ເຖິງ case ທີ່ຮ້າໄລຍະສຸດແລ້ວຍັງຢູ່ໃນ file, ສາມາດ merge ກັບຜົນທີ່ rerun ຕາມ category ໄດ້; ພຽງ exit ຢ່າງປະກິດຈະໝາຍເຖິງ run ທັງໝົດຄົບຖ້ວນ, collector ຍັງໃຊ້ exit code ແລະ registry fingerprint ກຳນົດວ່າຜົນພຽງພໍບໍ່.

ການທົດສອບ ແລະ ການສ້າງເອກະສານດ້ວຍປຸດດຽວ (ລາຍການ host ຢູ່ໃນອາເຣເຢທີ່ນຳອອກຂອງ `~/.config/action/bench.js`; ເມື່ອຂັ້ນຕີ່ `--local` ຕົວດຽວ ບໍ່ຈຳເປັນຕ້ອງມີການຕັ້ງຄ່ານີ້):

```sh
./bench/suite/bench/bench.js                        # ທຸກໆ host
./bench/suite/bench/bench.js --local                # ອັບເດດແຕ່ host ນີ້ເທົ່ານັ້ນ (ໂດຍຄວາມພາກພູມຈະເອົາ hostname)
./bench/suite/bench/bench.js --local c1             # ອັບເດດແຕ່ cache ຂອງ host ນີ້ທີ່ຊື່ c1 (ຫຼື --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # ເຮັດໃໝ່ແຕ່ host ທີ່ກຳນົດ ແລະ ລວມ cache ທີ່ມີຢູ່ຂອງ host ອື່ນໆ
./bench/suite/bench/bench.js --local c1 --offline   # --offline ສາມາດໃຊ້ຄູ່ກັບໂໂມດໃດກໍໄດ້, ຂ້າມການ upload S3 ແລະ ຮັກສາ link SVG ທີ່ມີຢູ່ໄວ້
./bench/suite/bench/bench.js --render --offline     # ເຮັດ render ແຜນພາບ ແລະ ເອກະສານໃໝ່ໂດຍອີງໃສ່ cache ເທົ່ານັ້ນ
```

ທຸກໆ host ດຳເນີນການດ້ວຍຕົນເອງ: ຖ້າ host ໃດລົ້ມເຫຼວ ບໍ່ຈະກະທົບຕໍ່ host ອື່ນໆ; host ທີ່ລົ້ມເຫຼວຈະບໍ່ໃຊ້ຜົນເກົ່າມາປ່ຽນແທນລາຍງານປັດຈຸບັນ; ການປັບປຸງສ່ວນ (`--local` / `--host`) ໂດຍຄັ້ງຈຳເລັດຈະຮັກສາ cache ທີ່ມີຢູ່ຂອງ host ອື່ນໆ ແລະ ລວມເຊື່ອມສະຫຼຸບເມື່ອສ້າງຮູບແລ້ວ. host Linux ໂດຍຄັ້ງຈຳເລັດຈະໃຊ້ `glibc` ເດີມ (`unknown-linux-gnu`) ເພື່ອປະກັດ ແລະ ດຳເນີນການທົດສອບ, ເພື່ອຫຼີກລ່ຽງການກະທົບຂອງ allocator `musl` ຕໍ່ຂໍ້ມູນ throughput. ຖ້າມີ host ທີ່ລົ້ມເຫຼວ, ສະກິດສະໜາມຈະລາຍການເຫດການລົ້ມເຫຼວ ແລະ ເລີກດ້ວຍ exit code ທີ່ບໍ່ແມ່ນສູນ.

## ພິສັດລະດັບ process

`./tool/perfAudit.js` ເຊກກູ້ພິສັດທີ່ steady-state median ຕອບບໍ່ໄດ້, output ຕັ້ງທີ່ `target/perf/<run_id>/<host>/`, ເມື່ອ exit ຫຼື ຮັບ signal ຈະ clear ໜ້າຈິ່ງຕື່ມໄວ້:

```sh
./tool/perfAudit.js hyperfine   # ເລີ່ມຕົ້ນເຢັນ: net/tcp_conn_rate ແລະ fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` ຈັດອັນດັບໃຫ້ໃຊ້ `sync; echo 3 > /proc/sys/vm/drop_caches` ເປັນ `--prepare` ເປັນຫຼັກ, ເມື່ອ kernel ລະເວັ້ນກໍ່ຮັກຖອນເປັນ warmup ດົນກວ່າ; `asm` ສ້າງຜະລິດຕະພັນຂອງ `hio --bench audit_atomic` ແລ້ວໃຊ້ `objdump` ລາກ machine code ຂອງ symbol ທີ່ກຳນົດ (ໃຊ້ `--package`/`--bench`/`--example` ປ່ຽນ target ໄດ້); `mca` ສົ່ງ symbol ດຽວກັນໃຫ້ `llvm-mca` ເພື່ອອອກຕາຕະລາງ bottleneck; `strace` ຈັດໜັງສືຈຳນວນ system call ເຊັ່ນ `epoll_wait`/`io_uring_enter`/`read`/`write`. `--runs` ກວດວ່າຕ້ອງເປັນຕົວເລກຖ້ວນບວກ, `--warmup` ກວດວ່າຕ້ອງເປັນຕົວເລກຖ້ວນບໍ່ລົບ, `--symbol` ຕັດດ້ວຍ comma ແລ້ວຕ້ອງເຫຼືອ symbol ຢ່າງໜ້ອຍໜຶ່ງ; ແຕ່ subcommand ທີ່ເຮັດຈິງຈຶ່ງສ້າງ subdirectory ຂອງ output ທີ່ກ່ຽວຂ້ອງ. ເຄື່ອງມືຕ້ອງການ native compile ຢູ່ກະດານບ້ານ; remote host ຍັງບໍ່ມີ unified routing, ສາມາດໃຊ້ SSH ເຮັດ script ໂດຍກົງໃນ target machine ໄດ້ (`tool/testRun.js` ແລະ run wrapper ອື່ນໆຍັງບໍ່ເຂົ້າ `perfAudit.js`, ຈະເຊື່ອມຕໍ່ຕໍ່ໜ້າ).

## ວຽກງານຕໍ່ໜຶ່ງໜ່ວຍ ທີ່ບໍ່ກ່ຽວຂ້ອມກັບ load

`./tool/insBench.js` ໃຊ້ `perf stat` ນັບວ່າ scene ໜຶ່ງເຮັດວຽກເທົ່າໃດ, ບໍ່ແມ່ນວັດວ່າມັນໃຊ້ເວລາເທົ່າໃດ: ງ່າງ process ໃກ້ຂ້າງ, turbo boost ແລະ frequency cap ຈະເຮັດໃຫ້ `ns_med` ປ່ຽນປັດຊ້າຍຊ້າ, ແຕ່ instruction count ບໍ່ປ່ຽນ. ດັ່ງນັ້ນເວລາຕັດສິນວ່າ "ການປ່ຽນແປງນີ້ຫຼຸດອັດຕາໂຕຈິງບໍ່" ໃຊ້ມັນ, ເວລາຕັດສິນວ່າ "ຜູ້ໃຊ້ຕ້ອງໄດ້ເທົ່າໃດ" ກ່ອນໃຊ້ `ns_med`.

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` ປົກກຸ້ມ benchmark process ທັງໝົດ: warmup, calibration ແລະ timing samples ທັງໝົດ run ແຖວດຽວກັນ, ດັ່ງນັ້ນເຄືອ່ໃຊ້ຈະ rebuild unit count ທີ່ process ເຮັດວຽກຈິງຕາມ sampling structure ຂອງ `hio_bench` (`iter`, `lat_iter`, `retry_cnt`), ຈາກນັ້ນ convert ເປັນ instructions, cycles, branches, branch mispredictions ແລະ L1 misses ຕໍ່ message (ຫຼື byte, operation). `--repeat` ນຳ median ແລະ ໃຫ້ coefficient of variation ລະຫວ່າງ reps; ໃນ build ດຽວກັນ instruction count ຕື່ມວັດແທກມີ variance ໜ້ອຍ, ລະຫວ່າງ sessions ຍ້ອນ calibration ladder ratio ຕ່າງກັນ ຈະມີ systematic bias ຫຼັກ. `--base` ໃຫ້ baseline ແລະ current binary ວັດແທກແປ່ນກັນຊ້ຳໆ, ກົ່ວ single sequential run ໃນການຕ້ານ drift.

`--check` ຕັ້ງຂຶ້ນຕົວກວດສອບຕົວເອງ (self-check) ທີ່ໃສ່ມາລ່ວງ. ທິດທາງ: `TypedSelect` ແມ່ນໂຄມຊະເໜືອຂອງ `Select`, ຈຳນວນສັງເກດຕໍ່ຫົວໜ່ວຍ instruction ສອງແຖບຄວນຈະຄ້າງກັນໃນຊ່ອງຂີດ (tolerance); ຫຼັງຈາກປັບປຸງ pathway ການຕະຕ້ອງ (wake) ຂອງ selector, ຈຳນວນສັງເກດ ແລະ ຈຳນວນ cycle ຄວນຫຼຸດລົງທັງສອງ, ແລະ ຢູ່ໃນທິດທາງດຽວກັບການປ່ຽນແປງຂອງ `ns_med`.

ການກຳກັດຂອງ benchmark ໂດຍເດືອນເປັນ substring matching, ການນັບແມ່ນຂອງ process ທັງໝົດ, ດັ່ງນັ້ນຄັ້ງໜຶ່ງວັດໄດ້ແບບໜຶ່ງເທົ່ານັ້ນ: ເມື່ອພົບຫຼາຍແບບພ້ອມກັນ ເຄື່ອງມືຈະອັດຕະໂນມັດປ່ຽນໃຊ້ `--exact` ເຮັດໃໝ່, ຖ້າຍັງເລືອກບໍ່ໄດ້ຈຶ່ງເປັນຂໍ້ຜິດ, ບໍ່ແມ່ນໃຫ້ໂຕເລກຜິດທີ່ຖືກຫຼຸດລົງ. ເມື່ອ `perf_event_paranoid` ສູງເກີນໄປ ກໍເປັນຂໍ້ຜິດອອກ ບໍ່ກັບຄືນ 0 ໃນແນວບຸ່ນ.

## ໝາດຕາໜ່ວຍ

ແຕ່ລະຂໍ້ມູນກ່ອນທັງໝົດຈະ calibrate ຈຳນວນ iterations ຈົນກະທັ້ງ batch ໃບບ sampling window, ຈາກນັ້ນວັດເວລາ 15 ຕົວຢ່າງ, ສະເໜີ median, MAD, P05, P95, ແລະ tail latency ຈາກການກວດ 128 ຄັ້ງ single-operation ແບບແຍກ P50 / P99 / P999; ເມື່ອ single operation ສັ້ນກວ່າ clock granularity ຂອງ platform, ການກວດຈະອັດຕະໂນມັດວັດເວລາໃນ batch ຈຳນວນ operations ແລ້ວຮັບໄປ, ນັບ batch ເຂົ້າ `lat_iter`, ເພື່ອຫຼີກເວັ້ນ operations ແບບ nanosecond ຖືກ quantize ເປັນ 0. ສະຖານະ fixed batch (ເຊັ່ນ scan ໄຟລ໌ເຕັມ) ບໍ່ສາມາດແຍກ single operation, ດັ່ງນັ້ນໃຊ້ upper tail ຂອງ batch ທັງໝົດແທນ ແລະ ຮັກສາ fields ໃຫ້ຄົບ (`lat_iter` ເປັນ 0). throughput ອອກໃນຫນ່ວຍ `Work`: ແບບ bytes ໃຫ້ bandwidth, ແບບ messages ໃຫ້ msg/s, ແບບ operations ບໍ່ລັອກ byte rate. ເມື່ອ absolute deviation ຂອງ sample ຜ່ານ median 10%, ຫຼື P95 ຜ່ານ median 1.5 ຄັ້ບ (stall ແບບບາງຄັ້ງ), ກຳນວນວັດໃໝ່ເຫຼືອ 2 ຮຸ່ນ ແລະ ເລືອກຮຸ່ນທີ່ dispersion ນ້ອຍກວ່າ, ຈຳນວນຄັ້ງຮຽນລາຍການລາຍຕາມແບບ, ເພື່ອຫຼີກເວັ້ນ transient occupancy ຂອງ shared machine ໃສ່ summary. ເມື່ອ scenario ດຽວມີ hio implementations ຫຼາຍກວ່າໜຶ່ງ, summary ເລືອກໄວສຸດໜຶ່ງຕໍ່ສົມທຽບກັບ competitor ແບບດີສຸດ. ຂໍ້ໜັກໄປ stderr, stdout ຮັກສາເປັນ JSON ປາບໃຫ້ collector ຕົດຕາ.

ໃນ scenario cross-core blocking channel, ການ thread scheduling ຢູ່ໃນມື OS, build ດຽວກັນອາດລົງໃນ wake-up mode ທ່າງກັນສອງແບບໄດ້, median ຂອງຮອບດຽວ ຜັນປ່ຽນໄປເປັນເທົ່າກັນ. ຄວາມແຕກຕ່າງຍ່ອງ 2 ຄັ້ບ ບໍ່ຄວນຕັດສິນໂດຍຮອບດຽວ, ຕ້ອງກຳນວນວັດໃໝ່ ຫຼື ເພີ່ມ `--sec` ກ່ອນທຽບ.

${ ./bench/detail.md }
