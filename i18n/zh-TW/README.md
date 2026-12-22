# hio

跨平台每核單執行緒低記憶體非同步執行時，專為儲存引擎與多路徑網路傳輸而設計。

每條執行核心獨立執行私有事件迴圈與記憶體池，熱路徑消除原子操作與鎖競爭，並在高併發洪峰退去後自動向作業系統歸還閒置實體記憶體。

## 效能評測

11 台真機原生編譯，與 `tokio`、`smol`、`compio`、`monoio` 及各類通道、佇列、位元組緩衝庫同機對比，涵蓋 Linux（x86_64、aarch64）、macOS 與 Windows，共 103 個可對比場景。全部場景的幾何平均加速比為 ×1.4（大於 1 表示 hio 更快）：

| 平台 | 主機數 | 幾何平均加速比 |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

同步原語（×6.6）、域名解析（×4.4）、定時器（×3.8）、訊號（×3）與任務派生（×2.6）領先，通道、網路與請求客戶端已追平基準（×1），僅槽位表（×0.7）仍落後，改進項記錄在 [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo)。分類彙總、逐場景對比與分機明細見 [評測報告](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md)。

## 核心特點

- 單核調度：56 位元組偏置計數任務頭、2 KB 固定就緒環配合侵入式溢位連結串列、4 KB 位圖分層時間輪，單核常駐記憶體低於 64 KB，熱路徑零原子指令。
- 物理頁彈性回收：4 KB 微頁雙層位圖槽位表與零判別式 `PagedGenSlab` 配合單調世代下界防誤命中，五檔頁對齊緩衝池按滑動水位自動歸還物理記憶體；配合 `hio_tcp` 的 `idle` 模組，Linux 上 20,000 條閒置 TCP 連線每連線堆佔用僅 15 位元組（311.2 KiB 總堆記憶體，詳見 [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) 與 [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)）。
- 原生全平台驅動：Linux 在現代內核（5.1+）預設使用 `io_uring` 並保留內核卸載，在舊內核或受限容器中自動回退到 `epoll`，可用 `RuntimeBuilder::backend` / `Backend` 或 `HIO_LINUX_BACKEND` 指定，並經 `Runtime::backend()` 查詢實際後端；macOS 適配大小核服務等級與事件位元組提示；Windows 融合零位元組探活與無線程輸入輸出環。各平台獨立分包隔離編譯。
- 平台自適應調優：構建時探測低功耗、cgroup CPU 配額與 NUMA 本地節點，自動改用中斷等待、避免內核輪詢線程並在本地節點分配環形佇列；阻塞線程按平台降級（macOS 背景服務等級、Windows EcoQoS、Linux 限制到能效核集合），可用 `HIO_LOW_POWER`、`HIO_CGROUP_CPU_QUOTA`、`HIO_NO_NUMA_LOCAL` 覆蓋。
- 能力正交切片：網路底座、串流傳輸、資料報、本地域套接字、檔案讀寫、域名解析、加密傳輸、內容壓縮與超文本請求彼此解耦，按需開啟特性，未啟用模組零編譯開銷。
- 純粹所有權租借：全棧基於所有權租借與託管視窗零複製模型，加密串流採用無雙緩衝原地加解密且支援核心卸載，請求引擎使用內聯站點金鑰與詞寬向量掃描。

## 分層套件結構

工作區按依賴方向分層：契約、底座、POSIX 基礎、後端、調度、領域與協議、應用、門面，另有跨執行時評測套件。每層只依賴下層，成員可獨立發布。

1. 契約層：`hio_trait`（緩衝拆解協議、硬體拓撲、跨核心喚醒與正交驅動特徵）。
2. 底座層：`hio_slab`（侵入式鏈表與微頁槽位表）、`hio_buf`（裸指針拆解、非原子切片緩衝、五檔記憶體池與通用流組合子）、`hio_queue`（跨進程無鎖共享記憶體環、序列鎖槽位表與地址等待同步）。
3. POSIX 基礎層：`hio_posix`（Linux 與 macOS 後端共用的 POSIX 封裝）、`hio_linux_sys`（兩個 Linux 事件迴圈共用的系統原語）、`hio_fsblock`（阻塞檔案引擎，以 `fs_driver_impl!` 產生檔案驅動轉發）、`hio_reactor`（兩個 POSIX 事件迴圈共用的就緒引擎，以 `tcp_driver_impl!`、`udp_driver_impl!`、`net_driver_impl!` 與 `uds_driver_impl!` 產生 socket 驅動轉發）。
4. 後端層：`hio_uring`（零封裝直連 `io_uring` 環，多 shot 等待器共用 `multishot` 狀態機）、`hio_linux`（`io_uring` 與 `epoll` 自動適配）、`hio_epoll`、`hio_mac`、`hio_win`、純記憶體確定性混沌測試後端 `hio_mock` 與裸機後端 `hio_bare`。`hio_epoll` 與 `hio_mac` 的 socket 與檔案驅動由基礎層巨集產生，只保留事件迴圈、公開控制代碼與平台系統呼叫。
5. 調度層：`hio_exec`（單核心事件循環與懶啟動阻塞池）、`hio_sync`（棧內聯零堆分配同步原語）、`hio_mesh`（按需懶分配跨核心通道格柵）、`hio_chan`（阻塞與非同步無鎖通道）。
6. 領域與協議層：`hio_signal`、`hio_net`、`hio_tcp`、`hio_udp`、`hio_uds`、`hio_fs`、`hio_dns`、`hio_tls` 與 `hio_req`，以及客戶端與伺服器共用的 `hio_http_base`（HTTP/1.1、HTTP/2 與 HTTP/3 共用的欄位文法、Huffman 與前綴整數）、`hio_compress`（RFC 9110 `Accept-Encoding` 協商、零 `dyn` 編解碼契約與 Zstandard/Brotli/gzip 實現）、`hio_h2`（HPACK、RFC 9113 幀編解碼與單核代次廣播閘）與 `hio_http1`（SIMD 控制位元組掃描、RFC 9110 token 表、欄位行切分、預讀視窗與 chunked 解碼）。
7. 應用層：`hio_srv`（HTTP/1.1、HTTP/2 與 HTTP/3 伺服器端）、`hio_srv_mw`（通用 HTTP 中間件：可信客戶端 IP、CORS、請求體大小限制與請求耗時）、`hio_restart`（零中斷監聽交接與 eBPF 分流）、`hio_quic`（QUIC 傳輸）、`hio_quic_dcid`（QUIC 目標連線 ID 佈局，供使用者態棧與 eBPF 重啟路由共享）、`hio_h3`（HTTP/3 與 QPACK）、`hio_cert`（單核動態憑證快取）與 `hio_cert_trait`（憑證載入契約）。

8. 門面層：`hio_macro`（純標準庫零依賴過程宏）與頂層靜態裝配門面 `hio`（包名與庫名均為 `hio`，內部調優與接線符號以 `#[doc(hidden)]` 收口）。
9. 評測套件：`hio_bench`（跨執行時效能基準）與 `hio_bench_mem`（隔離行程閒置連線記憶體證明）。

RPC 核心、裝置 Cookie 與驗證碼提取器、零宏碼產生器拆分到獨立倉庫 [hix](https://atomgit.com/net3/hix)（`hix`、`hix_cookie`、`hix_captcha`、`higen`），瀏覽器執行時位於 `@i18n.site/icode`。同時從原始碼建構兩個倉庫時，需將 `hix` 檢出到本倉同級目錄（`../hix`）；只消費已發布 crate 時按版本依賴本執行時，無需檢出原始碼。

## 使用與介面

任務拆分與架構演進見 [issue](https://atomgit.com/anydb/hio/tree/main/issue)。門面包的包名是 `hio`，庫名是 `hio`。

門面預設啟用 `macro`、`epoll`、`uring`；下面的單核範例需開啟 `req` 特性（隱式帶入 `tcp`、`dns`、`tls`、`fs` 與完整的 `zstd`/`br`/`gzip` 壓縮），多核範例需開啟 `tcp`。

啟用 `srv` 或 `req` 時門面預設串聯三演算法壓縮；只保留單一演算法可用 `compress-zstd`、`compress-br` 或 `compress-gzip` 切片，僅需協商與契約（不連結任何編解碼器）時用 `compress`。

門面另公開 `hio::slab` 通用槽位表、`hio::http` 線格式文法與編解碼、`hio::compress` 內容編碼契約（`Encoding`、`Codec`、`CodecChain`、`DecodeLimit` 與各演算法配置）、`hio::mock` 確定性測試後端，協議實現與測試可直接複用，無需直連下層套件。

單核極簡執行範例：

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // 建立客戶端並發起 HTTPS 請求，讀取完整回應主體
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### 便捷介面

`hio::tcp` 門面新增基於當前核心的便捷函數，省去手工建立 `NetCore`：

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

- `listen` / `listen_reused`：在當前運行時核心綁定監聽位址，後者開啟位址重用。
- `connect`：連線數值位址。
- `connect_host`（需要 `dns` 特性）：IP 字面量直連；域名按 A/AAAA 交錯解析並對每個地址錯峰競速，壞族或死地址只損失一個 RTT 的零頭。
- `hio::current_resolver` / `hio::try_current_resolver`：取得當前核心的執行緒內解析器。

緩衝與檔案側的便捷介面：

- `hio::buf::ReadRentExt::append(buf)`：直接讀入 `Vec` 的剩餘容量並擴展長度，空餘容量為零時回傳 `Ok(0)`，不產生中間分配。
- `AsyncWriteAtRent::write_at(&self, buf, off)`：定位寫改為共用接收者，後端依顯式偏移提交，多個不相交區間的寫可同時在途。

多核對稱監聽範例（零跨核心佇列開銷）：

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // 綁定並重用監聽位址
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // 託管窗口接收，再原樣回寫（`write` 按載荷大小自適應零複製）
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
