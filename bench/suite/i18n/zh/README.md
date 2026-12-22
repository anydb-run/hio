# hio_bench

hio 组件的跨运行时基准评测套件。`buf`、`slab`、`queue`、`spawn`（含跨核网格唤醒与阻塞卸载）、`timer`、`sync`、`signal`、`chan`、`net`、`fs`、`req`、`tls`、`dns`、`mock` 各基准组均已接入 hio 实现，与竞品同机对比。

每台目标主机都在真实硬件上原生运行，不使用异构模拟器：具备编译能力的主机本机编译执行，`build: false` 的纯运行设备（如 `6t`）由 `build.js` 指定的构建机交叉编译，产物分发到实机后原生执行。结果按主机回收为 JSON，合并时校验确定性指纹，最终渲染成文档中的性能章节。

${ ./bench/overview.md }

## 公平性与元数据

每行结果都带 `meta`：实现库的版本、编译特性、运行时线程数、下层事件反应器（`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`）、是否 Direct I/O、是否 SIMD、跳过原因，以及 `hio` 运行时实际生效的硬件档位摘要 `meta.profile`。

Linux 主机若内核不支持 `io_uring`（如 `6t` 的 Linux 4.9），所有 `hio` 场景经自动 `epoll` 回退运行；`compio` 与 `monoio` 在该主机跳过，不影响 Linux 的指纹。跳过的行不会伪装成 0，原始 JSON 里带 `meta.skip_reason`；明细表只列实际测得的行，跳过行不参与汇总。运行期才暴露的故障同样只损失一行：用例在测量线程里抛错（例如内核拒绝套接字）时，评测框架捕获这个 panic，把整行记为跳过并写明原因，其余行继续测完，多主机采集不会因为一处环境问题作废。

Direct I/O 行在注册期实测目标目录：`HIO_BENCH_DIRECT_DIR` 指定的目录优先且独占，未设置时依次探测系统临时目录、`/var/tmp` 与当前目录；`O_DIRECT`（Linux）/`F_NOCACHE`（macOS）/`FILE_FLAG_NO_BUFFERING`（Windows）任一失败即跳过，绝不静默回退到页缓存后仍标 `direct = true`。`compio` 在 Linux 的 `reactor` 字段记为 `io_uring`。

`meta.profile` 记录 `Runtime::profile()` 与 `Runtime::cap()` 报告的实际生效值，`preset` 另记请求档位。字段包括 `preset`（`balanced` / `latency` / `throughput` / `low_memory`）、`page_byte` 与 `io_align`、`perf_cpu_cnt` / `eff_cpu_cnt`、`max_blocking`、`sq_cap`、`poll_mode` 与 `poll_us`、`net_busy_poll_us`、`napi`，以及能力位 `cap_sqpoll` / `cap_iopoll` / `cap_napi`。内核拒绝或降级的 `SqPoll` / `IoPoll` / NAPI 会以回退后的 `interrupt` 与 `napi = false` 出现，不会把请求值写成事实。

单机内先在 `direct`、线程数、`preset`、`page_byte`、`poll_mode` / `poll_us`、`net_busy_poll_us`、`napi`、能力位、`sq_cap` 与 `max_blocking` 全部相同的分组内计算加速比，禁止把 Direct I/O 与页缓存、单线程与多线程、或不同硬件档位的行放进同一次平均。

跨主机汇总再按与主机无关的意图键（场景、`direct`、线程数、`preset`、轮询策略、NAPI 与能力位）合并，`page_byte`、`sq_cap`、`max_blocking` 只在本机公平性键中生效；因此不同主机页大小或环深度不同也能汇总成一条几何平均，而不会被拆成互不相加的多组。没有 `profile` 的竞品行沿用同场景默认 `hio` 行的分组，保证对照组仍然成立；完全不带 `meta` 的历史缓存单独归入旧数据组，不与任何实测档位混算。`reqwest` 与 `hyper` 各自独立成行，不合并为同一个高层/低层客户端。原始明细保留全部行与元数据，便于按条件复核。

### 硬件档位与 NAPI 对照

`net/tcp_echo_64b` 除默认 `hio` 行外，另注册三条显式档位对照与一条 NAPI 对照，均使用独立实现后缀，因此既有默认行 ID 与行语义不变，也不会进入默认平均：

- `hio-latency`：`.preset(ProfilePreset::Latency)`，缩短时间轮刻度并收紧在途预算；预设不派生轮询模式。
- `hio-throughput`：`.preset(ProfilePreset::Throughput)`，加深环深度并放大在途预算。
- `hio-lowmem`：`.preset(ProfilePreset::LowMemory)`，收缩环深度与阻塞池上限。
- `hio-napi`：读取探测运行时的档位，置 `napi = true` 并给出套接字 busy-poll 预算，由驱动在实际构建时注册 NAPI。仅在 Linux 且内核接受注册（`Runtime::profile().napi` 为真）时测量；否则该行以 `meta.skip_reason` 记录原因，且不进入明细表。

上述对照行与默认 `hio` 行并列显示在明细表中；概览的几何平均只统计与竞品同组的默认行，档位与 NAPI 行不会混入默认平均。

概览先给出全部可对比场景与分类的几何平均加速比，再逐场景列出最快的 hio 实现、最优竞品与双方中位耗时。只有一台主机的结果会直接标明所测主机，不会伪装成多主机汇总。

NAPI 默认关闭，显式档位也只作用于对照行；默认 `RuntimeBuilder::new()` 仍走 `Balanced` 档位。新增对照行会改变注册表指纹，合并结果时必须在所有主机按同一构建全量重跑。

## 场景

- `buf`：分配释放（64B～1MB 四档）、句柄克隆、区间视图、写填充。`hio_buf` 对比 `Vec` 与 `bytes`。分配、取池、区间视图与 `bytes`/`hio_buf` 的句柄克隆都不搬字节，只报每秒操作数；只有 `Vec` 的整块拷贝与写填充报字节速率。
- `slab`：槽位注册注销与热键查找。`hio_slab` 的稠密 `Slab` 对比不带世代校验的 `slab`；带代际的 `GenSlab` 与页式 `PagedSlab` 另与同样校验世代的 `slotmap` 对照，保护层自身的开销与竞品为世代安全付出的代价分别可见。
- `queue`：单线程往返、跨核单生产者单消费者与四生产者四消费者扇出。容量 1024 的 `SpscRing`、`MpmcRing`、`OneSpsc` 对比 `crossbeam-queue` 的 `ArrayQueue`，单生产者单消费者环另与 `rtrb` 对照；无界分段的 `SpscSeg`、`MpmcSeg` 对比 `SegQueue`。跨核场景每批 65536 条消息，按固定批次计时，表中单次耗时与尾延迟是该批耗时，吞吐已折算为每秒消息数。跨核批次只向常驻工作池投递任务，不重建线程。
- `spawn`：空任务生成与汇合、让步往返、64 任务批量生成、跨核网格远程唤醒、单次与 64 并发阻塞卸载。`hio_exec` 对比 `tokio`（单线程与多线程）、`smol`、`compio`，Linux 上另有 `monoio`；`spawn/remote_wake` 由 `hio_mesh::Sharded` 在四个常驻分片间轮转投递；`spawn/blocking_round` 与 `spawn/blocking_batch64` 由 `hio_exec::spawn_blocking` 对比 `tokio::task::spawn_blocking`，两侧都保留运行时默认阻塞池宽度（hio 默认上限 16，tokio 默认 512）。多线程 `tokio` 行通过 `tokio::spawn` 把批量任务真正投到 work-stealing 工作线程，而不是在 `LocalSet` 上空转。
- `timer`：睡眠装配后取消、千级并发睡眠批量到期、已就绪请求的 timeout 快路径。虚拟时钟场景（`timer/fire_batch_virtual`，hio 与暂停时间的 tokio）与真实墙钟场景（`timer/fire_batch`，其余运行时）使用不同场景 ID，报告不会把两种时钟放进同一次比较；各场景的 `Work::Op` 批量计数（批次 × 并发数）在全部运行时保持一致。
- `sync`：无争用互斥锁、读写锁共享读与独占写、信号量、oneshot、有界 mpsc、通知乒乓。`hio_sync` 与 `tokio::sync` 各配各的运行时同栈对比。
- `signal`：每轮向自身发送一次信号并等待送达，测量内核投递加运行时唤醒路径。`hio_signal` 用 `SIGUSR1`、`tokio::signal` 用 `SIGUSR2`，两套处理函数可在同一进程共存；仅 Unix 注册该场景。
- `chan`：阻塞全矩阵与同栈异步矩阵。
  - 阻塞矩阵：容量 1、有界 100、无界，覆盖 `spsc`、`mpsc`（1/2/4/8/16 生产者）与 `mpmc`（2/4/8/16 对称扇出），另有 `select`（轮询/随机/偏置）、加权多路复用（`multiplex`）、等待组与异步 `oneshot`。
  - 竞品：`std`、`crossbeam-channel`、`flume`、`crossfire`、`kanal`、`async-channel`；`hio_chan` 全部接入。阻塞批次的生产者/消费者常驻进程级工作池，批次内只投递任务。
  - 异步矩阵 `chan/rt_*`：`rt_spsc_b100`、`rt_mpsc4_b100`、`rt_mpmc4_b100`、`rt_select4_rr`、`rt_select4_typed_rr`、`rt_multiplex4`、`rt_oneshot`、`rt_spsc_local_b100`、`rt_mpsc4_local_b100`，以及容量 1 的停驻行 `rt_spsc_park`、`rt_mpsc4_park` 与强制非对称的对照行 `rt_spsc_park_asym`、`rt_mpsc4_park_asym`（实现名 `hio-chan-asym`），吞吐行的强制 SC 对照 `rt_spsc_b100_sc`、`rt_mpsc4_b100_sc`（实现名 `hio-chan-sc`）。
  - 选边规则：容量 `<= 256` 时 `bounded_async` 默认走对称 SC，停驻行的 `_asym` 对照强制另一侧；`./tool/benchGuard.js` 用两组中位比值设回归门槛。`rt_select4_typed_rr` 与 `rt_select4_rr` 同协议同参数，只把选择器换成 `TypedSelect`（`Select` 的同型类型壳），用来确认类型壳不引入额外开销；`rt_*_local_b100` 用 `!Send` 本地端点，只注册在单线程 `HioCore` 上。
  - 竞品口径：`hio_chan` 异步端点跑在 `hio_exec` 上，`select` 用 `SelectMode::Rr`，`multiplex` 用四条独立 ring 的 `Multiplex`，`oneshot` 用原生实现；`tokio` 的 spsc/mpsc 用 `tokio::sync::mpsc`，`rt_select4_rr` 与 `rt_multiplex4` 都是四条独立 channel 上轮换起点的 `tokio::select!`（取消安全，不丢消息），`rt_oneshot` 用 `tokio::sync::oneshot`，`rt_mpmc4_b100` 因 mpsc 接收端不可克隆而跳过；`async-channel`、`kanal` 与 `crossfire` 没有原生四路异步 select/multiplex，其对应行用真正挂起的公平 `select`，`rt_oneshot` 由独立发送任务驱动接收端挂起，`async-channel`/`kanal` 的 oneshot 用 `bounded(1)` 模拟单次交接。
- `net`：回环 TCP、UDP 与 Unix 域场景。
  - 场景：64B 回声、64 连接并发回声、4KiB 四层代理、64KiB 管道流、连接建立速率、UDP 乒乓、64 包 UDP 批发、`net/udp_managed_64`（同一回环服务端上托管池化收包与经典调用方缓冲收包对比）、Unix 域回声与四核回声网格。
  - 竞品：`std::net`、`tokio`、`smol`、`compio`（Linux 另有 `monoio`）与 `hio_tcp`/`hio_udp`/`hio_uds`。
  - 单线程模型：单连接回声、四层代理、UDP 乒乓、64 包 UDP 批发、连接建立速率（`net/tcp_echo_64b`、`net/tcp_proxy_4k`、`net/udp_pingpong`、`net/udp_batch_64`、`net/tcp_conn_rate`）以及两条管道流（`net/tcp_pipe_64k`、`net/uds_echo_64k`）让客户端与服务端任务共享同一运行时线程，与 `tokio`/`smol`/`compio` 的对端模型一致，避免把跨线程唤醒的调度延迟计入传输成本。`net/udp_batch_64` 的 hio 行只用 1 个线程，两端用非阻塞批量收包加让渡推进，不进入驱动停驻。
  - 双线程模型：64 连接回声（`net/tcp_echo_multi_64`）与 `net/udp_managed_64` 的托管/经典两行保留独立服务端线程；前者 hio 行为 2 线程（客户端 1 + 服务端 1），`std` 行用常驻工作池，首次进入测试时按并发任务数建线程，之后跨批复用，只衡量单核异步模型，不与同核数模型混算。
  - 实现结构：`bench/suite/src/case/net/scene.rs` 用 `NetRt` 适配 trait 把每个场景体只写一次，`tokio`、`smol`、`std`、`compio`（Linux 另有 `monoio`）各自只实现类型与收发适配器；`hio` 因专用线程与网格保持独立实现，只复用常量与注册表。
  - 生命周期：稳态场景注册时只建运行时句柄，不开套接字也不建线程；首次 `prep` 建链后跨批复用，析构时关闭连接并回收工作线程。
  - 协议细节：hio 连接跨批次复用，全部 TCP 套接字启用 `TCP_NODELAY`，全量 `write_all`，EOF 用 `got == 0` 检查并清理关闭。
- `fs`：64MiB 顺序读（1MiB 块）、4KiB 随机读（热页缓存）、64MiB 顺序写（1MiB 块）、开关文件、4×4KiB 批量向量写，另加 hio 侧 4KiB Direct 随机读、4KiB Direct 随机写与 QD=16 高队列深度 Direct 读。
  - 竞品：`std::fs`、`tokio::fs`、`smol::fs`、`compio::fs` 与 `hio_fs` 同机对比。
  - 缓冲与清理：缓冲区在计时循环外预分配并跨批次复用，写目标显式 `truncate`。临时文件由 RAII 守卫删除：写目标随用例释放，共享数据文件在整轮运行结束（含 panic 展开）时统一删除。场景名里的 `1m`、`4k` 指块长；顺序读与顺序写各搬 64MiB。
- `req`：HTTP/1.1 与 HTTPS 长连接复用、16 并发请求与 64KiB 响应体。
  - 客户端：`hio::req`、高层异步 `reqwest`（`resp.bytes().await`）与低层 `hyper 1.x`；服务端在计时批次外常驻，异步客户端不回退阻塞接口。
  - 公平性：`hyper` 有 tokio 单线程（`hyper-ct`）与 4 worker 多线程（`hyper-mt`）两行，和 `hio`/`reqwest` 使用同一回环服务端、同一 HTTP/1.1 连接复用、同一 TLS 提供者（rustls + Graviola）并禁用 session ticket；`reqwest` 与 `hyper` 分别标记、不合并。报告每请求墙钟耗时（`ns_med`）与每秒请求数，大响应体行按字节吞吐统计。
- `tls`：TLS 1.3 完整握手（`tls/handshake_full`）、会话恢复握手（`tls/handshake_resume`）、4KiB 回声、16MiB 单向流。`hio_tls` 跑在 `hio_tcp` 上对比 `tokio-rustls`；服务端使用独立线程与运行时，完整握手组禁用会话票证，恢复组由服务端发票证、客户端复用同一会话存储；回声与单向流在首批次建立连接后跨批次复用热连接，只计时传输，不把握手混入每次采样。全部套接字启用 `TCP_NODELAY`。
- `dns`：静态记录命中、回环 UDP 全链路查询、64 并发同名查询与纯编解码微基准。`hio_dns` 对比极简 `tokio` 基线：命中场景用裸哈希表作下界，查询场景关闭缓存，只测编码、收发与解码的真实开销；`dns/singleflight_64` 验证 hio 把 64 个等待者合并为一次在途查询，tokio 基线则发出 64 个数据报。`dns/codec_encode_query` 与 `dns/codec_decode_reply_a4` 用同一名字和同一四条 A 记录的报文，对比 `hio_dns` 栈上编解码与 `hickory-proto` 0.26。`hickory-resolver` 会引入第二套缓存/传输/单飞默认值完全不同的完整异步 DNS 栈，故仍不接入。
- `mock`：`hio_mock` 全链路回声回归与混沌开销倍率，无竞品。

## 接入评测

trait 是接入面：同步场景实现 `SyncCase`，异步场景在 `Drive` 适配器上写一次、全运行时实例化，通道库按拓扑实现 `ChanLib`（阻塞）、`MpmcLib`（多消费端）或共用的 `RtLib`（异步端点，阻塞与 `rt` 矩阵共用一套 flavour）。竞品按 `bench-库名` 特性单独裁剪，`bench` 特性包含全部；`monoio` 只在 Linux 的 `bench-monoio` 特性下编译，不进入 Darwin/Windows 依赖图。

本机快速迭代：

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

评测二进制使用 `bench` 编译档：Cargo 会为 bench 目标强制 `panic = "unwind"`，而 `release` 档使用 `panic = "abort"`。

`--filter` 按场景名、`--imp` 按实现名做子串过滤，可叠加。单独跑一个实现便于配合 `sample`、`perf` 剖析。`--exact` 把两者改为整串相等：有些场景名是同伴场景的前缀（`chan/rt_spsc_b100` 与它的强制 SC 对照 `chan/rt_spsc_b100_sc`），子串过滤必然同时选中两行，而进程级计数无法拆分到行，只能靠整串匹配单独选中一行。`--sec` 设定单个计时样本的目标秒数，只接受 0.001 到 1 之间的值，越界直接报错退出，不做静默截断；过滤后没有任何可测用例时同样以非零码退出，并按提示改用更宽的 `--filter` 重试。

`--out` 指定的报告文件在每完成一个用例后重写一次，单个用例卡死时已完成的用例仍保留在文件里，可与按类别重跑的结果合并；只有正常退出才代表整轮完整，采集器仍以退出码和注册表指纹判定结果是否可用。

一键评测与文档渲染（主机清单在 `~/.config/action/bench.js` 的导出数组；单跑 `--local` 时无需该配置）：

```sh
./bench/suite/bench/bench.js                        # 全部主机
./bench/suite/bench/bench.js --local                # 仅更新本机（默认取 hostname）
./bench/suite/bench/bench.js --local c1             # 仅更新名为 c1 的本机缓存（或 --local --name c1）
./bench/suite/bench/bench.js --host n1,sea          # 仅重跑指定主机并合并其余主机已有缓存
./bench/suite/bench/bench.js --local c1 --offline   # --offline 可搭配任意模式，跳过 S3 上传并保留现有 SVG 链接
./bench/suite/bench/bench.js --render --offline     # 仅基于缓存重渲染图表与文档
```

各主机独立运行：某台失败不影响其余主机，失败的主机不会拿旧结果覆盖当前报告；局部更新（`--local` / `--host`）默认保留其余主机的已有缓存并在渲染完成后合并汇总。Linux 主机默认使用原生 `glibc`（`unknown-linux-gnu`）编译运行评测，避免 `musl` 分配器影响吞吐数据。若存在失败主机，脚本在渲染完成后列出失败原因并以非零码退出。

## 进程级证据

`./tool/perfAudit.js` 收集稳态中位数回答不了的证据，输出固定到 `target/perf/<run_id>/<host>/`，退出或收到信号时清理临时目录：

```sh
./tool/perfAudit.js hyperfine   # 冷启动：net/tcp_conn_rate 与 fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` 优先用 `sync; echo 3 > /proc/sys/vm/drop_caches` 作为 `--prepare`，内核拒绝时降级为更长预热；`asm` 构建 `hio --bench audit_atomic` 产物后用 `objdump` 抽取指定符号的机器码（可用 `--package`/`--bench`/`--example` 改目标）；`mca` 把同一符号交给 `llvm-mca` 输出瓶颈表；`strace` 统计 `epoll_wait`/`io_uring_enter`/`read`/`write` 等系统调用次数。`--runs` 校验为正整数、`--warmup` 校验为非负整数，`--symbol` 逗号过滤后必须至少保留一个符号；仅实际运行的子命令创建对应输出子目录。工具要求本机原生编译；远端主机目前尚无统一路由，可自行通过 SSH 在目标机原生执行本脚本（`tool/testRun.js` 等运行封装暂未接入 `perfAudit.js`，后续再接）。

## 负载无关的每单位工作量

`./tool/insBench.js` 用 `perf stat` 数一件场景做多少活，而不是量它花了多少时间：邻居进程、睿频与频率上限会把 `ns_med` 推动几十个百分点，指令数却不变。所以判断「改动是否真的更省」时用它，判断「用户等多久」时才用 `ns_med`。

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` 覆盖整个基准进程。`cal_iter` 记录所有校准批次的迭代总数，包括最后一批。工具结合 `iter`、`lat_iter` 与 `retry_cnt` 计算预热、校准、计时、重试和尾部探测的工作量，再折算每消息、每字节或每操作的指令数、周期数、分支数、分支误判和 L1 缺失。旧报告缺少 `cal_iter` 时仍按最后一批估算，结果可能偏高。

`--repeat` 取中位数并给出重复间的变异系数。`--base` 让基线与当前二进制逐轮交替测量，减小机器负载变化的影响。

`--check` 跑内置自校验。方向：`TypedSelect` 是 `Select` 的类型壳，两行每单位指令数应在容差内一致；选择器唤醒路径优化后，指令数与周期数应同比下降，且与 `ns_med` 的变化同向。

基准的过滤默认是子串匹配、计数又是整进程的，所以一次只能测一行：撞到多行命中时工具会自动改用 `--exact` 重试，仍选不中才报错，而不是给出摊薄后的错数。`perf_event_paranoid` 过高时同样报错退出，不会静默返回 0。

## 指标

每个条目先校准迭代数直到一批填满采样窗口，再计时十五个样本，报告中位、中位绝对偏差、P05、P95，以及单独 128 次单操作探测得到的 P50 / P99 / P999 尾延迟；单次操作短于平台时钟粒度时，探测自动在一批若干次操作上计时再折算，批量记入 `lat_iter`，避免纳秒级操作被量化成 0。固定批次场景（如整文件扫描）无法拆分单操作，则以整批样本的上尾代替并保持字段完整（`lat_iter` 为 0）。吞吐按 `Work` 单位输出：字节行给带宽，消息行给 msg/s，操作行不伪造字节速率。样本的绝对偏差超过中位数 10%，或 P95 超过中位数 1.5 倍（偶发停顿）时，最多重测两组并取离散度较小的一组，重测次数随行记录，避免共享机器的瞬时占用污染汇总。同一场景注册了多个 hio 实现时，汇总取其中最快的一个与最优竞品比较。进度走标准错误，标准输出保持纯 JSON 供采集器读取。

跨核阻塞通道场景的线程调度权在操作系统手中，同一构建可能稳定落在两个不同的唤醒模式，单轮中位数随之成倍变化。亚 2 倍的差距不宜由单轮定论，重复采集或提高 `--sec` 后再比较。

${ ./bench/detail.md }
