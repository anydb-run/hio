# hio_bench

Cross-runtime benchmark suite for hio components. All benchmark groups — `buf`, `slab`, `queue`, `spawn` (including cross-core grid wakeup and blocking offload), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns`, `mock` — are wired into hio implementations for same-host comparison against competing runtimes.

Every target host runs natively on real hardware; no heterogeneous emulators are used. Hosts with compilation capability compile and execute locally, while pure run-only devices with `build: false` (such as `6t`) are cross-compiled by the build machine designated in `build.js`, and the artifacts are distributed to the actual machine for native execution. Results are collected per host as JSON, deterministic fingerprints are verified during merging, and the final output is rendered as the performance chapter in the documentation.

${ ./bench/overview.md }

## Fairness and Metadata

Each result row carries `meta`: the implementation library version, compile features, runtime thread count, underlying event reactor (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), whether Direct I/O is enabled, whether SIMD is enabled, the skip reason, and a summary of the hardware profile actually in effect for the `hio` runtime, `meta.profile`.

On a Linux host whose kernel does not support `io_uring` (such as Linux 4.9 on `6t`), all `hio` scenarios run through automatic `epoll` fallback; `compio` and `monoio` are skipped on that host and do not affect the Linux fingerprint. Skipped rows are not disguised as 0; the raw JSON includes `meta.skip_reason`. The detailed table lists only rows actually measured, and skipped rows do not participate in aggregation. A failure that only surfaces at runtime likewise costs just one row: when a case throws in the measurement thread (for example, the kernel rejects the socket), the benchmark framework catches this panic, records the entire row as skipped with the reason noted, and continues measuring the remaining rows; multi-host collection is not invalidated by one environmental issue.

Direct I/O rows actually test the target directory at registration time: the directory specified by `HIO_BENCH_DIRECT_DIR` takes precedence and is exclusive; if it is not set, the system temporary directory, `/var/tmp`, and the current directory are probed in order. If any of `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) fails, the row is skipped; it never silently falls back to the page cache and still marks `direct = true`. The `reactor` field for `compio` on Linux is recorded as `io_uring`.

`meta.profile` records the values actually reported by `Runtime::profile()` and `Runtime::cap()`; the requested preset is additionally recorded in `preset`. Fields include `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` and `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` and `poll_us`, `net_busy_poll_us`, `napi`, and capability flags `cap_sqpoll` / `cap_iopoll` / `cap_napi`. When the kernel rejects or downgrades `SqPoll` / `IoPoll` / NAPI, the result shows the post-fallback `interrupt` and `napi = false` — a requested value is never written as if it were a fact.

Within a single machine, speedup ratios are first computed only within groups where `direct`, thread count, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, capability bits, `sq_cap`, and `max_blocking` are all identical; rows for Direct I/O versus page cache, single-thread versus multi-thread, or different hardware profiles must not be placed into the same average.

Cross-host aggregation is then merged by host-independent intent keys (scenario, `direct`, thread count, `preset`, polling strategy, NAPI, and capability bits); `page_byte`, `sq_cap`, and `max_blocking` only take effect in the local fairness key. Therefore, hosts with different page sizes or ring depths can still be aggregated into a single geometric mean instead of being split into multiple groups that cannot be added together. Competitor rows without `profile` inherit the grouping of the default `hio` row for the same scenario, ensuring the control group remains valid; legacy cached results that lack `meta` entirely are placed in a separate old-data group and are never mixed into any measured profile. `reqwest` and `hyper` each form independent rows and are not merged into a single high-level/low-level client. Raw details retain all rows and metadata for conditional review.

### Hardware Profiles and NAPI Comparison

In addition to the default `hio` row for `net/tcp_echo_64b`, three explicit profile comparisons and one NAPI comparison are registered, each with its own implementation suffix. Existing default row IDs and semantics remain unchanged, and these rows do not enter the default average:

- `hio-latency`: `.preset(ProfilePreset::Latency)`, shortens timer wheel ticks and tightens the in-flight budget; the preset does not derive a polling mode.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)` — deeper ring depth and a larger in-flight budget.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)` — reduced ring depth and a lower blocking-pool ceiling.
- `hio-napi`: reads the profile of the probed runtime, sets `napi = true`, and provides a socket busy-poll budget; the driver registers NAPI at actual build time. It is measured only on Linux and when the kernel accepts registration (`Runtime::profile().napi` is true); otherwise the row records the reason in `meta.skip_reason` and does not enter the detailed table.

The comparison rows above are displayed alongside the default `hio` row in the detail table; the geometric mean in the overview counts only default rows grouped with their competitors — profile and NAPI rows are excluded from the default average.

The overview first presents the geometric-mean speedup across all comparable scenes and categories, then lists per scene the fastest hio implementation, the best competitor, and both median latencies. When only one host's results are available, the measured host is stated explicitly; the data is never disguised as a multi-host aggregate.

NAPI is disabled by default; an explicit profile only applies to comparison rows. The default `RuntimeBuilder::new()` still uses the `Balanced` profile. Adding comparison rows changes the registry fingerprint, so merging results requires a full rerun on all hosts with the same build.

## Scenarios

- `buf`: allocate/free (four sizes from 64 B to 1 MB), handle clone, slice view, and write-fill. `hio_buf` is compared against `Vec` and `bytes`. Allocation, pool acquisition, slice view, and handle clone for `bytes`/`hio_buf` do not move bytes — only operations per second are reported; only whole-block copy and write-fill for `Vec` report byte throughput.
- `slab`: slot registration/deregistration and hot-key lookup. `hio_slab`'s dense `Slab` is compared against `slab` without generation validation; `GenSlab` (with generations) and `PagedSlab` are additionally compared against `slotmap`, which also validates generations — the overhead of the protection layer itself and the cost competitors pay for generation safety are both visible.
- `queue`: single-thread round trip, cross-core single-producer single-consumer, and four-producer four-consumer fan-out. The capacity-1024 `SpscRing`, `MpmcRing`, and `OneSpsc` are compared with `crossbeam-queue`'s `ArrayQueue`; the single-producer single-consumer ring is also compared with `rtrb`; the unbounded segmented `SpscSeg` and `MpmcSeg` are compared with `SegQueue`. Cross-core scenarios use 65536 messages per batch and are timed in fixed batches; the single-run time and tail latency in the table are the time for that batch, and throughput has been converted to messages per second. Cross-core batches only submit tasks to the resident worker pool and do not recreate threads.
- `spawn`: empty-task spawn and join, yield round trip, 64-task batch spawn, cross-core mesh remote wakeup, and single and 64 concurrent blocking offloads. `hio_exec` is compared with `tokio` (single-thread and multi-thread), `smol`, and `compio`; on Linux there is also `monoio`. `spawn/remote_wake` is round-robin dispatched by `hio_mesh::Sharded` across four resident shards; `spawn/blocking_round` and `spawn/blocking_batch64` compare `hio_exec::spawn_blocking` with `tokio::task::spawn_blocking`, with both sides retaining the runtime's default blocking-pool width (hio default cap 16, tokio default 512). Multi-threaded `tokio` rows really submit batch tasks to work-stealing worker threads via `tokio::spawn`, rather than spinning on a `LocalSet`.
- `timer`: cancel-after-arm sleep, batch expiry of thousands of concurrent sleeps, and timeout fast path for already-ready requests. Virtual-clock scenarios (`timer/fire_batch_virtual`, hio and tokio with paused time) and real wall-clock scenarios (`timer/fire_batch`, the remaining runtimes) use different scenario IDs, so the report never places the two clock types in the same comparison; the batch count of `Work::Op` (batches × concurrency) for each scenario is kept consistent across all runtimes.
- `sync`: uncontended mutex, RwLock shared read and exclusive write, semaphore, oneshot, bounded mpsc, and notify ping-pong. `hio_sync` is compared stack-for-stack with `tokio::sync`, each paired with its own runtime.
- `signal`: each round sends a signal to itself and waits for delivery, measuring the kernel delivery plus runtime wake path. `hio_signal` uses `SIGUSR1` and `tokio::signal` uses `SIGUSR2`; the two handler sets coexist in the same process. This scene is registered on Unix only.
- `chan`: the full blocking matrix and the same-stack asynchronous matrix.
  - Blocking matrix: capacity 1, bounded 100, and unbounded, covering `spsc`, `mpsc` (1/2/4/8/16 producers), and `mpmc` (2/4/8/16 symmetric fan-out), plus `select` (round-robin/random/biased), weighted multiplexing (`multiplex`), wait group, and asynchronous `oneshot`.
  - Competitors: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, and `async-channel`; `hio_chan` is integrated for all. For blocking batches, producers/consumers are resident in process-level worker pools and only submit tasks within a batch.
  - Asynchronous matrix `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, and `rt_mpsc4_local_b100`, as well as the capacity-1 parking rows `rt_spsc_park` and `rt_mpsc4_park`, and the forced-asymmetric comparison rows `rt_spsc_park_asym` and `rt_mpsc4_park_asym` (implementation name `hio-chan-asym`), plus the forced-SC comparison rows for throughput `rt_spsc_b100_sc` and `rt_mpsc4_b100_sc` (implementation name `hio-chan-sc`).
  - Edge-selection rules: when capacity `<= 256`, `bounded_async` defaults to symmetric SC; the `_asym` counterpart on the stall row forces the opposite side. `./tool/benchGuard.js` sets a regression gate using the median ratio of two groups. `rt_select4_typed_rr` and `rt_select4_rr` share the same protocol and parameters, differing only in that the selector is swapped for `TypedSelect` (a same-shape type shell of `Select`) to confirm the type shell introduces no extra overhead; `rt_*_local_b100` uses `!Send` local endpoints, registered only on a single-threaded `HioCore`.
  - Competitor conventions: `hio_chan` async endpoints run on `hio_exec`, `select` uses `SelectMode::Rr`, `multiplex` uses `Multiplex` over four independent rings, and `oneshot` uses the native implementation; for `tokio`, spsc/mpsc use `tokio::sync::mpsc`, `rt_select4_rr` and `rt_multiplex4` are `tokio::select!` over four independent channels with rotating starting points (cancel-safe.? and no message loss), `rt_oneshot` uses `tokio::sync::oneshot`, and `rt_mpmc4_b100` is skipped because the mpsc receiver is not cloneable; `async-channel`, `kanal`, and `crossfire` have no native four-way asynchronous select/multiplex, so their corresponding rows use a fair `select` that genuinely parks, `rt_oneshot` uses a separate send task to drive the receiver into a parked state, and the oneshot for `async-channel`/`kanal` uses `bounded(1)` to emulate a single handoff.
- `net`: loopback TCP, UDP, and Unix-domain scenarios.
  - Scenarios: 64B echo, 64-connection concurrent echo, 4KiB L4 proxy, 64KiB pipe stream, connection establishment rate, UDP ping-pong, 64-packet UDP batch, `net/udp_managed_64` (comparison of managed pooled receive versus classic caller-buffered receive on the same loopback server), Unix-domain echo, and four-core echo mesh.
  - Competitors: `std::net`, `tokio`, `smol`, `compio` (plus `monoio` on Linux), and `hio_tcp`/`hio_udp`/`hio_uds`.
  - ingle-thread model: single-connection echo, L4 proxy, UDP ping-pong, 64-packet UDP batch, and connection establishment rate (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`), along with two pipe streams (`net/tcp_pipe_64k`, `net/uds_echo_64k`), let client and server tasks share the same runtime thread, matching the peer model of `tokio`/`smol`/`compio` and avoiding counting cross-thread wakeup scheduling latency as transfer cost. The hio row for `net/udp_batch_64` uses only 1 thread; both ends use nonblocking batch receives plus yield-driven progress rubber and do not enter the driver park.
  - Dual-thread model: The 64-connection echo (`net/tcp_echo_multi_64`) and the managed/classic rows of `net/udp_managed_64` retain independent server-side threads; the former's hio behavior uses 2 threads (1 client + 1 server), while the `std` row uses a resident worker pool — threads are spawned on first test entry based on concurrent task count, then reused across iterations. Only single-core async models are measured; results are not mixed with same-core-count models.
  - Implementation structure: `bench/suite/src/case/net/scene.rs` leverages the `NetRt` adapter trait so each scene body is written only once; `tokio`, `smol`, `std`, and `compio` (plus `monoio` on Linux) each implement only the type and I/O adapters, while `hio` maintains a standalone implementation due to its dedicated threads and grid, reusing only the constants and registry.
  - Lifecycle: In steady-state scenarios, registration creates only runtime handles — no sockets are opened and no threads are spawned; after the first `prep` establishes connections, they are reused across iterations, and on destruction connections are closed and worker threads are reclaimed.
  - Protocol details: hio connections are reused across batches; all TCP sockets enable `TCP_NODELAY`; writes use full `write_all`; EOF is detected via `got == 0` and triggers cleanup and close.
- `fs`: 64MiB sequential read (1MiB blocks), 4KiB random read (hot page cache), 64MiB sequential write (1MiB blocks), file open/close, 4×4KiB batched vectored write, plus hio-side 4KiB Direct random read, 4KiB Direct random write, and QD=16 high-queue-depth Direct read.
  - Competitors: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs`, and `hio_fs`, compared on the same machine.
  - Buffering and cleanup: buffers are preallocated outside the timing loop and reused across batches, and write targets are explicitly truncated with `truncate`. Temporary files are deleted by RAII guards: write targets are released with the case, and shared data files are deleted uniformly at the end of the entire run (including panic unwinding). `1m` and `4k` in scenario names denote block length; sequential read and sequential write each move 64MiB.
- `req`: HTTP/1.1 and HTTPS keep-alive connection reuse, 16 concurrent requests, and 64KiB response bodies.
  - Clients: `hio::req`, the high-level async `reqwest` (`resp.bytes().await`), and low-level `hyper 1.x`; the server remains resident outside timing batches, and async clients do not fall back to blocking APIs.
  - Fairness: `hyper` has two variants: a single-threaded version using Tokio (`hyper-ct`) and a multi-threaded version with 4 workers (`hyper-mt`). All use the same loopback server, the same HTTP/1.1 connection reuse, and the same TLS provider (rustls + Graviola) with session tickets disabled. `reqwest` and `hyper` are reported separately and not merged. The report includes wall-clock time per request (`ns_med`) and requests per second; for large response bodies, throughput is also measured in bytes per second.
- `tls`: TLS 1.3 full handshake (`tls/handshake_full`), session-resumption handshake (`tls/handshake_resume`), 4KiB echo, and 16MiB unidirectional stream. `hio_tls` runs on `hio_tcp` and is compared with `tokio-rustls`; the server uses a dedicated thread and runtime, the full-handshake group disables session tickets, and in the resumption group the server issues tickets and the client reuses the same session store; for echo and unidirectional stream, hot connections are reused across batches after being established in the first batch, timing only transfer and not mixing the handshake into each sample. All sockets enable `TCP_NODELAY`.
- `dns`: static-record hit, loopback UDP full-path query, 64 concurrent queries for the same name, and pure codec microbenchmarks. `hio_dns` is compared with a minimal `tokio` baseline: the hit scenario uses a bare hash table as the lower bound, the query scenario disables caching and measures only the real overhead of encoding, send/receive, and decoding; `dns/singleflight_64` verifies that hio coalesces 64 waiters into one in-flight query, whereas the tokio baseline emits 64 datagrams. `dns/codec_encode_query` and `dns/codec_decode_reply_a4` use the same name and the same message with four A records to compare `hio_dns` on-stack encoding/decoding with `hickory-proto` 0.26. `hickory-resolver` would introduce a second complete async DNS stack whose cache/transport/singleflight defaults differ completely, so it is still not integrated.
- `mock`: `hio_mock` full-path echo regression and chaos-overhead multiplier; no competitor.

## Integration Benchmarks

Traits are the integration surface: synchronous scenarios implement `SyncCase`; asynchronous scenarios are written once against the `Drive` adapter and instantiated for all runtimes; channel libraries implement `ChanLib` (blocking), `MpmcLib` (multi-consumer), or the shared `RtLib` (async endpoints, with blocking and the `rt` matrix sharing one flavour) according to topology. Competitors are trimmed individually via `bench-库名` features, with the `bench` feature including all of them; `monoio` compiles only under the `bench-monoio` feature on Linux and does not enter the Darwin/Windows dependency graph.

Local fast iteration:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

The benchmark binary uses the `bench` compilation profile: Cargo forces `panic = "unwind"` for bench targets, whereas the `release` profile uses `panic = "abort"`.

`--filter` does substring matching on scene names and `--imp` on implementation names; they can be stacked. Running a single implementation in isolation makes it easier to pair with `sample` or `perf` profiling. `--exact` changes both to full-string equality: some scene names are prefixes of sibling scenes (`chan/rt_spsc_b100` vs. its forced-SC comparison `chan/rt_spsc_b100_sc`), so substring matching would inevitably select both rows, and since process-level counters cannot be split per row, only exact matching can isolate a single row. `--sec` sets the target seconds for a single timed sample; it accepts values between 0.001 and 1 only — out-of-range values cause an immediate error and exit, no silent clamping. If filtering leaves no testable cases, the tool also exits with a non-zero code and prompts the user to retry with a broader `--filter`.

The report file specified by `--out` is rewritten after each completed case; if a single case hangs, completed cases remain in the file and can be merged with results from category-specific reruns; only a normal exit means the full round is complete, and the collector still determines whether results are usable based on the exit code and registry fingerprint.

One-click benchmarking and document rendering (the host list lives in the exported array in `~/.config/action/bench.js`; a single `--local` run does not require this config):

```sh
./bench/suite/bench/bench.js                        # all hosts
./bench/suite/bench/bench.js --local                # update local host only (defaults to hostname)
./bench/suite/bench/bench.js --local c1             # update local cache for host c1 only (or --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # re-run only the specified hosts and merge existing caches from other hosts
./bench/suite/bench/bench.js --local c1 --offline   # --offline can be combined with any mode; skips S3 upload and preserves existing SVG links
./bench/suite/bench/bench.js --render --offline     # re-render charts and docs from cache only
```

Each host runs independently: a failure on one host does not affect the others, and a failed host will not overwrite the current report with stale results. Partial updates (`--local` / `--host`) preserve existing caches for other hosts by default and merge them into the summary after rendering completes. Linux hosts use the native `glibc` (`unknown-linux-gnu`) toolchain for building and running benchmarks by default, to avoid the `musl` allocator affecting throughput data. If any host fails, the script lists the failure reasons after rendering and exits with a non-zero code.

## Process-level Evidence

`./tool/perfAudit.js` collects evidence that steady-state medians cannot answer; output is written to `target/perf/<run_id>/<host>/`, and temporary directories are cleaned up on exit or signal:

```sh
./tool/perfAudit.js hyperfine   # cold start: net/tcp_conn_rate and fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` prefers `sync; echo 3 > /proc/sys/vm/drop_caches` as the `--prepare` command, falling back to a longer warm-up if the kernel rejects it; `asm` builds the `hio --bench audit_atomic` artifact and then uses `objdump` to extract machine code for a specified symbol (the target can be switched via `--package`/`--bench`/`--example`); `mca` passes the same symbol to `llvm-mca` to produce a bottleneck table; `strace` tallies system calls such as `epoll_wait`/`io_uring_enter`/`read`/`write`. `--runs` is validated as a positive integer, `--warmup` as a non-negative integer, and `--symbol` must retain at least one symbol after comma-separated filtering; only subcommands that actually execute create their corresponding output subdirectory. The tool requires native compilation on the local machine; remote hosts currently lack a unified routing layer, so you can run this script natively on the target via SSH (execution wrappers such as `tool/testRun.js` are not yet integrated into `perfAudit.js` and will be wired up later).

## Load-independent Per-unit-work

`./tool/insBench.js` uses `perf stat` to count how much work a scene does rather than how long it takes: neighbor processes, turbo, and frequency caps can shift `ns_med` by tens of percent, but instruction counts stay constant. Use this tool to judge whether a change is genuinely more efficient; use `ns_med` only to judge how long the user waits.

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` covers the entire benchmark process. `cal_iter` records the total number of iterations across all calibration batches, including the final batch. The tool combines `iter`, `lat_iter`, and `retry_cnt` to calculate the workload for warmup, calibration, timing, retries, and tail probing, then converts these into instructions, cycles, branches, branch mispredictions, and L1 misses per message, per byte, or per operation. When older reports lack `cal_iter`, they still estimate based on the final batch, which may yield higher results.

`--repeat` computes the median and provides the coefficient of variation across repetitions. `--base` alternates measurements between the baseline and the current binary in each round, reducing the impact of machine load fluctuations.

`--check` runs the built-in self-validation. Direction: `TypedSelect` is a type shell of `Select`, so the per-unit instruction counts of both lines should agree within tolerance. After optimizing the selector wakeup path, instruction and cycle counts should decrease proportionally and move in the same direction as `ns_med`.

Benchmark filtering defaults to substring matching and counters are process-wide, so only one row can be measured at a time: when multiple rows match, the tool automatically retries with `--exact`; it errors only if the row still cannot be isolated, rather than reporting a diluted wrong number. If `perf_event_paranoid` is too high, the tool also exits with an error — it will not silently return 0.

## Metrics

For each entry, first calibrate the iteration count until a batch fills the sampling window, then time fifteen samples and report the median, median absolute deviation, P05, P95, and the P50 / P99 / P999 tail latencies obtained from a separate 128-count single-operation probe. When a single operation is shorter than the platform clock granularity, the probe automatically times a batch of several operations and scales the result, recording the batch size in `lat_iter` to avoid nanosecond-scale operations being quantized to 0. In fixed-batch scenarios (such as whole-file scanning) where individual operations cannot be split, the upper tail of the whole batch samples is substituted and the fields are kept complete (`lat_iter` is 0). Throughput is output in `Work` units: byte rows report bandwidth, message rows report msg/s, and operation rows do not fabricate a byte rate. If a sample's absolute deviation exceeds 10% of the median, or P95 exceeds 1.5 times the median (occasional stalls), at most two groups are re-measured and the one with the smaller dispersion is taken; the number of re-measurements is recorded with the line to prevent transient usage on a shared machine from polluting the summary. When multiple hio implementations are registered for the same scenario, the summary compares the fastest one against the best competitor. Progress goes to standard error, and standard output remains pure JSON for the collector to read.

In the cross-core blocking channel scenario, thread scheduling is in the hands of the operating system, and the same build may consistently land in two different wakeup modes, causing the single-round median to vary by a factor. A gap of less than 2x should not be concluded from a single round; repeat the collection or increase `--sec` before comparing.

${ ./bench/detail.md }
