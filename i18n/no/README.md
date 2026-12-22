# hio

Plattformuavhengig asynkron kjøretid med én tråd per kjerne og lavt minnebruk, spesielt utformet for lagringsmotorer og nettverksoverføring over flere stier.

Hver utførelseskjerne kjører uavhengig sin egen private hendelsesløkke og minnepool, eliminerer atomiske operasjoner og låsekonflikter i den kritiske kodeveien, og returnerer automatisk ledig fysisk minne til operativsystemet når en topp med svært høy samtidighet har avtatt.

## Ytelsesvurdering

Nativ kompilerings på 11 fysiske maskiner, sammenlignet med `tokio`, `smol`, `compio`, `monoio` og ulike kanaler, køer og bytebuffer-biblioteker på samme maskin. Dekker Linux (x86_64, aarch64), macOS og Windows, med i alt 103 sammenlignbare scenerier. Den geometriske gjennomsnittsakselerasjonen for alle scenerier er ×1,4 (verdi over 1 betyr at hio er raskere):

| Plattform | Antall maskiner | Geometrisk gjennomsnittshastighetsfaktor |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Synkroniseringsprimitiver (×6,6), domenenavnoppløsning (×4,4), timer (×3,8), signaler (×3) og oppgaveavleding (×2,6) leder an. Kanaler, nettverk og forespørselsklienter har nådd benchmarknivået (×1), mens bare slottabellen (×0,7) fortsatt ligger etter. Forbedringstiltak er dokumentert i [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Se [evalueringrapporten](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md) for kategoriserte sammenstillinger, sammenligninger per scenario og detaljerte resultater per enhet.

## Kjernefunksjoner

- Enkjerne-scheduling: 56-byte biasert teller oppgavehode, 2 KB fast klar-ring med intrusivt overflytende lenkeliste, 4 KB bitmønster-basert hierarkisk tidshjul, enkjerne-resident minne under 64 KB, null atomære instrukser på varm bane.
- Elastisk gjeninnhenting av fysiske sider: En todelt bitkartbasert slottabell for 4 KB-mikrosider sammen med en `PagedGenSlab` med null-diskriminator og en monotont økende generasjonsundergrense hindrer feiltreff. En buferpool med fem sidetilpasningsnivåer frigir fysisk minne automatisk ved et glidende vannivå. Sammen med `idle`-modulen i `hio_tcp` bruker hver av 20 000 inaktive TCP-tilkoblinger på Linux bare 15 byte i heapen (311,2 KiB totalt heapminne; se [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) og [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem) for detaljer).
- Opprinnelige plattformuavhengige drivere: Linux bruker `io_uring` som standard på moderne kjerner (5.1+) med kjerneavlastning, og faller automatisk tilbake til `epoll` på eldre kjerner eller begrensede containere; kan spesifiseres via `RuntimeBuilder::backend` / `Backend` eller `HIO_LINUX_BACKEND`, og det faktiske backend slås opp via `Runtime::backend()`; macOS tilpasses big.LITTLE-tjenstesteg og hendelsesbytesvaringer; Windows integrerer nullbytes keepalive og trådløse inndata/utdata-ringer. Hver plattform pakkes uavhengig med isolert kompilering.
- Plattformadaptiv justering: Ved komprimering detekteres lav strømforsyning, cgroup-CPU-kvote og NUMA-lokale noder, og systemet bytter automatisk til avbruddsbasert venting, unngår kjernepollingstråder og allokerer ringebuffer på lokale noder; blokkerende tråder nedgraderes per plattform (macOS bakgrunnstjenstesteg, Windows EcoQoS, Linux begrenset til energieffektiv kjernesett), og kan overskrives med `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- Ortogonale kapasitetssegmentering: Nettverksgrunnlaget, strømoverføring, datagrammer, lokale domenesokkeler, fillesing og -skriving, domenenavnoppløsning, kryptert overføring, innholdskomprimering og hypertextforespørsler er frikoblet fra hverandre. Funksjonene aktiveres etter behov, og deaktiverte moduler medfører null kompileringsoverhead.
- Rent eierskapslån: Hele stakken er basert på en nullkopieringsmodell med eierskapslån og forvaltede vinduer, krypterte strømmer bruker kryptering og dekryptering på stedet uten dobbeltbufring og støtter kjerneavlasting, og forespørselsmotoren bruker inline-nettstednøkler og ordbreddebasert vektorskanning.

## Lagdelt pakkestruktur

Arbeidsområdet er inndelt i lag etter avhengighetsretning: kontrakter, fundament, POSIX-basis, backend, planlegging, domene og protokoll, applikasjoner og grensesnitt. I tillegg finnes en evalueringssamling på tvers av kjøremiljøer. Hvert lag avhenger bare av laget under seg, og medlemmene kan publiseres uavhengig.

1. Kontraktlag: `hio_trait` (buffertolkningsprotokoll, hardwaretopologi, tverrkjernevakking og ortogonale driver-egenskaper).
2. Basislage: `hio_slab` (invaderende lenkelister og mikroside-slottstabeller), `hio_buf` (råpekertolking, ikke-atomære skivebufferer, femtrinnspumpe og generiske strømkompositorer), `hio_queue` (tverrprosess låsfrie delte minneringer, sekvenslås-slottstabeller og adresseventingsynkronisering).
3. POSIX-grunnlagslag: `hio_posix` (delte POSIX-omslag for Linux- og macOS-backendene), `hio_linux_sys` (delte systemprimitiver for de to Linux-hendelseløkkene), `hio_fsblock` (blokkerende filmotor, genererer videresending av filledriver via `fs_driver_impl!`), `hio_reactor` (delte readiness-motor for begge POSIX-hendelseløkkene, genererer videresending av sokkeldriver via `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` og `uds_driver_impl!`).
4. Backend-lag: `hio_uring` (nullomslag, direkte tilkobling til `io_uring`-ringer; multi-shot-ventere deler `multishot`-tilstandsmaskin), `hio_linux` (automatisk tilpasning mellom `io_uring` og `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, rent minnebasert deterministisk kaos-testbackend `hio_mock` og bar-metasjare-backend `hio_bare`. Sokkel- og filledriverne for `hio_epoll` og `hio_mac` genereres av makroer i grunnlagslaget; det beholdes kun hendelseløkken, offentlige håndtak og plattforms-syscalls.
5. Planleggingslag: `hio_exec` (enkeltkjernehendelsessyklus og seint initiert blokkerende pulje), `hio_sync` (stakk-inlinjet null-hedgeallokering synkroniseringsprimitiver), `hio_mesh` (etter behov seint allokerende tverrkjernetunnelnett), `hio_chan` (blokkerende og asynkron låsfrie kanaler).
6. Domene- og protokolllag: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` og `hio_req`, i tillegg til `hio_http_base` som deles mellom klienter og servere (feltgrammatikk, Huffman-koding og prefiksinterner felles for HTTP/1.1, HTTP/2 og HTTP/3), `hio_compress` (RFC 9110-avstemning av `Accept-Encoding`, avkodings- og kodingskontrakter uten `dyn` samt implementasjoner for Zstandard/Brotli/gzip), `hio_h2` (HPACK, rammekoding og -avkoding i henhold til RFC 9113 samt kjerneavhengig kringkasting) og `hio_http1` (SIMD-basert skanning av kontrollbyteer, token-tabell for RFC 9110, oppdeling av feltlinjer, forhåndslesingsvindu og chunked-avkoding).
7. Applikasjonslaget: `hio_srv` (server for HTTP/1.1, HTTP/2 og HTTP/3), `hio_srv_mw` (generisk HTTP-mellomvare: pålitelige klient-IP-er, CORS, begrensning av forespørselsinnholdets størrelse og forespørselsvarighet), `hio_restart` (avbruddsfri overføring av lytting og eBPF-avbøyning), `hio_quic` (QUIC-overføring), `hio_quic_dcid` (oppsett for QUICs måltilkoblings-ID, delt mellom brukermodusstakker og eBPF-omstartsruting), `hio_h3` (HTTP/3 og QPACK), `hio_cert` (dynamisk sertifikatcaching i én kjerne) og `hio_cert_trait` (kontrakt for sertifikatinnlasting).

8. Grensesnittlaget: `hio_macro` (prosedyremakroer uten avhengigheter utenom standardbiblioteket) og det øverste statisk sammensatte grensesnittet `hio` (både pakke- og biblioteknavnet er `hio`; intern finjustering og koblingssymboler skjules med `#[doc(hidden)]`).
9. Evalueringspakken: `hio_bench` (ytelsesbenchmark på tvers av kjøretidsmiljøer) og `hio_bench_mem` (minnebevis for inaktive tilkoblinger i isolerte prosesser).

RPC-kjernen, enhets-Cookie- og CAPTCHA-ekstraktoren samt makroløs kodegenerator er flyttet til det separate depotet [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`). Nettleser-runtime ligger i `@i18n.site/icode`. Når begge depotene bygges fra kildekode, må `hix` sjekkes ut i en mappe på samme nivå som dette depotet (`../hix`). Hvis bare publiserte crate-er brukes, kobles runtimeen til som en versjonsavhengighet, og det er ikke nødvendig å sjekke ut kildekoden.

## Bruk og grensesnitt

Oppgavainndeling og arkitekturendringer – se [issue](https://atomgit.com/anydb/hio/tree/main/issue). Pakkenavnet for dørpakken er `hio`, og biblioteknavnet er `hio`.

Grensesnittet aktiverer som standard `macro`, `epoll` og `uring`. Eksemplene nedenfor for én kjerne krever at funksjonen `req` aktiveres (som implisitt inkluderer `tcp`, `dns`, `tls`, `fs` samt fullstendig komprimering med `zstd`/`br`/`gzip`). Eksempler for flere kjerner krever at `tcp` aktiveres.

Når `srv` eller `req` aktiveres, kobler grensesnittet som standard tre komprimeringsalgoritmer i serie. Hvis bare én algoritme skal beholdes, kan man bruke segmentene `compress-zstd`, `compress-br` eller `compress-gzip`. Hvis bare avstemning og kontrakter kreves (uten å koble til noen avkoder eller kodere), brukes `compress`.

Grensesnittet offentliggjør dessuten den generelle slottabellen `hio::slab`, linjeformatgrammatikken og -avkodingen i `hio::http`, kontrakten for innholdskoding i `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` og konfigurasjoner for hver algoritme) samt den deterministiske testbackenden `hio::mock`. Protokollimplementasjoner og tester kan gjenbrukes direkte uten å koble seg direkte til lavere nivåpakker.

Minimalistisk eksempel på kjøring med én kjerne:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Opprette klient og starte HTTPS-forespørsel, lese fullt responslegeme
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Praktiske grensesnitt

Fasaden `hio::tcp` har fått praktiske funksjoner som bygger på gjeldende kjerne, slik at du slipper å opprette `NetCore` manuelt:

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

- `listen` / `listen_reused`: Binder en lytteadresse i gjeldende kjøretidskjerne; sistnevnte aktiverer gjenbruk av adressen.
- `connect`: Kobler til en numerisk adresse.
- `connect_host` (krever funksjonaliteten `dns`): Direkte tilkobling til IP-adresse skrevet som en streng; domenenavn oppslås vekselvis som A- og AAAA-poster, og det kjøres konkurranser med tidsforskyvning mot hver adresse. Feilaktige adressefamilier eller døde adresser koster bare en brøkdel av én RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: Henter den trådspesifikke oppslåeren for den aktuelle kjernen.

Praktiske grensesnitt for buffringer og filer:

- `hio::buf::ReadRentExt::append(buf)`: Leser direkte inn i den ledige kapasiteten til en `Vec` og utvider lengden; returnerer `Ok(0)` når ledig kapasitet er null, uten mellomliggende allokeringer.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: Posisjonert skriving bruker nå en delt mottaker; backend-en sender operasjonene til utføring med eksplisitt forskyvning, og skriving til flere ikke-overlappende områder kan være underveis samtidig.

Eksempel på symmetrisk lytting på flere kjerner (uten køoverhead på tvers av kjerner):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Binde og gjenbruke lytteadresse
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Motta data i et administrert vindu, og skriv deretter tilbake uendret (`write` tilpasser nullkopiering etter nyttelastens størrelse)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
