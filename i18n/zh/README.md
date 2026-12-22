# hio

跨平台每核单线程低内存异步运行时，专为存储引擎与多路径网络传输而设计。

每条执行核心独立运行私有事件循环与内存池，热路径消除原子操作与锁竞争，并在高并发洪峰退去后自动向操作系统归还空闲物理内存。

## 性能评测

11 台真机原生编译，与 `tokio`、`smol`、`compio`、`monoio` 及各类通道、队列、字节缓冲库同机对比，覆盖 Linux（x86_64、aarch64）、macOS 与 Windows，共 103 个可对比场景。全部场景的几何平均加速比为 ×1.4（大于 1 表示 hio 更快）：

| 平台 | 主机数 | 几何平均加速比 |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

同步原语（×6.6）、域名解析（×4.4）、定时器（×3.8）、信号（×3）与任务派生（×2.6）领先，通道、网络与请求客户端已追平基准（×1），仅槽位表（×0.7）仍落后，改进项记录在 [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo)。分类汇总、逐场景对比与分机明细见 [评测报告](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md)。

## 核心特点

- 单核调度：56 字节偏置计数任务头、2 KB 固定就绪环配合侵入式溢出链表、4 KB 位图分层时间轮，单核常驻内存低于 64 KB，热路径零原子指令。
- 物理页弹性回收：4 KB 微页双层位图槽位表与零判别式 `PagedGenSlab` 配合单调世代下界防误命中，五档页对齐缓冲池按滑动水位自动归还物理内存；配合 `hio_tcp` 的 `idle` 模块，Linux 上 20,000 条空闲 TCP 连接每连接堆占用仅 15 字节（311.2 KiB 总堆内存，详见 [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) 与 [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)）。
- 原生全平台驱动：Linux 在现代内核（5.1+）默认使用 `io_uring` 并保留内核卸载，在旧内核或受限容器中自动回退到 `epoll`，可用 `RuntimeBuilder::backend` / `Backend` 或 `HIO_LINUX_BACKEND` 指定，并经 `Runtime::backend()` 查询实际后端；macOS 适配大小核服务等级与事件字节提示；Windows 融合零字节探活与无线程输入输出环。各平台独立分包隔离编译。
- 平台自适应调优：构建时探测低功耗、cgroup CPU 配额与 NUMA 本地节点，自动改用中断等待、避免内核轮询线程并在本地节点分配环形队列；阻塞线程按平台降级（macOS 后台服务等级、Windows EcoQoS、Linux 限制到能效核集合），可用 `HIO_LOW_POWER`、`HIO_CGROUP_CPU_QUOTA`、`HIO_NO_NUMA_LOCAL` 覆盖。
- 能力正交切片：网络底座、流式传输、数据报、本地域套接字、文件读写、域名解析、加密传输、内容压缩与超文本请求彼此解耦，按需开启特性，未启用模块零编译开销。
- 纯粹所有权租借：全栈基于所有权租借与托管窗口零拷贝模型，加密流采用无双缓冲原地加解密且支持内核卸载，请求引擎使用内联站点键与词宽向量扫描。

## 分层包结构

工作区按依赖方向分层：契约、底座、POSIX 基础、后端、调度、领域与协议、应用、门面，另有跨运行时评测套件。每层只依赖下层，成员可独立发布。

1. 契约层：`hio_trait`（缓冲拆解协议、硬件拓扑、跨核唤醒与正交驱动特征）。
2. 底座层：`hio_slab`（侵入式链表与微页槽位表）、`hio_buf`（裸指针拆解、非原子切片缓冲、五档内存池与通用流组合子）、`hio_queue`（跨进程无锁共享内存环、序列锁槽位表与地址等待同步）。
3. POSIX 基础层：`hio_posix`（Linux 与 macOS 后端共享的 POSIX 封装）、`hio_linux_sys`（两个 Linux 事件循环共享的系统原语）、`hio_fsblock`（阻塞文件引擎，以 `fs_driver_impl!` 生成文件驱动转发）、`hio_reactor`（两个 POSIX 事件循环共用的就绪引擎，以 `tcp_driver_impl!`、`udp_driver_impl!`、`net_driver_impl!` 与 `uds_driver_impl!` 生成套接字驱动转发）。
4. 后端层：`hio_uring`（零封装直连 `io_uring` 环，多 shot 等待器共用 `multishot` 状态机）、`hio_linux`（`io_uring` 与 `epoll` 自动适配）、`hio_epoll`、`hio_mac`、`hio_win`、纯内存确定性混沌测试后端 `hio_mock` 与裸机后端 `hio_bare`。`hio_epoll` 与 `hio_mac` 的套接字与文件驱动由基础层宏生成，只保留事件循环、公开句柄与平台系统调用。
5. 调度层：`hio_exec`（单核事件循环与懒启动阻塞池）、`hio_sync`（栈内联零堆分配同步原语）、`hio_mesh`（按需懒分配跨核通道网格）、`hio_chan`（阻塞与异步无锁通道）。
6. 领域与协议层：`hio_signal`、`hio_net`、`hio_tcp`、`hio_udp`、`hio_uds`、`hio_fs`、`hio_dns`、`hio_tls` 与 `hio_req`，以及客户端与服务端共用的 `hio_http_base`（HTTP/1.1、HTTP/2 与 HTTP/3 共用的字段文法、Huffman 与前缀整数）、`hio_compress`（RFC 9110 `Accept-Encoding` 协商、零 `dyn` 编解码契约与 Zstandard/Brotli/gzip 实现）、`hio_h2`（HPACK、RFC 9113 帧编解码与单核代次广播门）和 `hio_http1`（SIMD 控制字节扫描、RFC 9110 token 表、字段行切分、预读窗口与 chunked 解码）。
7. 应用层：`hio_srv`（HTTP/1.1、HTTP/2 与 HTTP/3 服务端）、`hio_srv_mw`（通用 HTTP 中间件：可信客户端 IP、CORS、请求体大小限制与请求耗时）、`hio_restart`（零中断监听交接与 eBPF 分流）、`hio_quic`（QUIC 传输）、`hio_quic_dcid`（QUIC 目标连接 ID 布局，供用户态栈与 eBPF 重启路由共享）、`hio_h3`（HTTP/3 与 QPACK）、`hio_cert`（单核动态证书缓存）与 `hio_cert_trait`（证书加载契约）。

8. 门面层：`hio_macro`（纯标准库零依赖过程宏）与顶层静态装配门面 `hio`（包名与库名均为 `hio`，内部调优与接线符号以 `#[doc(hidden)]` 收口）。
9. 评测套件：`hio_bench`（跨运行时性能基准）与 `hio_bench_mem`（隔离进程空闲连接内存证明）。

RPC 内核、设备 Cookie 与验证码提取器、零宏代码生成器拆分到独立仓库 [hix](https://atomgit.com/net3/hix)（`hix`、`hix_cookie`、`hix_captcha`、`higen`），浏览器运行时位于 `@i18n.site/icode`。同时从源码构建两个仓库时，需将 `hix` 检出到本仓同级目录（`../hix`）；只消费已发布 crate 时按版本依赖本运行时，无需检出源码。

## 使用与接口

任务拆分与架构演进见 [issue](https://atomgit.com/anydb/hio/tree/main/issue)。门面包的包名是 `hio`，库名是 `hio`。

门面默认启用 `macro`、`epoll`、`uring`；下面的单核示例需开启 `req` 特性（隐式带入 `tcp`、`dns`、`tls`、`fs` 与完整的 `zstd`/`br`/`gzip` 压缩），多核示例需开启 `tcp`。

启用 `srv` 或 `req` 时门面默认串联三算法压缩；只保留单一算法可用 `compress-zstd`、`compress-br` 或 `compress-gzip` 切片，仅需协商与契约（不链接任何编解码器）时用 `compress`。

门面另公开 `hio::slab` 通用槽位表、`hio::http` 线格式文法与编解码、`hio::compress` 内容编码契约（`Encoding`、`Codec`、`CodecChain`、`DecodeLimit` 与各算法配置）、`hio::mock` 确定性测试后端，协议实现与测试可直接复用，无需直连下层包。

单核极简运行示例：

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // 创建客户端并发起 HTTPS 请求，读取完整响应体
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### 便捷接口

`hio::tcp` 门面新增基于当前核心的便捷函数，省去手工创建 `NetCore`：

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

- `listen` / `listen_reused`：在当前运行时核心绑定监听地址，后者开启地址复用。
- `connect`：连接数值地址。
- `connect_host`（需要 `dns` 特性）：IP 字面量直连；域名按 A/AAAA 交错解析并对每个地址错峰竞速，坏族或死地址只损失一个 RTT 的零头。
- `hio::current_resolver` / `hio::try_current_resolver`：取得当前核心的线程内解析器。

缓冲与文件侧的便捷接口：

- `hio::buf::ReadRentExt::append(buf)`：直接读入 `Vec` 的剩余容量并扩展长度，空余容量为零时返回 `Ok(0)`，不产生中间分配。
- `AsyncWriteAtRent::write_at(&self, buf, off)`：定位写改为共享接收者，后端按显式偏移提交，多个不相交区间的写可同时在途。

多核对称监听示例（零跨核队列开销）：

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // 绑定并复用监听地址
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // 托管窗口接收，再原样回写（`write` 按载荷大小自适应零拷贝）
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
