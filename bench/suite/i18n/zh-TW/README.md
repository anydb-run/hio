# hio_bench

hio 元件的跨執行時基準評測套件。`buf`、`slab`、`queue`、`spawn`（含跨核心網格喚醒與阻塞卸載）、`timer`、`sync`、`signal`、`chan`、`net`、`fs`、`req`、`tls`、`dns`、`mock` 各基準組均已接入 hio 實作，與競品同機對比。

每臺目標主機都在真實硬體上原生執行，不使用異構模擬器：具備編譯能力的主機本機編譯執行，`build: false` 的純執行裝置（如 `6t`）由 `build.js` 指定的建置機交叉編譯，產物分發到實機後原生執行。結果按主機回收為 JSON，合併時校驗確定性指紋，最終渲染成文件中的效能章節。

${ ./bench/overview.md }

## 公平性與中繼資料

每行結果都帶 `meta`：實作庫的版本、編譯特性、執行環境執行緒數、下層事件反應器（`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`）、是否為 Direct I/O、是否為 SIMD、跳過原因，以及 `hio` 執行環境實際生效的硬體檔位摘要 `meta.profile`。

Linux 主機若核心不支援 `io_uring`（如 `6t` 的 Linux 4.9），所有 `hio` 場景經自動 `epoll` 回退執行；`compio` 與 `monoio` 在該主機跳過，不影響 Linux 的指紋。跳過的行不會偽裝成 0，原始 JSON 裡帶 `meta.skip_reason`；明細表只列實際測得的行，跳過行不參與彙總。執行期才暴露的故障同樣只損失一行：測試案例在量測執行緒裡拋錯（例如核心拒絕通訊端）時，評測框架捕獲這個 panic，把整行記為跳過並寫明原因，其餘行繼續測完，多主機採集不會因為一處環境問題作廢。

Direct I/O 行在註冊期實測目標目錄：`HIO_BENCH_DIRECT_DIR` 指定的目錄優先且獨占，未設定時依序探測系統暫存目錄、`/var/tmp` 與目前目錄；`O_DIRECT`（Linux）/`F_NOCACHE`（macOS）/`FILE_FLAG_NO_BUFFERING`（Windows）任一失敗即跳過，絕不靜默回退到頁面快取後仍標 `direct = true`。`compio` 在 Linux 的 `reactor` 欄位記為 `io_uring`。

`meta.profile` 記錄 `Runtime::profile()` 與 `Runtime::cap()` 報告的實際生效值，`preset` 另記請求檔位。欄位包含 `preset`（`balanced` / `latency` / `throughput` / `low_memory`）、`page_byte` 與 `io_align`、`perf_cpu_cnt` / `eff_cpu_cnt`、`max_blocking`、`sq_cap`、`poll_mode` 與 `poll_us`、`net_busy_poll_us`、`napi`，以及能力位 `cap_sqpoll` / `cap_iopoll` / `cap_napi`。核心拒絕或降級的 `SqPoll` / `IoPoll` / NAPI 會以回退後的 `interrupt` 與 `napi = false` 出現，不會把請求值寫成事實。

單機內先在 `direct`、執行緒數、`preset`、`page_byte`、`poll_mode` / `poll_us`、`net_busy_poll_us`、`napi`、能力位元、`sq_cap` 與 `max_blocking` 全部相同的分組內計算加速比，禁止把 Direct I/O 與頁面快取、單執行緒與多執行緒、或不同硬體檔位的行放進同一次平均。

跨主機彙總再按與主機無關的意圖鍵（場景、`direct`、執行緒數、`preset`、輪詢策略、NAPI 與能力位元）合併，`page_byte`、`sq_cap`、`max_blocking` 只在本機公平性鍵中生效；因此不同主機頁面大小或環深度不同也能彙總成一條幾何平均，而不會被拆成互不相加的多組。沒有 `profile` 的競品行沿用同場景預設 `hio` 行的分組，保證對照組仍然成立；完全不帶 `meta` 的歷史快取單獨歸入舊資料組，不與任何實測檔位混算。`reqwest` 與 `hyper` 各自獨立成行，不合併為同一個高階/低階用戶端。原始明細保留全部行與中繼資料，便於按條件複核。

### 硬體檔位與 NAPI 對照

`net/tcp_echo_64b` 除預設 `hio` 行外，另註冊三條顯式檔位對照與一條 NAPI 對照，均使用獨立實作後綴，因此既有預設行 ID 與行語義不變，也不會進入預設平均：

- `hio-latency`：`.preset(ProfilePreset::Latency)`，縮短時間輪刻度並收緊在途預算；預設不派生輪詢模式。
- `hio-throughput`：`.preset(ProfilePreset::Throughput)`，加深環深度並放大在途預算。
- `hio-lowmem`：`.preset(ProfilePreset::LowMemory)`，收縮環深度與阻塞池上限。
- `hio-napi`：讀取探測執行環境的檔位，置 `napi = true` 並給出通訊端 busy-poll 預算，由驅動在實際建置時註冊 NAPI。僅在 Linux 且核心接受註冊（`Runtime::profile().napi` 為真）時量測；否則該行以 `meta.skip_reason` 記錄原因，且不進入明細表。

上述對照行與預設 `hio` 行並列顯示在明細表中；概覽的幾何平均只統計與競品同組的預設行，檔位與 NAPI 行不會混入預設平均。

概覽先給出全部可對比場景與分類的幾何平均加速比，再逐場景列出最快的 hio 實作、最優競品與雙方中位耗時。只有一台主機的結果會直接標明所測主機，不會偽裝成多主機彙總。

NAPI 預設關閉，顯式檔位也只作用於對照行；預設 `RuntimeBuilder::new()` 仍走 `Balanced` 檔位。新增對照行會改變註冊表指紋，合併結果時必須在所有主機按同一建置全量重跑。

## 場景

- `buf`：分配釋放（64B～1MB 四檔）、句柄複製、區間檢視、寫入填充。`hio_buf` 對比 `Vec` 與 `bytes`。分配、取池、區間檢視與 `bytes`/`hio_buf` 的句柄複製都不搬位元組，只報每秒操作數；只有 `Vec` 的整塊複製與寫入填充報位元組速率。
- `slab`：槽位註冊註銷與熱鍵查找。`hio_slab` 的稠密 `Slab` 對比不帶世代校驗的 `slab`；帶代際的 `GenSlab` 與頁式 `PagedSlab` 另與同樣校驗世代的 `slotmap` 對照，保護層自身的開銷與競品為世代安全付出的代價分別可見。
- `queue`：單執行緒往返、跨核心單生產者單消費者與四生產者四消費者扇出。容量 1024 的 `SpscRing`、`MpmcRing`、`OneSpsc` 對比 `crossbeam-queue` 的 `ArrayQueue`，單生產者單消費者環另與 `rtrb` 對照；無界分段的 `SpscSeg`、`MpmcSeg` 對比 `SegQueue`。跨核心場景每批 65536 條訊息，按固定批次計時，表中單次耗時與尾延遲是該批耗時，吞吐量已折算為每秒訊息數。跨核心批次只向常駐工作池投遞任務，不重建執行緒。
- `spawn`：空任務生成與匯合、讓步往返、64 任務批次生成、跨核心網格遠端喚醒、單次與 64 並發阻塞卸載。`hio_exec` 對比 `tokio`（單執行緒與多執行緒）、`smol`、`compio`，Linux 上另有 `monoio`；`spawn/remote_wake` 由 `hio_mesh::Sharded` 在四個常駐分片間輪轉投遞；`spawn/blocking_round` 與 `spawn/blocking_batch64` 由 `hio_exec::spawn_blocking` 對比 `tokio::task::spawn_blocking`，兩側都保留執行環境預設阻塞池寬度（hio 預設上限 16，tokio 預設 512）。多執行緒 `tokio` 行透過 `tokio::spawn` 把批次任務真正投到 work-stealing 工作執行緒，而不是在 `LocalSet` 上空轉。
- `timer`：睡眠裝配後取消、千級並發睡眠批次到期、已就緒請求的 timeout 快路徑。虛擬時鐘場景（`timer/fire_batch_virtual`，hio 與暫停時間的 tokio）與真實牆鐘場景（`timer/fire_batch`，其餘執行環境）使用不同場景 ID，報告不會把兩種時鐘放進同一次比較；各場景的 `Work::Op` 批次計數（批次 × 並發數）在全部執行環境保持一致。
- `sync`：無爭用互斥鎖、讀寫鎖共享讀與獨佔寫、訊號量、oneshot、有界 mpsc、通知乒乓。`hio_sync` 與 `tokio::sync` 各配各的運行時同棧對比。
- `signal`：每輪向自身發送一次訊號並等待送達，測量核心投遞加運行時喚醒路徑。`hio_signal` 用 `SIGUSR1`、`tokio::signal` 用 `SIGUSR2`，兩套處理函式可在同一程序共存；僅 Unix 註冊該場景。
- `chan`：阻塞全矩陣與同棧非同步矩陣。
  - 阻塞矩陣：容量 1、有界 100、無界，覆蓋 `spsc`、`mpsc`（1/2/4/8/16 生產者）與 `mpmc`（2/4/8/16 對稱扇出），另有 `select`（輪詢/隨機/偏置）、加權多工復用（`multiplex`）、等待群組與非同步 `oneshot`。
  - 競品：`std`、`crossbeam-channel`、`flume`、`crossfire`、`kanal`、`async-channel`；`hio_chan` 全部接入。阻塞批次的生產者/消費者常駐行程級工作池，批次內只投遞任務。
  - 非同步矩陣 `chan/rt_*`：`rt_spsc_b100`、`rt_mpsc4_b100`、`rt_mpmc4_b100`、`rt_select4_rr`、`rt_select4_typed_rr`、`rt_multiplex4`、`rt_oneshot`、`rt_spsc_local_b100`、`rt_mpsc4_local_b100`，以及容量 1 的停駐行 `rt_spsc_park`、`rt_mpsc4_park` 與強制非對稱的對照行 `rt_spsc_park_asym`、`rt_mpsc4_park_asym`（實作名 `hio-chan-asym`），吞吐量行的強制 SC 對照 `rt_spsc_b100_sc`、`rt_mpsc4_b100_sc`（實作名 `hio-chan-sc`）。
  - 選邊規則：容量 `<= 256` 時 `bounded_async` 預設走對稱 SC，停駐行的 `_asym` 對照強制另一側；`./tool/benchGuard.js` 用兩組中位比值設回歸門檻。`rt_select4_typed_rr` 與 `rt_select4_rr` 同協議同參數，只把選擇器換成 `TypedSelect`（`Select` 的同型類型殼），用來確認類型殼不引入額外開銷；`rt_*_local_b100` 用 `!Send` 本地端點，只註冊在單執行緒 `HioCore` 上。
  - 競品口徑：`hio_chan` 非同步端點跑在 `hio_exec` 上，`select` 用 `SelectMode::Rr`，`multiplex` 用四條獨立 ring 的 `Multiplex`，`oneshot` 用原生實作；`tokio` 的 spsc/mpsc 用 `tokio::sync::mpsc`，`rt_select4_rr` 與 `rt_multiplex4` 都是四條獨立 channel 上輪換起點的 `tokio::select!`（取消安全，不丟訊息），`rt_oneshot` 用 `tokio::sync::oneshot`，`rt_mpmc4_b100` 因 mpsc 接收端不可複製而跳過；`async-channel`、`kanal` 與 `crossfire` 沒有原生四路非同步 select/multiplex，其對應行用真正掛起的公平 `select`，`rt_oneshot` 由獨立傳送任務驅動接收端掛起，`async-channel`/`kanal` 的 oneshot 用 `bounded(1)` 模擬單次交接。
- `net`：回環 TCP、UDP 與 Unix 域場景。
  - 場景：64B 回聲、64 連線並發回聲、4KiB 四層代理、64KiB 管線流、連線建立速率、UDP 乒乓、64 包 UDP 批次、`net/udp_managed_64`（同一回環伺服器端上託管池化收包與經典呼叫方緩衝收包對比）、Unix 域回聲與四核心回聲網格。
  - 競品：`std::net`、`tokio`、`smol`、`compio`（Linux 另有 `monoio`）與 `hio_tcp`/`hio_udp`/`hio_uds`。
  - 單執行緒模型：單連線回聲、四層代理、UDP 乒乓、64 包 UDP 批次、連線建立速率（`net/tcp_echo_64b`、`net/tcp_proxy_4k`、`net/udp_pingpong`、`net/udp_batch_64`、`net/tcp_conn_rate`）以及兩條管線流（`net/tcp_pipe_64k`、`net/uds_echo_64k`）讓用戶端與伺服器端任務共享同一個執行環境執行緒，與 `tokio`/`smol`/`compio` 的對端模型一致，避免把跨執行緒喚醒的排程延遲計入傳輸成本。`net/udp_batch_64` 的 hio 行只用 1 個執行緒，兩端用非阻塞批次收包加讓渡推進，不進入驅動停駐。
  - 雙執行緒模型：64 連接回聲（`net/tcp_echo_multi_64`）與 `net/udp_managed_64` 的託管/經典兩行保留獨立伺服器端執行緒；前者 hio 行為 2 執行緒（客戶端 1 + 伺服器端 1），`std` 行用常駐工作池，首次進入測試時按並發任務數建執行緒，之後跨批複用，只衡量單核心異步模型，不與同核心數模型混算。
  - 實作結構：`bench/suite/src/case/net/scene.rs` 用 `NetRt` 適配 trait 把每個場景體只寫一次，`tokio`、`smol`、`std`、`compio`（Linux 另有 `monoio`）各自只實作型別與收發適配器；`hio` 因專用執行緒與網格保持獨立實作，只複用常數與註冊表。
  - 生命週期：穩態場景註冊時只建執行時句柄，不開套接字也不建執行緒；首次 `prep` 建鏈後跨批複用，析構時關閉連接並回收工作執行緒。
  - 協議細節：hio 連線跨批次複用，全部 TCP 套接字啟用 `TCP_NODELAY`，全量 `write_all`，EOF 用 `got == 0` 檢查並清理關閉。
- `fs`：64MiB 循序讀（1MiB 區塊）、4KiB 隨機讀（熱頁面快取）、64MiB 循序寫（1MiB 區塊）、開關檔案、4×4KiB 批次向量寫，另加 hio 側 4KiB Direct 隨機讀、4KiB Direct 隨機寫與 QD=16 高佇列深度 Direct 讀。
  - 競品：`std::fs`、`tokio::fs`、`smol::fs`、`compio::fs` 與 `hio_fs` 同機對比。
  - 緩衝與清理：緩衝區在計時迴圈外預先配置並跨批次復用，寫入目標顯式 `truncate`。暫存檔案由 RAII 守衛刪除：寫入目標隨測試案例釋放，共享資料檔案在整輪執行結束（含 panic 展開）時統一刪除。場景名裡的 `1m`、`4k` 指區塊長度；循序讀與循序寫各搬 64MiB。
- `req`：HTTP/1.1 與 HTTPS 長連線復用、16 並發請求與 64KiB 回應主體。
  - 用戶端：`hio::req`、高階非同步 `reqwest`（`resp.bytes().await`）與低階 `hyper 1.x`；伺服器端在計時批次外常駐，非同步用戶端不回退阻塞介面。
  - 公平性：`hyper` 有 tokio 單執行緒（`hyper-ct`）與 4 worker 多執行緒（`hyper-mt`）兩行，和 `hio`/`reqwest` 使用同一回環伺服端、同一 HTTP/1.1 連線複用、同一 TLS 提供者（rustls + Graviola）並停用 session ticket；`reqwest` 與 `hyper` 分別標記、不合併。報告每請求牆鐘耗時（`ns_med`）與每秒請求數，大回應主體行按位元組吞吐量統計。
- `tls`：TLS 1.3 完整握手（`tls/handshake_full`）、會話恢復握手（`tls/handshake_resume`）、4KiB 回聲、16MiB 單向流。`hio_tls` 跑在 `hio_tcp` 上對比 `tokio-rustls`；伺服器端使用獨立執行緒與執行環境，完整握手組停用會話票證，恢復組由伺服器端簽發票證、用戶端復用同一會話儲存；回聲與單向流在首批次建立連線後跨批次復用熱連線，只計時傳輸，不把握手混入每次取樣。全部通訊端啟用 `TCP_NODELAY`。
- `dns`：靜態記錄命中、回環 UDP 全鏈路查詢、64 並發同名查詢與純編解碼微基準。`hio_dns` 對比極簡 `tokio` 基線：命中場景用裸雜湊表作下界，查詢場景關閉快取，只測編碼、收發與解碼的真實開銷；`dns/singleflight_64` 驗證 hio 把 64 個等待者合併為一次在途查詢，tokio 基線則發出 64 個資料報。`dns/codec_encode_query` 與 `dns/codec_decode_reply_a4` 用同一名字和同一四條 A 記錄的報文，對比 `hio_dns` 堆疊上編解碼與 `hickory-proto` 0.26。`hickory-resolver` 會引入第二套快取/傳輸/單飛預設值完全不同的完整非同步 DNS 堆疊，故仍不接入。
- `mock`：`hio_mock` 全鏈路迴聲回歸與混沌開銷倍率，無競品。

## 接入評測

trait 是接入面：同步場景實作 `SyncCase`，非同步場景在 `Drive` 適配器上寫一次、所有執行環境皆能實例化，通道庫按拓撲實作 `ChanLib`（阻塞）、`MpmcLib`（多消費端）或共用的 `RtLib`（非同步端點，阻塞與 `rt` 矩陣共用一套 flavour）。競品按 `bench-庫名` 特性單獨裁剪，`bench` 特性包含全部；`monoio` 只在 Linux 的 `bench-monoio` 特性下編譯，不進入 Darwin/Windows 相依圖。

本機快速迭代：

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

評測二進位檔使用 `bench` 編譯設定檔：Cargo 會為 bench 目標強制 `panic = "unwind"`，而 `release` 設定檔使用 `panic = "abort"`。

`--filter` 依情境名稱、`--imp` 依實作名稱做子串過濾，可疊加。單獨執行一個實作便於搭配 `sample`、`perf` 剖析。`--exact` 把兩者改為整串相等：有些情境名稱是同伴情境的前綴（`chan/rt_spsc_b100` 與它的強制 SC 對照 `chan/rt_spsc_b100_sc`），子串過濾必然同時選中兩行，而程序層級計數無法拆分到行，只能靠整串匹配單獨選中一行。`--sec` 設定單個計時樣本的目標秒數，只接受 0.001 到 1 之間的值，越界直接報錯退出，不做靜默截斷；過濾後沒有任何可測用例時同樣以非零碼退出，並依提示改用更寬的 `--filter` 重試。

`--out` 指定的報告檔案在每完成一個測試案例後重寫一次，單個測試案例卡死時已完成的測試案例仍保留在檔案裡，可與按類別重跑的結果合併；只有正常結束才代表整輪完整，採集器仍以結束碼和註冊表指紋判定結果是否可用。

一鍵評測與文件渲染（主機清單在 `~/.config/action/bench.js` 的匯出陣列；單跑 `--local` 時無需該設定）：

```sh
./bench/suite/bench/bench.js                        # 全部主機
./bench/suite/bench/bench.js --local                # 僅更新本機（預設取 hostname）
./bench/suite/bench/bench.js --local c1             # 僅更新名為 c1 的本機快取（或 --local --name c1）
./bench/suite/bench/bench.js --host n1,sea          # 僅重跑指定主機並合併其餘主機已有快取
./bench/suite/bench/bench.js --local c1 --offline   # --offline 可搭配任意模式，跳過 S3 上傳並保留現有 SVG 連結
./bench/suite/bench/bench.js --render --offline     # 僅基於快取重新渲染圖表與文件
```

各主機獨立運行：某台失敗不影響其餘主機，失敗的主機不會拿舊結果覆蓋當前報告；局部更新（`--local` / `--host`）預設保留其餘主機的已有快取並在渲染完成後合併匯總。Linux 主機預設使用原生 `glibc`（`unknown-linux-gnu`）編譯運行評測，避免 `musl` 配置器影響吞吐量資料。若存在失敗主機，腳本在渲染完成後列出失敗原因並以非零碼退出。

## 程序級證據

`./tool/perfAudit.js` 收集穩態中位數回答不了的證據，輸出固定到 `target/perf/<run_id>/<host>/`，退出或收到訊號時清理暫存目錄：

```sh
./tool/perfAudit.js hyperfine   # 冷啟動：net/tcp_conn_rate 與 fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` 優先用 `sync; echo 3 > /proc/sys/vm/drop_caches` 作為 `--prepare`，核心拒絕時降級為更長預熱；`asm` 建置 `hio --bench audit_atomic` 產物後用 `objdump` 抽取指定符號的機器碼（可用 `--package`/`--bench`/`--example` 改目標）；`mca` 把同一符號交給 `llvm-mca` 輸出瓶頸表；`strace` 統計 `epoll_wait`/`io_uring_enter`/`read`/`write` 等系統呼叫次數。`--runs` 校驗為正整數、`--warmup` 校驗為非負整數，`--symbol` 逗號過濾後必須至少保留一個符號；僅實際運行的子命令建立對應輸出子目錄。工具要求本機原生編譯；遠端主機目前尚無統一路由，可自行透過 SSH 在目標機原生執行本腳本（`tool/testRun.js` 等運行封裝暫未接入 `perfAudit.js`，後續再接）。

## 負載無關的每單位工作量

`./tool/insBench.js` 用 `perf stat` 量一個情境做多少工作，而不是量它花了多少時間：鄰接程序、睿頻與頻率上限會把 `ns_med` 推動幾十個百分點，指令數卻不變。所以判斷「改動是否真的更省」時用它，判斷「使用者等多久」時才用 `ns_med`。

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` 涵蓋整個基準流程：預熱、校準與計時樣本都跑同一行，因此工具按 `hio_bench` 的取樣結構（`iter`、`lat_iter`、`retry_cnt`）重建行程實際處理的單位數，再換算成每訊息（或每位元組、每操作）的指令數、週期數、分支數、分支誤判與 L1 缺失。`--repeat` 取中位數並給出重複間的變異係數；同一建置下指令數的重複量測變異很小，跨會話因校準階梯佔比不同會有一點系統偏差。`--base` 讓基線與目前二進位檔逐輪交替量測，比單輪循序執行更抗漂移。

`--check` 跑內建自校驗。方向：`TypedSelect` 是 `Select` 的類型殼，兩行每單位指令數應在容差內一致；選擇器喚醒路徑優化後，指令數與週期數應同比下降，且與 `ns_med` 的變化同向。

基準的過濾預設是子串匹配、計數又是整個程序的，所以一次只能測一行：撞到多行命中時工具會自動改用 `--exact` 重試，仍選不中才報錯，而不是給出攤薄後的錯誤數字。`perf_event_paranoid` 過高時同樣報錯退出，不會靜默傳回 0。

## 指標

每個條目先校準迭代數直到一批填滿取樣窗口，再計時十五個樣本，報告中位、中位絕對偏差、P05、P95，以及單獨 128 次單操作探測得到的 P50 / P99 / P999 尾延遲；單次操作短於平台時鐘粒度時，探測自動在一批若干次操作上計時再換算，批次記入 `lat_iter`，避免奈秒級操作被量化成 0。固定批次場景（如整檔掃描）無法拆分單操作，則以整批樣本的上尾代替並保持欄位完整（`lat_iter` 為 0）。吞吐量按 `Work` 單位輸出：位元組行給頻寬，訊息行給 msg/s，操作行不偽造位元組速率。樣本的絕對偏差超過中位數 10%，或 P95 超過中位數 1.5 倍（偶發停頓）時，最多重測兩組並取離散度較小的一組，重測次數隨行記錄，避免共用機器的瞬間佔用污染彙總。同一場景註冊了多個 hio 實作時，彙總取其中最快的一個與最優競品比較。進度走標準錯誤，標準輸出保持純 JSON 供採集器讀取。

跨核阻塞通道場景的執行緒調度權在作業系統手中，同一建置可能穩定落在兩個不同的喚醒模式，單輪中位數隨之成倍變化。亞 2 倍的差距不宜由單輪定論，重複採集或提高 `--sec` 後再比較。

${ ./bench/detail.md }
