# hio

Plattformuavhengig, lågminne asynkron kjern med éin tråd per kjerne, designa for lagermotorar og flerbanes nettverkstransport.

Kvar køyrkjerne køyrer eigen hendingssyklus og minnepulje uavhengig av dei andre. Varmeparadene er frie for atomære operasjonar og låsekonfliktar, og fritt fysisk minne vert automatisk gjeve attende til operativsystemet når konkurrensespisset er over.

## Ytningsovn

11 sanne maskinar, natively kompilerast, samanlikna på same maskin med `tokio`, `smol`, `compio`, `monoio` og ulike kanalar, køar og bytebuffer-bibliotek, dekkjer Linux (x86_64, aarch64), macOS og Windows, med i alt 103 samanliknbare scenarier. Det geometriske gjennomsnittet for alle scenarier er ×1.4 (større enn 1 tyder at hio er raskare):

| Plattform | Antal maskinar | Geometrisk gjennomsnittleg akselerasjon |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Synkroniseringsprimitivar (×6.6), domenenamneløysing (×4.4), timarar (×3.8), signal (×3) og oppretting av oppgåver (×2.6) ligg framme; kanalar, nettverk og førespurnadsklientar har nådd referansenivået (×1), medan berre slotstabellen (×0.7) framleis ligg etter. Forbetringar er dokumenterte i [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). For klassifiserte samansetjingar, scenario-for-scenario-samanlikningar og detaljar per maskin, sjå [testrapport](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Kjerneegenskapar

- Ein-kjernescheduling: 56-byte bias-teljing i oppgåvehode, 2 KB fastt beredskapsring med invasiv overflyttlenkeliste, 4 KB hierarkisk tidshjul med bitmap, fastt minne per kjerne under 64 KB, ingen atomære kommandoar på den varme bana.
- Elastisk gjeninnhenting av fysiske sider: ein todelt bitkartslotstabell for 4 KB-mikrosider og den predikatsfrie `PagedGenSlab` brukar ein monoton nedre grense for generasjonar for å unngå feiltreff; ein buferpool med fem sidjejusterte nivåar gjev tilbake fysisk minne automatisk etter eit glidande vassnivå. Saman med `idle`-modulen i `hio_tcp` bruker kvar av 20 000 inaktive TCP-tilkoplingar på Linux berre 15 byte i haugen (til saman 311,2 KiB haugminne; detaljar i [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) og [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Innbygde fullplattformsdtrar: Linux brukar som standard `io_uring` på moderne kjernar (5.1+) med bevart kjerneavlasting, fell automatisk tilbake til `epoll` på eldre kjernar eller avgrensa kontainerar; kan angis med `RuntimeBuilder::backend` / `Backend` eller `HIO_LINUX_BACKEND`, og den faktiske backend kan holtast med `Runtime::backend()`; macOS tilpassar tenenivå for store/små kjarnar og hendingbytes-hint; Windows smeltar saman nullbytes-livssjekk og trådlause inndata- og utdataringar. Kvart plattform pakkar eigen modul med isolert kompilering.
- Plattformadaptiv justering: Ved bygging detekterer lågstrømsmodus, cgroup-CPU-kvote og NUMA-lokal node; byttar automatisk over til bruddventing, unngår kjernepollingstrådar og allokerer ringkjø på lokal node; blokkerande trådar nedgraderast etter plattform (macOS bakgrunns-tenenivå, Windows EcoQoS, Linux avgrensa til energieffektive kjarnar), kan overstyrast med `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- Ortogonale kapasitetsskiver: nettverksgrunnlaget, strømate overføring, datapakkar, lokale sokklar, fileskriving og -lesing, domenenamneløysing, kryptert overføring, innhaldskomprimering og hypertextførespurnader er frikopla frå kvarandre. Funksjonar blir aktiverte etter behov, og ikkje-aktiverte modular medfører null kompileringsoverhead.
- Rent eigedomslei: heile stakken bygger på eigedomslei og vertskapsvindu nullkopieringsmodell, krypterte strømar brukar bufferlaus på-staden kryptering og dekryptering med støtte for kjernefrålading, forespursmotoren bruker inline stasjonsnøklar og ordbreidd vektorskanning.

## Lagdelt pakkstruktur

Arbeidsrommet er lagdelt etter avhengigheitsretning: kontrakt, grunnplattform, POSIX-grunnlag, backend, skedulering, fagområde og protokoll, applikasjonar, fasade, samt testutstyr som spenner over fleire køyringsmiljø. Kvart lag er berre avhengig av lag under seg, og enkeltmedlem kan publiserast uavhengig.

1. Kontraktlaget: `hio_trait` (bufferoppdelingsprotokoll, hardvarettopologi, tverrkjerne vekking og ortogonale drivartrekk).
2. Grunnlagslaget: `hio_slab` (invasive lenkelister og mikrosideslottstabellar), `hio_buf` (råpeikargjenverdling, ikkje-atomære slice-buffar, femnivå minnepool og generiske straumkompositorar), `hio_queue` (tverr-prosess låslause delte minneringar, sekvenslåsslottstabellar og adresseventingssynkronisering).
3. POSIX-grunnlag: `hio_posix` (POSIX-omslagg som delast mellom Linux- og macOS-bakende), `hio_linux_sys` (systemprimitive som delast mellom dei to Linux-hendingssykla), `hio_fsblock` (blokkerande filmotor, som med `fs_driver_impl!` genererar fildriverframoverføring), `hio_reactor` (beredskapsmotor som delast mellom dei to POSIX-hendingssykla, som med `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` og `uds_driver_impl!` genererar sokkeldriverframoverføring).
4. Bakendelag: `hio_uring` (noll-omslagg direkte til `io_uring`-ring, flerskot-ventarar deler `multishot`-tilstandsmaskin), `hio_linux` (auto-tilpassing mellom `io_uring` og `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, rein minnebasert deterministisk kaos-testbakende `hio_mock` og nakenmaskin-bakende `hio_bare`. Sokkel- og fildrivarar i `hio_epoll` og `hio_mac` genererast av makkar i grunnlaget; berre hendingssykla, opne handtak og plattform-systemkall er bevarte.
5. Planleggjingslaget: `hio_exec` (enkjernes hendingsyklus og lat-start blokkerande pulle), `hio_sync` (stakk-inlinerte null-happallokering-synkroniseringsprimitivar), `hio_mesh` (etter-behov lat-allokerande tverrkjernes kanalnett), `hio_chan` (blokkerande og asynkrone låslause kanalar).
6. Domene- og protokollnivå: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` og `hio_req`, i tillegg til `hio_http_base` som er felles for klientar og tenarar (felt syntaks, Huffman-koding og prefiksental felles for HTTP/1.1, HTTP/2 og HTTP/3), `hio_compress` (RFC 9110-avtaling av `Accept-Encoding`, kode-/avkodingskontrakt utan `dyn` og implementasjonar for Zstandard/Brotli/gzip), `hio_h2` (HPACK, rammeavkoding og -koding i tr med RFC 9113 og éinkjerne-broadcast med generasjonsdører) og `hio_http1` (SIMD-styrt skanning av kontrollbytear, token-tabell for RFC 9110, oppdeling av feltrekkjer, førehandslesevindauge og chunked-avkoding).
7. Applikasjonslag: `hio_srv` (HTTP/1.1-, HTTP/2- og HTTP/3-tenarar), `hio_srv_mw` (generisk HTTP-mellomvare: godkjende klient-IP, CORS, avgrensing av førespurnadstorleik og responstid), `hio_restart` (avbrotfri overlevering av lytting og eBPF-avleiing), `hio_quic` (QUIC-overføring), `hio_quic_dcid` (oppsett for QUIC-målkoblings-ID-ar, delt mellom brukarlagsstakkar og eBPF-ruting ved omstart), `hio_h3` (HTTP/3 og QPACK), `hio_cert` (dynamisk sertifikatcaching på éin kjerne) og `hio_cert_trait` (kontrakt for lasting av sertifikatar).

8. Fasadeg: `hio_macro` (rein standardbibliotek-utgangskjerne, nullavhengigheits prosessmakro) og toppnivå statisk montasjefasade `hio` (pakk- og biblioteknamn er begge `hio`, indre justerings- og koblingssymbol er innslukne med `#[doc(hidden)]`).
9. Evalueringssuite: `hio_bench` (kross-runtime ytseingsreferanse) og `hio_bench_mem` (minnenedvising for idle tilkoplingar i isolert prosess).

RPC-kjernen, einhetskokiear og uttrekkjarar for kontrollteikn er splitta ut i det eigne arkivet [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`). Kjøretida for nettlesarar ligg i `@i18n.site/icode`. Når ein byggjar begge arkiva frå kjeldekode, må `hix` sjekkast ut i ei mappe på same nivå som dette arkivet (`../hix`). Dersom ein berre nyttar publiserte crate, legg ein til denne kjøretida som avhengnad med versjonsangivelse utan å sjekke ut kjeldekoden.

## Bruk og grensesnitt

Sjå oppgåvesplitting og arkitekturutvikling i [issue](https://atomgit.com/anydb/hio/tree/main/issue). Fasadepakkens pakkenamn er `hio`, biblioteksnamnet er `hio`.

Grensesnittet aktiverer som standard `macro`, `epoll` og `uring`; éinkjerne-eksempelen nedanfor krev at ein slår på funksjonen `req` (som implisitt tek med `tcp`, `dns`, `tls`, `fs` og fullstendig komprimering med `zstd`/`br`/`gzip`). Fleirkjerne-eksempelen krev at ein slår på `tcp`.

Når `srv` eller `req` er aktivert, kjeder grensesnittet som standard saman tre komprimeringsalgoritmar; for å halde berre éin algoritme kan ein bruke skivene `compress-zstd`, `compress-br` eller `compress-gzip`. Treng ein berre avtaling og kontrakt (utan å kople inn nokon kode-/avkodar), nyttar ein `compress`.

Grensesnittet gjev òg tilgang til den generelle slotstabellen `hio::slab`, syntaks og kode-/avkoding for linjeformatet `hio::http`, kontrakten for innhaldskoding `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` og konfigurasjonar for kvar algoritme) og den deterministiske testbackenden `hio::mock`. Protokollimplementasjonar og testar kan nyttast direkte utan å kople seg direkte til lågare pakkar.

Minimalt enkeltkjernedøme for kjøring:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Opprett klient og send HTTPS-etterspurnad, les heile responslegemet
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Praktiske grensesnitt

Fasaden `hio::tcp` har fått nye handige funksjonar baserte på den gjeldande kjernen, som fjernar behovet for manuell oppretting av `NetCore`:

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

- `listen` / `listen_reused`: Binder lytteadresse i den gjeldande kjørnetidskjernen, der sistnemnde opnar adressegjenbruk.
- `connect`: Koplar til ein numerisk adresse.
- `connect_host` (krev `dns`-egenkap): IP-literal tilkopplar direkte; domenenamn blir oppløyste med skiftevis A/AAAA og kvar adresse får forskyve konkurranse, ein dårleg adressefamilie eller daud adresse kostar berre ein liten brøkdel av ein RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: Hentar trådbunden løyser for gjeldande kjerne.

Praktiske grensesnitt for buffer og filar:

- `hio::buf::ReadRentExt::append(buf)`: Les direkte inn i gjenvæande kapasitet i `Vec` og utvidar lengda; gir `Ok(0)` når gjenvæande kapasitet er null, utan mellomallokering.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: Posisjonsskriving endra til delt mottakar; backenden sender med eksplicit forskyning, slik at skriving til fleire ikkje-overlappande intervall kan vere i gang samstundes.

Symmetrisk fleirkjernelyttedøme (null tverrkjekerøskostnad):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Binde og gjenbruke lytteadresse
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Motta i forvalta vindauge og skriv deretter uendra attende (write zero-copy adaptivt etter laststorleik)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
