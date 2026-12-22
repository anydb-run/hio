# hio

Tværplatforms asynkron runtime, enkelttrådet pr. kerne med lavt mindeforbrug, designet til lagermotorer og multipath-netværkstransport.

Hver eksekveringskerne kører uafhængigt en privat begivenhedsløkke og mindepulje; varmstien eliminerer atomare operationer og låsekonkurrence, og inaktive fysiske sider returneres automatisk til operativsystemet, når højkonkurrencespitserne aftager.

## Ydelsestest

Nativt kompileret på 11 rigtige maskiner, sammenlignet med `tokio`, `smol`, `compio`, `monoio` samt diverse kanal-, kø- og bytebuffer-biblioteker på samme maskin, med dækning af Linux (x86_64, aarch64), macOS og Windows – i alt 103 sammenlignelige scenarier. Den geometriske gennemsnitlige fremskytningsfaktor over alle scenarier er ×1.4 (større end 1 betyder at hio er hurtigere):

| Platform | Antal maskiner | Geometrisk gennemsnitsacceleration |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Synkroniseringsprimitiver (×6,6), domænenavnopløsning (×4,4), timere (×3,8), signaler (×3) og opgaveafledelse (×2,6) fører an; kanaler, netværk og anmodningsklienter har indhentet benchmarkniveauet (×1), mens kun slottabellen (×0,7) fortsat ligger bagud. Forbedringspunkter er registreret i [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Se [evalueringrapporten](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md) for kategoriserede opsummeringer, sammenligninger pr. scenarie og detaljerede oplysninger pr. enhed.

## Kerneegenskaber

- Enkelkernet-scheduling: 56 bytes bias-baseret task-header, 2 KB fast ready-ringe med invasiv overflow-liste, 4 KB bitmap-baseret hierarkisk tidshjul, enkeltkernet resident hukommelse under 64 KB, nul atomare instruktioner i den varme sti.
- Fleksibel genvinding af fysiske sider: En tolags bitmap-baseret slottabel med mikrosider på 4 KB kombineret med `PagedGenSlab` uden type-diskriminering og en monotont stigende generationsgrænse forhindrer fejltræf. En pulje med fem niveauer af sidejustering returnerer automatisk fysisk hukommelse baseret på et glidende vandstandsniveau. Sammen med `idle`-modulet i `hio_tcp` bruger hver af 20.000 inaktive TCP-forbindelser på Linux kun 15 bytes heap-hukommelse (i alt 311,2 KiB; se [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) og [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem) for detaljer).
- Native tværplatformsdrev: Linux bruger som standard `io_uring` på moderne kernel (5.1+) med bevaret kernel-offload og går automatisk tilbage til `epoll` på ældre kernel eller i begrænsede containere. Backend kan angives via `RuntimeBuilder::backend` / `Backend` eller `HIO_LINUX_BACKEND`, og den faktiske backend kan slås op via `Runtime::backend()`; macOS tilpasser servicegrad for performance-/effektivitetskernel og eventbytehints; Windows integrerer nulbytes-sondering og trådløse I/O-ringe. Hver platform kompileres isoleret i separate pakker.
- Platformtilpasset optimering: Ved bygtid detekteres lavt strømforbrug, cgroup CPU-kvota og NUMA-lokale noder, hvorefter afbrydtsvent anvendes, kernel-polling-tråde undgås, og ringekøer allokeres på den lokale node; blokerende tråde nedgraderes pr. platform (macOS baggrundsservicegrad, Windows EcoQoS, Linux begrænsning til energieffektive kernetil). `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA` og `HIO_NO_NUMA_LOCAL` kan bruges til at overskrive.
- Ortogonale opdeling af kapaciteter: Netværksfundamentet, streaming, datagrammer, lokale domænesokler, fil-læsning/-skrivning, domænenavnopløsning, krypteret overførsel, indholdskomprimering og hypertextanmodninger er frikoblet fra hinanden. Funktioner aktiveres efter behov, og ikke-aktiverede moduler medfører nul kompileringsoverhead.
- Ren ejendomsudlejning: hele stacken baseret på ejendomsudlejning og forvaltede nul-kopi-vinduer; krypterede strømme bruger dobbeltbufferfri in-platse kryptering/afkryptering med kernetoffload-støtte; anmodningsmotoren bruger inline site-nøgler og ord-bredde vektor-scan.

## Lagdelt pakkestruktur

Workspace'et er lagdelt efter afhængighedens retning: kontrakt, grundlag, POSIX-basis, bagkond, scheduling, domæne og protokoller, applikationer, facade – samt en tværgående evalueringssuite. Hvert lag afhænger kun af det underliggende lag; medlemspakker kan udgives uafhængigt.

1. Kontraktlag: `hio_trait` (bufferdekonstruktionsprotokol, hardwaretopologi, inter-core-ophed og ortogonale drevtræk).
2. Grundlaglag: `hio_slab` (intrusiv kædelist og mikroside-slåetabel), `hio_buf` (råmarkørdekonstruktion, ikke-atomære slice-buffer, femtrins hukommelsespulje og generelle stream-kombinatorer), `hio_queue` (procesmellemliggende spirløse delte hukommelserringe, sekvenslåsbaseret slåetabel og adressebaseret vent-synkronisering).
3. POSIX-bundlag: `hio_posix` (POSIX-inkapsling delagt af Linux- og macOS-backends), `hio_linux_sys` (systemprimitiver delagt af de to Linux-eventloop), `hio_fsblock` (blokerende filmotor, genererer fildriver-videresendelse via `fs_driver_impl!`), `hio_reactor` (ready-motor delagt af de to POSIX-eventloop, genererer sokkeldriver-videresendelse via `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` og `uds_driver_impl!`).
4. Backend-lag: `hio_uring` (direkte tilkobling til `io_uring`-ringe uden inkapsling; multi-shot-ventere deler `multishot`-tilstandsmaskinen), `hio_linux` (automatisk tilpasning mellem `io_uring` og `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, ren minne-baseret deterministisk chaos-testbackend `hio_mock` og bare-metal-baseret backend `hio_bare`. Sokkel- og fildriverne i `hio_epoll` og `hio_mac` genereres af bundlagets makroer; der opretholdes kun eventloop, offentlige håndtag og platformsspecifikke systemkald.
5. Schedulerlag: `hio_exec` (enkeltkernel eventsløkke og lazy-start blokerende pulje), `hio_sync` (stackinline nul-hed-allokeringssynkroniseringsprimitiver), `hio_mesh` (på-efterførsel lazy-allokeret inter-core kanalgrid), `hio_chan` (blokerende og asynkron spirløse kanaler).
6. Domæne- og protokollag: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` og `hio_req` samt de klient- og serverfælles `hio_http_base` (fælles feltgrammatik, Huffman- og præfixheltalskodning for HTTP/1.1, HTTP/2 og HTTP/3), `hio_compress` (RFC 9110 `Accept-Encoding`-forhandling, `dyn`-fri kodnings- og afkodningskontrakt samt implementeringer af Zstandard/Brotli/gzip), `hio_h2` (HPACK, ramme-kodning/-afkodning ifølge RFC 9113 og single-core generationsspredning) og `hio_http1` (SIMD-baseret scanning af kontroltegn, token-tabellen i RFC 9110, opdeling af feltlinjer, forudlæsningsvindue og chunked-afkodning).
7. Applikationslag: `hio_srv` (HTTP/1.1-, HTTP/2- og HTTP/3-server), `hio_srv_mw` (generisk HTTP-middleware: tillid til klient-IP, CORS, begrænsning af anmodningskropstørrelse og anmodningstid), `hio_restart` (afbrydelsesfri overtagelse af lytning og eBPF-afledning), `hio_quic` (QUIC-overførsel), `hio_quic_dcid` (layout for QUIC-måls forbindelses-ID, delt mellem user-space-stakke og eBPF-genstartsrutning), `hio_h3` (HTTP/3 og QPACK), `hio_cert` (single-core dynamisk certifikatcache) og `hio_cert_trait` (kontrakt for certifikatindlæsning).

8. Facadelag: `hio_macro` (rens standardbibliotek process-uro makro uden afhængigheder) og top-niveaus statisk monteringsfacade `hio` (pakke- og biblioteknavnet er begge `hio`; interne optimerings- og tilkoblingssymboler afsluttes med `#[doc(hidden)]`).
9. Evalueringssuit: `hio_bench` (tværruntime ydelsesbenchmark) og `hio_bench_mem` (isoleret proces inaktive tilslutninger hukommelsesbevis).

RPC-kernen, enheds-Cookie- og CAPTCHA-ekstraktoren samt generatoren til makrofri kode er flyttet til det separate depot [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`). Browser-runtime'et befinder sig i `@i18n.site/icode`. Ved at bygge begge depoter fra kildekode skal `hix` checkoutes i en mappe på samme niveau som dette depot (`../hix`). Hvis der kun anvendes offentliggjorte crates, afhænger runtime'en af versionen, og det er ikke nødvendigt at checkoute kildekode.

## Brug og grænseflader

Opgaveopdeling og arkitekturudvikling – se [issue](https://atomgit.com/anydb/hio/tree/main/issue). Facadepakken har pakkenavnet `hio` og biblioteksnavnet `hio`.

Facaden aktiverer som standard `macro`, `epoll` og `uring`. Single-core-eksemplerne nedenfor kræver aktivering af `req`-funktionen (som implicit medbringer `tcp`, `dns`, `tls`, `fs` samt fuld komprimering med `zstd`/`br`/`gzip`), mens multi-core-eksemplerne kræver aktivering af `tcp`.

Når `srv` eller `req` aktiveres, kæder facaden som standard tre komprimeringsalgoritmer sammen. Hvis kun én algoritme ønskes, kan der anvendes snittene `compress-zstd`, `compress-br` eller `compress-gzip`. Hvis der kun kræves forhandling og kontrakt (uden at linke nogen kodnings- eller afkodningsimplementering), anvendes `compress`.

Facaden offentliggør desuden den generelle slottabel `hio::slab`, linjeformatgrammatik og kodning/afkodning i `hio::http`, kontrakten for indholdskodning i `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` og konfigurationer for hver algoritme) samt den deterministiske testbackend `hio::mock`. Protokollimplementeringer og tests kan genanvendes direkte uden direkte tilslutning til underliggende pakker.

Eksempel på minimal enkeltkernet kørsel:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Opret klient og send HTTPS-anmodning, læs hele responskroppen
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Bekvemmelighedsgrænseflader

Facaden i `hio::tcp` har fået nye bekvemmelighedsfunktioner baseret på den nuværende kerne, så du slipper for manuelt at oprette `NetCore`:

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

- `listen` / `listen_reused`: Binder lytteadresse på den nuværende runtime-kerne; den sidstnævnte aktiverer adressegenbrug.
- `connect`: Forbinder til en numerisk adresse.
- `connect_host` (kræver `dns`-feature): IP-literaler tilsluttes direkte; domænenavne opløses skiftevis med A/AAAA, og hver adresse deltager i en forskudt race – en defekt familie eller dødt adresse koster kun et RTTs overskud.
- `hio::current_resolver` / `hio::try_current_resolver`: henter trådenes opløser for den aktuelle kernel.

Bekvemmelighedsgrænseflader for buffer- og filside:

- `hio::buf::ReadRentExt::append(buf)`: Læser direkte ind i `Vec`'s resterende kapacitet og forlænger længden; ved nul ledig kapacitet returneres `Ok(0)` uden midlertidig allokering.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: Positioned skrivning skifter til delt modtager; bagenden commit'er ved eksplicit offset, og skriver i flere disjunkte intervaller kan køre parallelt.

Eksempel på multicore symmetrisk lytning (nul tværkerne-kø-omkostning):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Bind og genbrug lytteadresse
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Modtagelse med forvaltet vindue, efterfulgt af skrive tilbage som det er (`write` bruger adaptiv nullkopi baseret på belastningsstørrelse)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
