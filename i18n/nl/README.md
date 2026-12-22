# hio

Een platformonafhankelijke asynchrone runtime met één thread per core en een laag geheugengebruik, speciaal ontworpen voor opslagengines en multipad-netwerktransport.

Elke uitvoeringscore draait een eigen eventloop en geheugenpool, zonder atomische bewerkingen of lockcontentie in hot paths, en geeft ongebruikt fysiek geheugen automatisch aan het besturingssysteem terug nadat de piek in gelijktijdigheid is weggeëbd.

## Prestatie-evaluatie

Native compilatie op 11 fysieke machines, op dezelfde machine vergeleken met `tokio`, `smol`, `compio`, `monoio` en diverse bibliotheken voor kanalen, wachtrijen en bytebuffers, onder Linux (x86_64, aarch64), macOS en Windows, met in totaal 103 vergelijkbare scenario's. De geometrisch gemiddelde versnelling over alle scenario's bedraagt ×1.4 (een waarde groter dan 1 betekent dat hio sneller is):

| Platform | Aantal hosts | Geometrische gemiddelde versnelling |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Synchronisatieprimitieven (×6,6), domeinnaamoplossing (×4,4), timers (×3,8), signalen (×3) en taakafleiding (×2,6) voeren; kanalen, netwerken en request-clients hebben de referentie ingehaald (×1), alleen de slotentabel (×0,7) blijft achter. Verbeteringen staan vermeld in [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Categoriegemelde samenvatting, per-scenario-vergelijking en details per machine zijn te vinden in het [evalueringsrapport](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Belangrijkste kenmerken

- Single-core scheduling: 56-byte offset-telling taakteller-taakheader, 2 KB vaste ready-ring met intrusieve overflow-linked list, 4 KB bitmap-gelaagde timing wheel, single-core resident geheugen onder 64 KB, hot path zonder atomaire instructies.
- Elastische terugvrijgave van fysieke pagina's: de 4 KB-micropagina-tweelags-bitmappen-slotentabel in combinatie met de nul-discriminant-`PagedGenSlab` en een monotoon generatiemini voorkomen valse treffers; de vijftaps paginagealigneerde bufferpool geeft fysiek geheugen automatisch terug via een glijdend waterpeil. In combinatie met het `idle`-module van `hio_tcp` bedraagt het heapgeheugengebruik op Linux voor 20.000 idle TCP-verbindingen slechts 15 bytes per verbinding (311,2 KiB totaal heapgeheugen, zie [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) en [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Native drivers voor alle platforms: Linux gebruikt op moderne kernels (5.1+) standaard `io_uring` met behoud van kernel-offload en valt op oudere kernels of in beperkte containers automatisch terug op `epoll`. De backend kan worden opgegeven met `RuntimeBuilder::backend` / `Backend` of `HIO_LINUX_BACKEND`; de werkelijk gebruikte backend kan worden opgevraagd via `Runtime::backend()`. macOS stemt de serviceklassen af op prestatie- en efficiëntiekernen en ondersteunt bytehints voor gebeurtenissen; Windows combineert zero-byte keepalive-controles met I/O-ringen zonder threads. Elk platform wordt afzonderlijk verpakt en geïsoleerd gecompileerd.
- Platformadaptieve optimalisatie: tijdens de build worden de energiebesparende modus, cgroup-CPU-quota en het lokale NUMA-knooppunt gedetecteerd. Vervolgens wordt automatisch overgeschakeld op wachten op interrupts, worden pollingthreads in de kernel vermeden en worden ringwachtrijen op het lokale knooppunt toegewezen. Blokkerende threads worden platformspecifiek teruggeschroefd (achtergrondserviceklasse op macOS, EcoQoS op Windows en beperking tot de verzameling efficiëntiekernen op Linux). Dit kan worden overschreven met `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA` en `HIO_NO_NUMA_LOCAL`.
- Orthogonale capaciteitsplitsing: netwerkfundament, streamende overdracht, datagroammen, lokale domeinsockets, bestandslezen/schrijven, domeinnaamoplossing, versleutelde overdracht, inhoudcompressie en hypertextverzoeken zijn onderling ontkoppeld; schakel features in op basis van behoefte, niet-ingeschakelde modules kennen nul compileeroverhead.
- Zuiver ownership en borrowing: de volledige stack is gebaseerd op ownership, borrowing en een zero-copymodel met beheerde vensters; versleutelde streams gebruiken in-place versleuteling en ontsleuteling zonder dubbele buffering en ondersteunen kernel-offloading, terwijl de requestengine inline hostkeys en woordbrede vectorscans gebruikt.

## Gelaagde pakketstructuur

De workspace is gelagd volgens de afhankelijkheidsrichting: contracten, foundation, POSIX-basis, backends, scheduling, domein en protocollen, toepassingen, façade, plus een cross-runtime evaluatiesuite. Elke laag is uitsluitend afhankelijk van de onderliggende laag; leden kunnen onafhankelijk gepubliceerd worden.

1. Contractlaag: `hio_trait` (protocol voor bufferontleding, hardwaretopologie, wake-ups tussen kernen en orthogonale driver-traits).
2. Fundamentlaag: `hio_slab` (intrusieve gekoppelde lijsten en micropagina-slottabellen), `hio_buf` (ontleding van ruwe pointers, niet-atomische slicebuffers, geheugenpools met vijf niveaus en algemene stroomcombinatoren) en `hio_queue` (lockvrije shared-memory-ringen voor meerdere processen, seqlock-slottabellen en synchronisatie door op adressen te wachten).
3. POSIX-basilay: `hio_posix` (gedeelde POSIX-omsluiting voor de Linux- en macOS-backends), `hio_linux_sys` (systeemprimitieven gedeeld door de twee Linux-eventloopen), `hio_fsblock` (blokkerende bestandsmotor; genereert bestandsdriver-doorgeleiding via `fs_driver_impl!`), `hio_reactor` (readiness-engine gedeeld door de twee POSIX-eventloopen; genereert socketdriver-doorgeleiding via `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` en `uds_driver_impl!`).
4. Backendlap: `hio_uring` (nulomsluiting met directe koppeling aan `io_uring`-ringen; multi-shot-wachters delen de `multishot`-statemachine), `hio_linux` (automatische aanpassing tussen `io_uring` en `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, puur in-geheuren deterministische chaos-testbackend `hio_mock` en bare-metal backend `hio_bare`. De socket- en bestandsdrivers in `hio_epoll` en `hio_mac` worden gegenereerd door basislaagmaatschappen en behouden alleen de eventloop, openbare handlers en platformsysteemoproepen.
5. Planningslaag: `hio_exec` (gebeurtenislus voor één kern en een blokkerende pool die lui wordt gestart), `hio_sync` (synchronisatieprimitieven met inline stackopslag en zonder heaptoewijzingen), `hio_mesh` (een kanaalraster tussen kernen dat naar behoefte en lui wordt toegewezen) en `hio_chan` (blokkerende en asynchrone lockvrije kanalen).
6. Domein- en protocolniveau: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` en `hio_req`, plus de voor client én server gemeenschappelijke `hio_http_base` (veldgrammar, Huffman- en prefix-integers, gedeeld door HTTP/1.1, HTTP/2 en HTTP/3), `hio_compress` (RFC 9110 `Accept-Encoding`-negotiatie, dyn-vrije encoder/decoder-contract en Zstandard/Brotli/gzip-implementaties), `hio_h2` (HPACK, RFC 9113 frame-coder/decoder en single-core generatie-broadcastpoort) en `hio_http1` (SIMD-besturingsbytescan, RFC 9110 tokentabel, veldregelsplitsing, voorleesvenster en chunked-decoding).
7. Applicatielands: `hio_srv` (HTTP/1.1-, HTTP/2- en HTTP/3-server), `hio_srv_mw` (algemene HTTP-middleware: betrouwbare client-IP, CORS, limiet op verzoekgrootte en verzoektijd), `hio_restart` (onderbrekingvrije luisterhandover en eBPF-trafficverdeling), `hio_quic` (QUIC-transmissie), `hio_quic_dcid` (QUIC-doelverbindings-ID-indeling, gedeeld door userspace-stack en eBPF-herstartsroute), `hio_h3` (HTTP/3 en QPACK), `hio_cert` (single-core dynamische certificaatcache) en `hio_cert_trait` (certificaatlaadcontract).

8. Façadelaag: `hio_macro` (puur-stdlib procesmacro zonder externe dependencies) en de top-level statische assembly-façade `hio` (pakketnaam en biblioteknaam beide `hio`; interne tuning- en wiring-symbolen afgesloten via `#[doc(hidden)]`).
9. Evaluatiesuite: `hio_bench` (prestatietests tussen diverse runtimes) en `hio_bench_mem` (geheugenbewijs voor inactieve verbindingen in een geïsoleerd proces).

De RPC-kern, de apparaat-Cookie- en verificatiecode-extractor en de macro-vrije codegenerator zijn afgesplitst naar het aparte repository [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); de browser-runtime bevindt zich op `@i18n.site/icode`. Bij het bouwen van beide repositories vanuit broncode moet `hix` worden gecloned in de sibling-map van dit repository (`../hix`); bij uitsluitend gebruik van gepubliceerde crates volstaat een versiegebonden afhankelijkheid van deze runtime, zonder broncode te clone.

## Gebruik en interfaces

Zie [issue](https://atomgit.com/anydb/hio/tree/main/issue) voor de taakopdeling en de architectuurevolutie. De pakketnaam van het facade-pakket is `hio` en de bibliotheeknaam is `hio`.

De façade activeert standaard `macro`, `epoll` en `uring`; het single-core-voorbeeld hieronder vereist het `req`-feature (impliciet meebrengend `tcp`, `dns`, `tls`, `fs` en volledige `zstd`/`br`/`gzip`-compressie), het multicore-voorbeeld vereist `tcp`.

Bij activering van `srv` of `req` ketent de façade standaard drie compressiealgoritmen; voor een enkel algoritme gebruik je de `compress-zstd`, `compress-br` of `compress-gzip`-slice, en voor uitsluitend negotiatie en contract (zonder gelinkte codecs) gebruik je `compress`.

De façade publiceert tevens `hio::slab` (algemene slotentabel), `hio::http` (wireformat-grammar en codering/decodering), `hio::compress` (inhoudencoderingscontract: `Encoding`, `Codec`, `CodecChain`, `DecodeLimit` en configuraties per algoritme) en `hio::mock` (deterministische testbackend); protocolimplementaties en tests kunnen rechtstreeks hergebruikt worden zonder rechtstreeks te koppelen aan onderliggende pakketten.

Minimalistisch voorbeeld van uitvoering op één core:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Maak een client, stuur een HTTPS-aanvraag en lees de volledige antwoorder
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Handige interfaces

De façade `hio::tcp` voert handige functies toe die gebaseerd zijn op de actuele core, zodat handmatig aanmaken van `NetCore` niet meer nodig is:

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

- `listen` / `listen_reused`: bindt een luisteradres aan de actuele runtime-core; de laatste schakelt adreshergebruik in.
- `connect`: verbindt met een numeriek adres.
- `connect_host` (vereist de `dns`-feature): IP-literalen verbinden direct; domeinnamen worden A/AAAA-geïnterleaveerd geresolvd en per adres gestaggerd geraced – een foutfamily of dodelijk adres kost slechts een fractie van een RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: haalt de threadlokal resolver van de huidige core op.

Handige interfaces voor de buffering- en bestandskant:

- `hio::buf::ReadRentExt::append(buf)`: leest rechtstreeks in de resterende capaciteit van de `Vec` en vergroot de lengte; bij nul resterende capaciteit wordt `Ok(0)` teruggegeven zonder tussentijdse allocatie.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: gerichte schrijfbehandeling is gewijzigd naar een gedeelde ontvanger; de back-end dient expliciet af, en schrijfbehandelingen over meerdere disjuncte intervallen kunnen gelijktijdig in uitvoering zijn.

Voorbeeld van symmetrische listeners op meerdere cores (zonder overhead van cross-corewachtrijen):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Bind het luisteradres en hergebruik het
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Ontvangst via managed window, daarna ongewijzigd terugschrijven (`write` past zero-copy aan op de payloadgrootte)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
