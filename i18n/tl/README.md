# hio

Cross-platform na per-core, single-threaded, low-memory na async runtime, na idisenyo para sa storage engine at multipath network transmission。

Bawat execution core ay nagpapatakbo ng sariling private event loop at memory pool; tinatanggal ng mga hot path ang mga atomic operation at lock contention, at awtomatikong ibinabalik ang mga idle na physical memory sa operating system pagkatapos lumipas ang high-concurrency peak。

## Pagsusuri ng Pagganap

11 na real na makina, native-compile, at ipinahambing sa parehong makina ang `tokio`, `smol`, `compio`, `monoio`, at iba pang mga channel, queue, at byte buffer library; saklaw ay Linux (x86_64, aarch64), macOS, at Windows, may 103 na maaaring ihambing na scenario. Ang geometric mean speedup ng lahat ng scenario ay ×1.4 (kung mas malaki kaysa sa 1, mas mabilis ang hio):

| Platform | Bilang ng makina | Geometric mean speedup |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Nangunguna ang synchronization primitives (×6.6), domain name resolution (×4.4), timers (×3.8), signals (×3), at task spawning (×2.6); naabot na ng channels, network, at request client ang baseline (×1), habang ang slot table (×0.7) lang ang nahuhuli pa. Nakatala ang mga pagpapabuti sa [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Tingnan ang [benchmark report](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md) para sa buod ayon sa kategorya, paghahambing sa bawat senaryo, at detalye bawat variant.

## Pangunahing Katangian

- Isang-core na scheduling: 56-byte biased-count task header, 2-KB fixed ready ring na may intrusive overflow linked list, 4-KB bitmap hierarchical timing wheel; ang resident memory ng isang core ay mas mababa sa 64 KB, at walang atomic instruction sa hot path.
- Flexible na pagbawi ng physical page: pinagsasama ng 4 KB micro-page two-level bitmap slot table at ng zero-discrimination `PagedGenSlab` ang monotonic generation lower bound para maiwasan ang mga maling hit; awtomatikong ibinabalik ng five-tier page-aligned buffer pool ang physical memory ayon sa sliding water level. Kasama ang `idle` module ng `hio_tcp`, ang bawat isa sa 20,000 idle na TCP connection sa Linux ay gumagamit lamang ng 15 bytes sa heap (311.2 KiB na kabuuang heap memory; tingnan ang [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) at [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem) para sa mga detalye).
- Mga natibong drayber sa lahat ng platforma: Ang Linux sa modernong kernel (5.1+) ay gumagamit ng `io_uring` nang deprekot at pinapanatili ang kernel offload; sa lumang kernel o limitado na container, awtomatikong bumabalik sa `epoll`. Maaaring itukoy gamit ang `RuntimeBuilder::backend` / `Backend` o `HIO_LINUX_BACKEND`, at sanaysayin ang aktwal na backend gamit ang `Runtime::backend()`; ang macOS ay naaangkop sa mga antas ng serbisyo ng big/little core at mga hint ng event byte; ang Windows ay pinagsasama ang zero-byte probe at mga threadless na input/output ring. Bawat platforma ay hiwalay na pakete at naka-isolate sa pagko-compile.
- Awtomatikong pag-aangkop at pagsasaayos ayon sa platforma: Sa panahon ng pagbuo, nasusukdan ang low power mode, cgroup CPU quota, at NUMA local node; awtomatikong lumilipat sa interrupt-based waiting, inaalis ang kernel polling thread, at ina-allocate ang ring queue sa local node; ang mga blocking thread ay naibababa ayon sa platforma (macOS background service level, Windows EcoQoS, Linux limitado sa energy-efficient core set). Maaaring i-override gamit ang `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- Orthogonal na paghahati ng kakayahan: pinaghiwalay ang network foundation, streaming transfer, datagram, local domain socket, file read/write, domain name resolution, encrypted transmission, content compression, at hypertext request; maaaring i-enable ang mga feature ayon sa pangangailangan, at ang mga hindi ginagamit na module ay may zero compilation overhead.
- Pang-moto na ownership lease：ang buong stack ay nakabase sa ownership lease at managed window zero-copy model；ang encrypted stream ay gumagamit ng double-buffer-free in-place encryption/decryption na may kernel offload support；ang request engine ay gumagamit ng inline site key at word-width vector scanning。

## Layered Package Structure

Nahahati ang workspace sa mga layer ayon sa direksyon ng dependency: contract, foundation, POSIX base, backend, scheduling, domain at protocol, application, at facade; mayroon ding cross-runtime evaluation suite. Bawat layer ay umaasa lamang sa layer sa ilalim, at maaaring i-release nang hiwalay ang mga miyembro.

1. Antas ng kontrata: `hio_trait` (buffer decomposition protocol, hardware topology, cross-core wakeup at orthogonal driver traits).
2. Antas ng pundasyon: `hio_slab` (intrusive linked list at micro-page slot table), `hio_buf` (raw pointer decomposition, non-atomic slice buffer, lima-antasan na memory pool at generic stream combinator), `hio_queue` (cross-process lock-free shared memory ring, sequence-lock slot table at address-wait synchronization).
3. POSIX base layer: `hio_posix` (POSIX wrapper na ginagamit ng magkatabi ang Linux at macOS backend), `hio_linux_sys` (system primitive na ginagamit ng magkatabi ang dalawang Linux event loop), `hio_fsblock` (blocking file engine, gumagamit ng `fs_driver_impl!` para i-generate ang file driver forwarding), `hio_reactor` (readiness engine na ginagamit ng magkatabi ang dalawang POSIX event loop, gumagamit ng `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` at `uds_driver_impl!` para i-generate ang socket driver forwarding).
4. Backend layer: `hio_uring` (zero-wrapper, direktang konek sa `io_uring` ring; multi-shot waiter na ginagamit ng magkatabi ang `multishot` state machine), `hio_linux` (auto-adaptation ng `io_uring` at `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, pure-memory deterministic chaos test backend na `hio_mock` at bare-metal backend na `hio_bare`. Ang socket at file driver ng `hio_epoll` at `hio_mac` ay ginagawa ng base layer macros—natitira lamang ang event loop, public handle at platform system call.
5. Antas ng pag-schedule: `hio_exec` (single-core event loop at lazy-start blocking pool), `hio_sync` (stack-inlined zero-heap-allocation na synchronization primitive), `hio_mesh` (on-demand lazy-allocated na cross-core channel mesh), `hio_chan` (blocking at async na lock-free channel).
6. Mga layer ng domain at protocol: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls`, at `hio_req`, pati na rin ang `hio_http_base` na ginagamit ng client at server (gramatika ng field na pinagsasaluhan ng HTTP/1.1, HTTP/2, at HTTP/3; Huffman at prefix integer), `hio_compress` (negosasyon ng `Accept-Encoding` ayon sa RFC 9110, zero-`dyn` na encoding/decoding contract, at mga implementasyon para sa Zstandard/Brotli/gzip), `hio_h2` (HPACK, frame encoding/decoding ayon sa RFC 9113, at single-core generation broadcast gate), at `hio_http1` (SIMD control-byte scanning, token table ayon sa RFC 9110, paghahati ng field lines, pre-read window, at chunked decoding).
7. Application layer: `hio_srv` (HTTP/1.1, HTTP/2, at HTTP/3 server), `hio_srv_mw` (pangkalahatang HTTP middleware: mapagkakatiwalaang client IP, CORS, limitasyon sa laki ng request body, at tagal ng request), `hio_restart` (zero-interruption handoff sa listener at eBPF-based traffic steering), `hio_quic` (QUIC transport), `hio_quic_dcid` (layout ng QUIC destination connection ID, para sa pagbabahagi sa user-space stack at eBPF restart routing), `hio_h3` (HTTP/3 at QPACK), `hio_cert` (single-core dynamic certificate cache), at `hio_cert_trait` (certificate loading contract).

8. Facade layer: `hio_macro` (pure standard library procedural macro na walang dependency) at ang top-level static assembly facade na `hio` (parehong `hio` ang package name at library name; ang internal tuning at wiring symbols ay tinatago gamit ang `#[doc(hidden)]`).
9. Benchmark suite: `hio_bench` (cross-runtime performance benchmark) at `hio_bench_mem` (isolated process idle connection memory proof).

Ang RPC kernel, device cookie at CAPTCHA extractor, at zero-macro code generator ay inihati sa hiwalay na repositoryong [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); ang browser runtime ay nasa `@i18n.site/icode`. Kapag binuo ang dalawang repository mula sa source code, kailangang i-checkout ang `hix` sa kaparehong antas ng directory ng kasalukuyang repo (`../hix`); kung gagamitin lang ang na-release na crate, i-depend na lang ito ayon sa bersyon sa runtime na ito at hindi na kailangang i-checkout ang source code.

## Paggamit at Interface

Para sa paghahati-hati ng mga gawain at ebolusyon ng arkitektura, tingnan ang [issue](https://atomgit.com/anydb/hio/tree/main/issue). Ang pangalan ng package ng facade ay `hio`, at ang pangalan ng library ay `hio`.

Default na naka-enable sa facade ang `macro`, `epoll`, at `uring`; kailangang i-enable ang `req` feature para sa single-core example sa ibaba (na awtomatikong nagsasama ng `tcp`, `dns`, `tls`, `fs`, at kumpletong `zstd`/`br`/`gzip` compression), habang kailangang i-enable ang `tcp` para sa multi-core example.

Kapag naka-enable ang `srv` o `req`, awtomatikong magkakasunod na gagamitin ng facade ang tatlong compression algorithm; para sa iisang algorithm lang, gamitin ang `compress-zstd`, `compress-br`, o `compress-gzip` slice. Kung negosasyon at contract lang ang kailangan (nang hindi nagli-link ng anumang encoder/decoder), gamitin ang `compress`.

Inilalantad din ng facade ang pangkalahatang slot table na `hio::slab`, wire-format grammar at encoding/decoding na `hio::http`, content-encoding contract na `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit`, at mga configuration para sa bawat algorithm), at deterministic test backend na `hio::mock`. Maaaring direktang gamitin muli ang mga implementasyon at test ng protocol nang hindi na kailangang direktang kumonekta sa mga lower-level package.

Minimal single-core execution halimbawa：

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Lumilikha ng client at nagpapatupad ng HTTPS request, bumabasa ng buong response body
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Mga Convenient Interface

Idinagdag ng `hio::tcp` facade ang mga convenient function na batay sa kasalukuyang core, upang maiwasan ang manual na pagbuo ng `NetCore`:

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

- `listen` / `listen_reused`: ipinagbubuklod ang listening address sa kasalukuyang runtime core; pinapatupad ng huli ang address reuse.
- `connect`: kumonek sa numeric address.
- `connect_host` (nangangailangan ng `dns` feature): direktang konektado ang IP literal; ang domain name ay nagre-resolve ng A/AAAA records nang salit-salit at nagpapabilis sa bawat address nang may staggered timing, kaya kung may masamang pamilya o dead address, bahagyang bahagi lamang ng isang RTT ang masasayang.
- `hio::current_resolver` / `hio::try_current_resolver`: kinukuha ang thread-local resolver ng kasalukuyang core.

Mga convenient interface para sa buffer at file side:

- `hio::buf::ReadRentExt::append(buf)`: diretso na binabasa sa natitirang capacity ng `Vec` at pinapalawak ang haba; kapang zero ang free capacity, ibinabalik ang `Ok(0)`, walang intermediate allocation.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: ang positioned write ay ginawang shared receiver, inia-submit ng backend gamit ang explicit offset; ang mga write sa maraming disjoint intervals ay maaaring sabay na in-flight.

Multi-core symmetric listening halimbawa（zero cross-core queue overhead）：

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Ibind at i-reuse ang listening address
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Tanggapin gamit ang managed window, pagkatapos ay isulat pabalik nang walang pagbabago (ang `write` ay awtomatikong gumagamit ng zero-copy ayon sa laki ng payload)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
