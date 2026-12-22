# hio

Crossplattform, per-core single-threaded, low-memory asynchronous runtime, designat för lagringsmotorer och multipath-nätverkstransport.

Varje exekveringskärna kör ett eget privat evenemangscykelsked och minnespool, eliminerar atomära operationer och låskonkurrens på het sökväg samt återför automatiskt inaktive fysiskt minne till operativsystemet när högkonkurrensflöden avtar.

## Prestandaevaluerings

Natív kompilerat på 11 fysiska enheter och jämfört med `tokio`, `smol`, `compio`, `monoio` samt olika kanal-, kö- och bytebuffertbibliotek på samma maskin, med täckning av Linux (x86_64, aarch64), macOS och Windows – totalt 103 jämförbara scenarion. Fartfaktorns geometriska snitt över alla scenarion är ×1,4 (större än 1 anger att hio är snabbare):

| Plattform | Antal värddatorer | Geometriskt medelvärde av speedup |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Synkroniseringsprimitiver (×6.6), domänupplösning (×4.4), timers (×3.8), signaler (×3) och uppgiftsskaping (×2.6) ligger i ledet. Kanaler, nätverk och begärandeklient har uppnått baslinjen (×1), medan endast slotslistan (×0.7) fortfarande ligger efter. Förbättringsposter dokumenteras i [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Kategoriserad sammanfattning, scen-för-scen-jämförelse och detaljer per nod finns i [utvärderingsrapporten](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Kernfunktioner

- Enkelkärnsskedulering: 56 byte uppgiftsheader med offsetträkning, 2 KB fast beredtringsring med invasiv överloppslinkedlist, 4 KB bitmappad hierarkisk tidsring, permanent minnesfotavtryck under 64 KB per kärna, noll atomära instruktioner i den varma sökvägen.
- Elastisk återhämtning av fysiska sidor: 4 KB-mikrosidors tvåskikts bitmässlottabell kombinerad med diskriminantfri `PagedGenSlab` och en monot nedre generationsgräns för att förhindra falska träffar; en femstegs sidupplagd bufferpool återlämnar fysiskt minne automatiskt baserat på glidande vattennivå. Tillsammans med `hio_tcp`-modulen `idle` uppgår heap-utrymmet för 20 000 inaktiva TCP-anslutningar på Linux endast till 15 byte per anslutning (311.2 KiB totalt heap-minne, se [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) och [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Inbyggda drivrutiner för alla plattformar: Linux använder som standard `io_uring` på moderna kärnor (5.1+) och behåller avlastning till kärnan, med automatisk återgång till `epoll` på äldre kärnor eller i begränsade containrar. Backend kan anges med `RuntimeBuilder::backend` / `Backend` eller `HIO_LINUX_BACKEND`, och den faktiska backenden kan hämtas via `Runtime::backend()`; macOS anpassar tjänsteklasser för prestanda- och effektivitetskärnor samt byteindikationer för händelser; Windows kombinerar nollbyteskontroller av aktivitet med en I/O-ring utan trådar. Varje plattform paketeras separat och kompileras isolerat.
- Plattformsanpassad optimering: Vid bygget identifieras lågeffektläge, cgroup-CPU-kvoter och lokala NUMA-noder. Systemet växlar då automatiskt till avbrottsbaserad väntan, undviker pollingtrådar i kärnan och allokerar ringköer på den lokala noden. Blockerande trådar nedprioriteras plattformsspecifikt (tjänsteklass för bakgrund på macOS, EcoQoS på Windows och begränsning till en uppsättning effektivitetskärnor på Linux). Detta kan åsidosättas med `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA` och `HIO_NO_NUMA_LOCAL`.
- Ortogonal förmågeslicning: nätverksgrund, strömmande överföring, datagram, lokala domänsockets, filin-/utläsning, domänupplösning, krypterad överföring, innehållskomprimering och hypertextbegäranden är avkopplade från varandra. Aktivera funktioner efter behov – inaktiverade moduler har noll kompileringsoverhead.
- Ren äganderelag: hela stacken bygger på äganderelag och hanterad fönster null-kopieringsmodell, krypterade strömar använder dubbelbuffertfri platskrypto med stöd för kärnofflast, anropsmotorn använder inline stäcken och ordbreddsvikteradevektorskanning.

## Lagrat paketstruktur

Arbetsområdet är uppdelat i lager enligt beroenderiktning: kontrakt, grund, POSIX-bas, backend, schemaläggning, domän och protokoll, applikationer, fasad, utöver en tvärgående evalueringssviten för runtime. Varje lager beror enbart på lagret under, och medlemmar kan släppas oberoende.

1. Kontraktlagret: `hio_trait` (protokoll för buffertuppdelning, hårdvarutopologi, väckning mellan kärnor och ortogonala traits för drivrutiner).
2. Baslagret: `hio_slab` (intrusiva länkade listor och slottabeller för mikrosidor), `hio_buf` (uppdelning via råa pekare, icke-atomiska slice-buffertar, minnespooler i fem nivåer och generiska strömkombinatorer), `hio_queue` (låsfria ringar i delat minne mellan processer, slottabeller med sekvenslås och synkronisering via adressväntan).
3. POSIX-grundlagret: `hio_posix` (POSIX-inkapsling som delas av Linux- och macOS-backend:arna), `hio_linux_sys` (systemprimitiver som delas av de två Linux-händelseslingorna), `hio_fsblock` (den blockerande filmotorn, som använder `fs_driver_impl!` för att generera vidarebefordringskod för fildrivrutinen) och `hio_reactor` (beredskapsmotorn som delas av de två POSIX-händelseslingorna och som använder `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` och `uds_driver_impl!` för att generera vidarebefordringskod för socketdrivrutiner).
4. Backend-lagret: `hio_uring` (direkt åtkomst till `io_uring`-ringen utan wrapperskikt, med multishot-väntare som delar tillståndsmaskinen `multishot`), `hio_linux` (automatisk anpassning till `io_uring` och `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, backend:en `hio_mock` för deterministiska kaostester helt i minnet samt bare-metal-backend:en `hio_bare`. Socket- och fildrivrutinerna i `hio_epoll` och `hio_mac` genereras av makron i grundlagret; endast händelseslingorna, de publika handtagen och plattformens systemanrop behålls.
5. Schemaläggningslagret: `hio_exec` (enkärnig händelseloop och pool för blockerande arbete med lat start), `hio_sync` (synkroniseringsprimitiver som lagras inline på stacken utan heap-allokeringar), `hio_mesh` (kanalnät mellan kärnor med lat allokering vid behov), `hio_chan` (låsfria blockerande och asynkrona kanaler).
6. Domän- och protokollskikt: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` och `hio_req`, samt den gemensamma modulen för klient och server `hio_http_base` (fältgrammatik, Huffman och prefixheltal delade mellan HTTP/1.1, HTTP/2 och HTTP/3), `hio_compress` (RFC 9110 `Accept-Encoding`-förhandling, noll-`dyn`-kodningskontrakt med Zstandard/Brotli/gzip-implementeringar), `hio_h2` (HPACK, RFC 9113-ramkodning/avkodning och enkelnukleus-generationsbrom) samt `hio_http1` (SIMD-styrbyteavskanning, RFC 9110 token-tabell, fält- och radförgrepp, förläsningsfönster och chunked-avkodning).
7. Applikationsskikt: `hio_srv` (HTTP/1.1, HTTP/2 och HTTP/3-servers), `hio_srv_mw` (generiska HTTP-mellanlager: tillitvärdig klient-IP, CORS, begärandestorleksgränser och begärningstid), `hio_restart` (överlämning av lyssnande utan avbrott och eBPF-distribution), `hio_quic` (QUIC-överföring), `hio_quic_dcid` (QUIC-målanslutnings-ID-layout, delad mellan användarlägesstack och eBPF-omstartsrouting), `hio_h3` (HTTP/3 och QPACK), `hio_cert` (enkelnukleus dynamisk certifikatcache) och `hio_cert_trait` (certifikatläsningskontrakt).

8. Fasadlager: `hio_macro` (procedurmakror med ren standardbibliotek och nollberoenden) och fasaden `hio` på högst nivå (statiskt sammansatt; paketnamn och biblioteknamn är båda `hio`, interna justerings- och kopplingssymboler inneslutna med `#[doc(hidden)]`).
9. Utvärderingssvit: `hio_bench` (tvär-runtime prestandabenchmark) och `hio_bench_mem` (isolerad process – bevis för inaktiva anslutningars minne).

RPC-kärna, enhetscookie och verifieringskodextraherare samt makrolös kodgenerator har utsplittrats till det separata repositoryt [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`). Webbläsarruntiden finns i `@i18n.site/icode`. Vid källkodsbaserad byggnad av båda repositoryt samtidigt krävs att `hix` är kladat ut i samma nivå som detta repository (`../hix`). När du enbart konsumerar publicerade crates, deklarera versionerat beroende mot denna runtime – källkodsutkott krävs inte.

## Användning och gränssnitt

Uppdelning av uppgifter och arkitekturutveckling – se [issue](https://atomgit.com/anydb/hio/tree/main/issue). Fassadpaketets paketnamn är `hio`, och biblioteksnamnet är `hio`.

Facaden aktiverar som standard `macro`, `epoll` och `uring`. Exemplet nedan för enkelkärna kräver att funktionen `req` aktiveras (vilket implicit medför `tcp`, `dns`, `tls`, `fs` samt fullständig `zstd`/`br`/`gzip`-komprimering). Multi-core-exemplet kräver att `tcp` aktiveras.

Vid aktivering av `srv` eller `req` kedjar facaden som standard tre komprimeringsalgoritmer. För enbart en algoritm, använd slicen `compress-zstd`, `compress-br` eller `compress-gzip`. För enbart förhandling och kontrakt (utan länkning av kodningsavkodare), använd `compress`.

Facaden exponerar dessutom `hio::slab` (generisk slottabell), `hio::http` (trådsformatgrammatik och kodning/avkodning), `hio::compress` (innehållskodingskontrakt: `Encoding`, `Codec`, `CodecChain`, `DecodeLimit` samt konfigurationer per algoritm) och `hio::mock` (deterministiskt testbackend). Protokollimplementeringar och test kan återanvändas direkt utan att koppla till underliggande paket.

Minimalt enkärnsexekveringsexempel:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Skapa en klient, skicka en HTTPS-begäran och läs hela svarskroppen
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Bekväma gränssnitt

Fasaden `hio::tcp` har nya konveniensfunktioner baserade på den aktuella kärnan, så att man slipper manuellt skapa `NetCore`:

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

- `listen` / `listen_reused`: binder en lyssningsadress på den aktuella runtimekärnan; den senare aktiverar adressåteranvändning.
- `connect`: ansluter till en numerisk adress.
- `connect_host` (kräver `dns`-egenskap): IP-literaler ansluts direkt; domäner upplöses med A/AAAA växelvis och varje adress tävlar med stegvis förskjutning. Felfamilj eller död adress kostar bara en bråkdel av ett RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: hämtar den trådlokala upplösaren för aktuell kärna.

Bekväma gränssnitt för buffert- och filsidan:

- `hio::buf::ReadRentExt::append(buf)`: läser direkt in i `Vec`-ens återstående kapacitet och utökar dess längd; returnerar `Ok(0)` när återstående kapacitet är noll, utan mellanliggande allokering.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: positionella skrifter ändras till en delad mottagare; backenden skickar in med explicit offset, och skrifter till flera disjunkta intervall kan vara i flyg samtidigt.

Symmetrisk flerkärns lyssnande-exempel (noll tvärkärns kö-kostnad):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Bind och återanvänd lyssningsadressen
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Mottag i hanterat fönster, skriv sedan tillbaka oförändrad (`write` använder adaptiv nollkoppling efter laststorlek)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
