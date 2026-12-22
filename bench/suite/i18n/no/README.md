# hio_bench

Benchmark-pakke for hio-komponenter på tvers av kjøretidssystemer. Alle benchmarkgruppene `buf`, `slab`, `queue`, `spawn` (inkludert kjerneoverskridende rutenettsoppvekking og blokkerende avlasting), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns`, `mock` er integrert med hio og sammenlignes med konkurrenter på samme maskin.

Hver målmaskin kjører innfødt på ekte maskinvare, uten heterogene emulatore: vertser med kompileringsmulighet kompilerer og kjører lokalt, rene kjøreutstyr med `build: false` (f.eks. `6t`) krysskompileres av byggeren spesifisert i `build.js`, og artefaktene distribueres til den fysiske maskinen for innfødt eksekvering. Resultater hentes inn som JSON per vert, deterministiske fingeravtrykk valideres ved merging, og rendres til ytelsesavsnittet i dokumentasjonen.

${ ./bench/overview.md }

## Rettferdighet og metadata

Hver resultatlinje har `meta`: versjon av implementeringsbiblioteket, kompileringsfunksjoner, antall kjørnett-tråder, underliggende hendelsesreaktør (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), om direkte I/O, om SIMD, hoppegrunn og `hio` kjørnettets faktisk gjeldende maskinvareprofil-sammendrag `meta.profile`.

Dersom Linux-kjernen ikke støtter `io_uring` (f.eks. `6t` med Linux 4.9), kjører alle `hio`-scenarier via automatisk `epoll`-fallback; `compio` og `monoio` hoppes over på denne maskinen, noe som ikke påvirker Linux-fingeravtrykket. Hoppede linjer maske seg ikke som 0; den opprinnelige JSON-innholder `meta.skip_reason`; detaljtavlene lister kun faktisk målte linjer, og hoppede linjer inngår ikke i sammenlignet. Feil som først avdekkes ved kjørering tap bare én linje: dersom et testtilfelle kaster feil i måletråden (f.eks. kjernen nekter en sokkel), fanger benchmark-rammen panikken, registrerer hele linjen som hoppet med årsak, og de øvrige linjene fortsetter å måles – innsamling over flere vertser gjøres ikke ugyldig av ett miljøproblem.

Direkte I/O-linjer tester målmappe under registreringsfasen: mappen spesifisert av `HIO_BENCH_DIRECT_DIR` har absolutt prioritet og eksklusiv tilgang; om ikke satt, sondes systemets midlertidige mappe, `/var/tmp` og gjeldende mappe i den rekkefølgen; dersom noen av `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) feiler, hoppes det over – det foregår aldri en stille fallback til sidecache som likevel markeres `direct = true`. `compio` på Linux har `reactor`-feltet satt til `io_uring`.

`meta.profile` registrerer de faktisk aktive verdiene rapportert av `Runtime::profile()` og `Runtime::cap()`; `preset` registrerer den etterspurte profilen separat. Feltene omfatter `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` og `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` og `poll_us`, `net_busy_poll_us`, `napi`, samt evnebit `cap_sqpoll` / `cap_iopoll` / `cap_napi`. Kjernes avvisning eller nedgradering av `SqPoll` / `IoPoll` / NAPI vises som nedgradert `interrupt` med `napi = false` – den etterspurte verdien skrives aldri som faktisk.

Innenfor en enkeltmaskin beregnes ytelsesforbedring først innenfor grupper der `direct`, trådantall, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, evnemasker, `sq_cap` og `max_blocking` alle er identiske; det er forbudt å blande direkte I/O og sidecache, enkelttråd og flertråd, eller linjer med ulik maskinvareprofil i samme gjennomsnitt.

Tverrvertssammenlignet grupperes på nytt ved vert-uavhengige intensnøkkeler (scenario, `direct`, trådantall, `preset`, polling-strategi, NAPI og evnemasker); `page_byte`, `sq_cap` og `max_blocking` gjelder kun i den lokale rettferdighetsnøkkelen; derfor kan også ulik sides størrelse eller ringdybde på ulike vertser samles til én geometrisk middelverdi uten å bli delt opp i uforbindelige grupper. Konkurrentlinjer uten `profile` arver gruppertilordningen fra default-`hio`-linjen i samme scenario, slik at kontrollgruppen forblir gyldig; historiske cache helt uten `meta` sorteres i egen gruppe for eldre data og blandes aldri med målte profiler. `reqwest` og `hyper` står som separate linjer og slås ikke sammen til ett høyt/lavt klientnivå. Den opprinnelige detaljen beholdes med alle linjer og metadata for betinget oppgjør.

### Maskinvareprofiler og NAPI-kontroll

`net/tcp_echo_64b` har, i tillegg til standard `hio`-raden, registrert tre eksplicitte profil-sammenligninger og én NAPI-sammenligning, alle med uavhengige implementeringssuffiks, slik at eksisterende standardrad-ID og radsemantikk er uendret, og de inngår ikke i standardgjennomsnittet:

- `hio-latency`: `.preset(ProfilePreset::Latency)`, forkorter trinnene i tidsrullet og strammer inn budsjettet for pågående operasjoner; presettet utleder ikke pollingsmodus.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, dypere ringlepthet og økt in-flight-budsjett.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, redusert ringlepthet og blokkeringspulktak.
- `hio-napi`: leser det detekterte kjørnettets maskinvareprofil, setter `napi = true` og angir sokkel busy-poll-budget; driveren registrerer NAPI ved faktisk bygd. Måles kun på Linux og når kjernen godtar registreringen (`Runtime::profile().napi` er sann); ellers registreres årsaken i `meta.skip_reason` for linjen, og den inngår ikke i detaljtavlen.

Ovenstående sammenligningsrader vises parallelt med standard `hio`-raden i detaljtabellen; oversiktens geometriske gjennomsnitt teller kun standardrader i samme gruppe som konkurrentene; profil- og NAPI-rader blandes ikke inn i standardgjennomsnittet.

Oversikten gir først det geometriske gjennomsnittets akselerasjonsforhold for alle sammenlignbare scenarier og kategorier, deretter oppgir den raskeste hio-implementeringen, beste konkurrenten og begge parters medianforsinkelse pr. scenarie. Resultater fra kun én vertsmaskin markeres direkte med den testede maskinen og fremstilles ikke som tverthost-aggregat.

NAPI er av som standard, og eksplisitte profiler påvirker kun kontrolllinjene; default `RuntimeBuilder::new()` bruker fortsatt `Balanced`-profilen. Nye kontrolllinjer endrer registerets fingeravtrykk; ved merging av resultater må en full omkjøring med samme bygg utføres på alle vertser.

## Scenarioer

- `buf`: allokering/fritak (64B–1MB fire nivåer), håndteringsklining, intervalsvisning, skrivefylling. `hio_buf` sammenlignes med `Vec` og `bytes`. Allokering, pullopphenting, intervalsvisning og `bytes`/`hio_buf` håndteringsklining flytter ikke byte, rapporterer kun operasjoner per sekund; kun `Vec` sin helblokkkopiering og skrivefylling rapporterer bytehastighet.
- `slab`: slot registrert/avregistrering og varmt nøkkeloppsett. `hio_slab` sin tette `Slab` sammenlignes med `slab` uten generasjonssjekk; generasjonsbasert `GenSlab` og sidebasert `PagedSlab` sammenlignes også med `slotmap` med lik generasjonssjekk, slik at beskyttelseslagets egen overhead og den kostnaden konkurrenter betaler for generasjonssikkerhet er hver for seg synlig.
- `queue`: enkelttrådet round-trip, tverrkjerne enkeltprodusent-enkeltkonsument og fireprodusent-firekonsument fanout. `SpscRing`, `MpmcRing` og `OneSpsc` med kapasitet 1024 sammenlignes mot `crossbeam-queue`s `ArrayQueue`; enkeltprodusent-enkeltkonsument-ringen har også `rtrb` som kontroll; ubegrensede segmenterte `SpscSeg` og `MpmcSeg` sammenlignes mot `SegQueue`. Tverrkjerne-scenarier bruker 65 536 meldinger per batch, med fast batch-tid; den enkelte tid og peldiasjon i tabellen er batchens tid, og gjennomstrømningen er omregnet til meldinger per sekund. Tverrkjerne-batcher leverer kun oppdrag til den etablerte arbeidspoolen og bygger ikke opp tråder på nytt.
- `spawn`: opprettelse og sammenslåing av tomme oppgaver, yield round-trip, batch-generering av 64 oppgaver, tverrkjerne-mesh fjernåkvakning, enkelt og 64 samlet blockerende avlastning. `hio_exec` sammenlignes med `tokio` (enkelttrådet og flertrådet), `smol`, `compio`; på Linux også `monoio`. `spawn/remote_wake` leveres roterende mellom fire etablerte segmenter av `hio_mesh::Sharded`; `spawn/blocking_round` og `spawn/blocking_batch64` sammenligner `hio_exec::spawn_blocking` mot `tokio::task::spawn_blocking`, begge sider beholder kjørnettets default-blokkerende pool-bredde (hio default øvre grense 16, tokio default 512). Flertrådets `tokio`-linje bruker `tokio::spawn` til å faktisk levere batch-oppdrag til work-stealing-arbeidstråder, i stedet for å spinn i `LocalSet`.
- `timer`: kansellering etter sleep-installasjon, batch-utløp for tusenvis samtidige sleeps, hurtigsti for timeout på allerede klare forespørsler. Virtuelle klokkescenarier (`timer/fire_batch_virtual`, hio og tokio med pausert tid) og ekte wall-clock-scenarier (`timer/fire_batch`, øvrige kjørnett) bruker ulike scenarie-ID-er; rapporten legger aldri de to klokkene i samme sammenligning. Hvert scenaries `Work::Op` batch-teller (batch × konkurrensgrad) er konsistent over alle kjørnett.
- `sync`: ustridtig gjensidig utelukkelsessperring, lese/skrive-låses delte leser og eksklusiv skriving, semaforer, oneshot, begrenset mpsc, varsling ping-pong. `hio_sync` og `tokio::sync` each på each kjøringsmiljø med like-stack-sammenligning.
- `signal`: hver runde sender ett signal til seg selv og venter på levering, måler kjernelevering pluss kjøringsmiljø-oppvåkningsvei. `hio_signal` bruker `SIGUSR1`, `tokio::signal` bruker `SIGUSR2`; begge to behandlingsfunksjoner kan eksistere i samme prosess; kun Unix registrerer dette scenariet.
- `chan`: blockerende fullmatrise og samlestakks async-matrise.
  - Blockerende matrise: kapasitet 1, begrenset 100, ubegrenset, dekkende `spsc`, `mpsc` (1/2/4/8/16 produsenter) og `mpmc` (2/4/8/16 symmetrisk fanout), i tillegg `select` (rondine/rådig/biasert), vektet multiplex (`multiplex`) og ventegruppe og async `oneshot`.
  - Konkurrenter: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; `hio_chan` er fullt integrert. Produsenter/konsumenter i blockerende batcher bor i en prosessnivåets arbeidspool, og batchen leverer kun oppgaver.
  - Async-matrise `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, i tillegg park-linjer med kapasitet 1: `rt_spsc_park`, `rt_mpsc4_park` og tvungent asymmetriske kontrolllinjer `rt_spsc_park_asym`, `rt_mpsc4_park_asym` (implementasjonsnavn `hio-chan-asym`), samt tvungent SC-kontroll for gjennomstrømningslinjene `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc` (implementasjonsnavn `hio-chan-sc`).
  - Sidevalgeregler: Når kapasiteten er `<= 256`, bruker `bounded_async` som standard symmetrisk SC, mens standlinjens `_asym`-jfr. tvinger den motsatte siden. `./tool/benchGuard.js` bruker medianforholdet mellom to grupper som regresjonsterskel. `rt_select4_typed_rr` og `rt_select4_rr` bruker samme protokoll og parametre; eneste endring er at velgeren byttes ut med `TypedSelect` (en type-identisk typehylle for `Select`) for å bekrefte at typehyllen ikke medfører ekstra overhead. `rt_*_local_b100` bruker `!Send`-lokale endepunkter, registrert kun i singletråd `HioCore`.
  - Konkurrentkriterier: `hio_chan` async-endepunkter kjører på `hio_exec`, `select` bruker `SelectMode::Rr`, `multiplex` bruker `Multiplex` med fire uavhengige ringer, `oneshot` bruker den native implementasjonen; `tokio` spsc/mpsc bruker `tokio::sync::mpsc`, `rt_select4_rr` og `rt_multiplex4` er begge `tokio::select!` med roterende startpunkt over fire uavhengige kanaler (kanselleringssikkert, ingen tapte meldinger), `rt_oneshot` bruker `tokio::sync::oneshot`, `rt_mpmc4_b100` hoppes over fordi mpsc-mottaker ikke er klonbar; `async-channel`, `kanal` og `crossfire` mangler native 4-veis async select/multiplex, deres tilsvarende linjer bruker en ekte suspendert, rettferdig `select`, `rt_oneshot` drives av en uavhengig sendeoppgave som suspenderer mottakeren, `async-channel`/`kanal` oneshot simulerer enkeltlevering med `bounded(1)`.
- `net`: loopback TCP, UDP og Unix-domain-scenarier.
  - Scenarier: 64B echo, 64 samtidige tilkoblinger echo, 4KiB firelags-proxy, 64KiB pipelinestrøm, tilkoblingshastighet, UDP ping-pong, 64 pakker UDP batch, `net/udp_managed_64` (sammenligning av administrert pool-basert mottak og klassisk kaller-buffert mottak på samme loopback-tjeneste), Unix-domain echo og firekjerners echo-mesh.
  - Konkurrenter: `std::net`, `tokio`, `smol`, `compio` (Linux også `monoio`) og `hio_tcp`/`hio_udp`/`hio_uds`.
  - Enkelttrådet modell: enkelt tilkobling echo, firelags-proxy, UDP ping-pong, 64 pakker UDP batch, tilkoblingshastighet (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) samt to pipelinestrømmer (`net/tcp_pipe_64k`, `net/uds_echo_64k`) der klient- og tjenesteoppgaver deler samme kjørnett-tråd, i samsvar med `tokio`/`smol`/`compio` motpartmodell, for å unngå å telle tverrtrådsåkvakningsfordeling i overføringskostnaden. `net/udp_batch_64` hio-linje bruker kun 1 tråd, begge ender bruker ikke-blokkerende batch-mottak med yield fremdrift, uten å gå inn i driver-park.
  - To-trådsmodell: For 64-tilkoblingers ekko (`net/tcp_echo_multi_64`) og de to rader med administrert/klassisk i `net/udp_managed_64` beholdes uavhengige servertråder. hio bruker 2 tråder i den førstnevnte (1 klienttråd + 1 servertråd), mens `std`-raden benytter en permanent arbeidskjø. Ved første testgjennomkjøring opprettes tråder i samsvar med antallet samtidige oppgaver, og disse gjenbrukes i påfølgende runder. Bare den asynkrone modellen på én kjerne måles; resultatene blandes ikke med modeller med samme antall kjerner.
  - Implementasjonsstruktur: `bench/suite/src/case/net/scene.rs` bruker `NetRt`-adaptertraiten slik at hver scenekropp skrives bare én gang. `tokio`, `smol`, `std` og `compio` (med `monoio` som tillegg på Linux) implementerer hver for seg bare typer samt mottaks- og sendeadaptorer. hio holder en egen implementasjon på grunn av de dedikerte trådene og rutenettet, og gjenbruker bare konstanter og registeret.
  - Livssyklus: I stabile scenarier opprettes bare en kjøretidshåndtering ved registrering, uten å åpne sokketer eller opprette tråder. Etter at forbindelsen er opprettet ved første `prep`, gjenbrukes den i påfølgende runder. Ved destruksjon lukkes forbindelsen og arbeidstrådene frigjøres.
  - Protokolldetaljer: hio-tilkoblinger gjenbrukes mellom batcher, alle TCP-sockets har `TCP_NODELAY` påslått, full `write_all`, EOF avdekkes med `got == 0` og ryddes/avsluttes.
- `fs`: 64MiB sekvensielt lesing (1MiB blokker), 4KiB tilfeldig lesing (varm sidecache), 64MiB sekvensielt skriving (1MiB blokker), bryterfil, 4×4KiB batch vektor-skriving, i tillegg hio-sidens 4KiB Direct tilfeldig lesing, 4KiB Direct tilfeldig skriving og QD=16 høypostkue-dybde Direct lesing.
  - Konkurrenter: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` og `hio_fs` sammenlignes på samme maskin.
  - Buffer og opprydding: buffere forallokères utenfor tidsløkkelen og gjentas mellom batcher; skrivmål eksplicit `truncate`s. Midlertidige filer slettes av RAII-vakt: skrivmål frigis med tilfellet, felles datafiler slettes samlet ved rundeavslutning (inkl. panic-utvidelse). `1m` og `4k` i scenarionavnet refererer til blokkstørrelse; sekvensiell lesing og sekvensiell skriving flytter hver 64MiB.
- `req`: HTTP/1.1 og HTTPS lang-tilkobling gjenbruk, 16 samtidige forespørsler og 64KiB responsbody.
  - Klient: `hio::req`, høynivå async `reqwest` (`resp.bytes().await`) og lavnivå `hyper 1.x`; tjenesten kjører etablert utenfor tidsmåle-batch, async-klient faller ikke tilbake til blockerende grensesnitt.
  - Rettferdighet: `hyper` har to rader – tokio med én tråd (`hyper-ct`) og flertrådet med 4 worker-er (`hyper-mt`) – og bruker samme loopback-server, samme gjenbruk av HTTP/1.1-tilkoblinger, samt samme TLS-leverandør (rustls + Graviola) som `hio`/`reqwest`, med sesjonstiketter deaktivert. `reqwest` og `hyper` merkes separat og slås ikke sammen. Rapporten angir veggtid per forespørsel (`ns_med`) og antall forespørsler per sekund; for store responskropper angis gjennomstrømning i byte.
- `tls`: TLS 1.3 fullt håndtrykk (`tls/handshake_full`), sesjonsgjenopptak håndtrykk (`tls/handshake_resume`), 4KiB echo, 16MiB en-retningstrøm. `hio_tls` kjører på `hio_tcp` og sammenlignes med `tokio-rustls`; tjenesten bruker uavhengig tråd og kjørnett, fullt håndtrykk-gruppen deaktiverer sesjonstiketter, gjenopptaksgruppen utsteder tiketter fra tjenesten og klienten gjenbruker samme sesjonslagring; echo og en-retningstrøm gjenbruker varme tilkoblinger etablert i første batch tvers gjennom batcher, kun overføring tidsmåles, håndtrykk blandes ikke inn i hver sampling. Alle sokkler aktiverer `TCP_NODELAY`.
- `dns`: statisk oppslag treff, loopback UDP full-kjede forespørsel, 64 samtidige like-navn forespørsler og rene kodek mikrobenchmark. `hio_dns` sammenlignes med en minimalistisk `tokio`-baseline: treff-scenario bruker naken hash-tabell som nedre grense, forespørsel-scenario slår av cache, kun koding, send/mottak og dekoding reell kostnad måles; `dns/singleflight_64` validerer at hio slår sammen 64 ventende til en inngående forespørsel, mens tokio-baseline sender 64 datagram. `dns/codec_encode_query` og `dns/codec_decode_reply_a4` bruker samme navn og samme pakke med fire A-oppføringer, sammenligner `hio_dns` stakk-basert kodek mot `hickory-proto` 0.26. `hickory-resolver` ville introdusere et helt annet async DNS-stakk med andre cache/transport/singleflight-defaultverdier, og er derfor fortsatt ikke integrert.
- `mock`: `hio_mock` fullkjede ekko-regresjon og kaos overhead-multiplikator, ingen konkurrenter.

## Tilslutning til benchmark

trait er integrasjonsgrensesnittet: synkron scenario implementerer `SyncCase`, async scenario skrives en gang på `Drive`-adapteren og instansieres over alle kjørnett, kanalbibliotek implementeres etter topologi som `ChanLib` (blockerendes), `MpmcLib` (flerkonsument) eller felles `RtLib` (async-endepunkter, blockerendes og `rt`-matrise deler samme flavour). Konkurrenter kuttes individuelt via `bench-bibnavn`-feature, `bench`-feature inkluderer alle; `monoio` kompiles kun under Linux `bench-monoio`-feature og inngår ikke i Darwin/Windows avhengighetsgraf.

Rask iterasjon på lokal maskin:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

Benchmark-binæret bruker `bench`-byggprofil: Cargo tvinger `panic = "unwind"` for bench-mål, mens `release`-profilen bruker `panic = "abort"`.

`--filter` filtrerer på scenarionavn, `--imp` filtrerer på implementasjonsnavn som delstreng, kan stables. Å kjøre én implementasjon alene er praktisk med `sample`, `perf` profilering. `--exact` endrer begge til fullstreng-likhet: noen scenarionavn er prefiks til naboscenarier (`chan/rt_spsc_b100` og dets tvungne SC-kontroll `chan/rt_spsc_b100_sc`), delstrengsfiltrering vil nødvendigvis velge begge to rader, og prosessnivå teller kan ikke splittes til rader, kun fullstrengs match kan velge én rad alene. `--sec` setter målantall sekunder per tidstakende sample, godtar kun verdier mellom 0.001 og 1, utenfor intervall gir direkte feilkode avsluttning uten stille avkuttning; når ingen målbare testtilfelle etter filtrering avsluttes også med ikke-null kode og foreslår å bruke bredere `--filter` på nytt.

Rapportfilen spesifisert av `--out` skrives om etter hver fullført test; ved at en enkelt test henger bevares de fullførte testene i filen og kan merge med kategoribaserte gjenkjøring; kun normal avslutning representerer en full runde, samleren bruker fortsatt exit-kode og registerfingeravtrykk for å vurdere om resultatet er brukbart.

Én-klikk-benchmerking og dokumentrendering (vertlisten finnes i den eksporterte matrisen i `~/.config/action/bench.js`; ved å kjøre `--local` alene kreves ikke denne konfigurasjonen):

```sh
./bench/suite/bench/bench.js                        # Alle vertene
./bench/suite/bench/bench.js --local                # Bare oppdater den lokale maskinen (bruker vertsnavn som standard)
./bench/suite/bench/bench.js --local c1             # Bare oppdater hurtigbufferen på den lokale maskinen med navnet c1 (eller --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # Bare kjør på nytt for de angitte vertene, og slå sammen med eksisterende hurtigbufferdata fra øvrige vertene
./bench/suite/bench/bench.js --local c1 --offline   # --offline kan kombineres med alle moduser; hopper over S3-opplastning og beholder eksisterende SVG-lenker
./bench/suite/bench/bench.js --render --offline     # Bare render om diagrammer og dokumentasjon basert på hurtigbufferen
```

Hver vert kjører uavhengig: en feil på en vert påvirker ikke de øvrige, og en feilet vert vil ikke overskrive den gjeldende rapporten med gamle resultater. Lokale oppdateringer (`--local` / `--host`) bevarer som standard eksisterende cache for de øvrige vertser og slår sammen til en samlet oversikt etter at renderingen er fullført. Linux-vertser bruker som standard native `glibc` (`unknown-linux-gnu`) for kompilering og kjøring av benchmark, for å unngå at `musl`-tildeleren påvirker gjennomputtdata. Hvis det finnes feilte vertser, lister skriptet feilårsakene etter at renderingen er fullført og avslutter med ikke-null-avslutningskode.

## Prosessnivå bevis

`./tool/perfAudit.js` samler bevis som stasjonær median ikke svarer på, output fiksert til `target/perf/<run_id>/<host>/`, midlertidig mappe ryddes ved avsluttning eller signal:

```sh
./tool/perfAudit.js hyperfine   # kald start: net/tcp_conn_rate og fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` prioriterer å bruke `sync; echo 3 > /proc/sys/vm/drop_caches` som `--prepare`, og nedgraderes til lengre varmløp hvis kjernen avslår; `asm` bygger produktene fra `hio --bench audit_atomic` og bruker deretter `objdump` til å uttrekke maskinkoden for angitte symboler (mål kan endres med `--package`/`--bench`/`--example`); `mca` sender samme symbol til `llvm-mca` for å få ut flaskehallsrapporten; `strace` teller antallet systemkall som `epoll_wait`/`io_uring_enter`/`read`/`write` m.fl. `--runs` valideres som positivt heltall, `--warmup` valideres som ikke-negativt heltall, og `--symbol` må etter kommaseparert filtrering bevare minst ett symbol; bare subkommandoer som faktisk kjøres oppretter de respektive underkataloger for utdata. Verktøyet krever native kompilerings på lokal maskin; fjernverter har foreløpig ingen samlet rutingsløsning – man kan selv kjøre dette skriptet natively på målmaskinen via SSH (kjøringsinkapslinger som `tool/testRun.js` er foreløpig ikke integrert i `perfAudit.js`, og vil kobles til senere).

## Last-uavhengig per enhet arbeid

`./tool/insBench.js` bruker `perf stat` til å telle hvor mye arbeid én scenarie gjør, ikke hvor lang tid den tar: naboprosesser, turbo-boost og freksetak vil drive `ns_med` med titalls prosentpoeng, mens instruksjonsantall forblir uendret. Så ved å vurdere «endrer virkelig mindre» brukes dette, ved å vurdere «hvordan lenge bruker venter» brukes `ns_med`.

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` dekker hele benchmark-prosessen: oppvarming, kalibrering og tidsmålte prøver kjører samme linje, så verktøyet rekonstruerer faktisk behandlede enheter ved hjelp av `hio_bench` sampling-struktur (`iter`, `lat_iter`, `retry_cnt`) og omregner til instruksjoner, sykluser, grener, grenfeil og L1 cache misses per melding (eller per byte, per operasjon). `--repeat` tar median og gir variasjonskoeffisient mellom gjentakelser; instruksjonsantallet har liten variasjon ved gjentatte mål under samme bygg, mens tverrsesjons systematisk avvik skyldes ulik kalibreringstrappens andel. `--base` alternerer baseline og gjeldende binær i hver runde, noe som er mer robust mot drift enn sekvensiell enkelt-runde.

`--check` kjører innebygd selvvalidering. Retning: `TypedSelect` er typehullet til `Select`, og instruksjonstallet per enhet for de to linjene bør ligge innenfor toleransen. Etter optimering av veklingsbanen for selektereren bør både instruksjons- og sykkeltalet senkes proporsjonalt, og i samme retning som endringen i `ns_med`.

Benchmark filtrering standard er delstrengsmatching, telling er prosessnivå, så kun én rad kan testes om gangen: ved å treffe flere rader bruker verktøyet automatisk `--exact` på nytt, rapporterer kun feil hvis fortsatt ingen treff, ikke gir utynnede feiltall. `perf_event_paranoid` for høyt gir også feilkode avsluttning, ikke stille returnerer 0.

## Metrikker

Hvert element kalibrerer antall iterasjoner til en partitt fyller prøvevinduet, deretter 15 prøvers tidsmåling, rapporterer median, median absolutt avvik, P05, P95, og P50 / P99 / P999 slumforsinkelse fra separat 128-ene operasjonsdeteksjon; når enkeltoperasjon er kortere enn plattformklokkegranularitet, deteksjon automatisk måler over en partitt med flere operasjoner og konverterer, partitt innlogges i `lat_iter`, unngår nanosekundsoperasjoner kvantiseres til 0. Fast partittscenarier (f.eks. hele-fil-scanning) kan ikke splittes til enkeltoperasjon, da bruker hele partittets øvre slum som erstatning og beholder felter komplette (`lat_iter` er 0). Tregshet utgis i `Work`-enheter: byte-rader gir båndbredde, meldingsrader gir msg/s, operasjonsrader fiktiver ikke bytehastighet. Når prøvens absolutte avvik overstiger medianen 10%, eller P95 overstiger medianen 1,5 ganger (tilfelle stans), maksimum to gjenprøver og velger gruppen med minst spredning, gjenprøves antall logges pr. rad, unngår delte maskiners midlertidig belastning forurenser aggregat. Når samme scenarie har registrert flere hio-implementeringer, aggregatet tar den raskeste og sammenligner med beste konkurrent. Framgang går til standardfeil, standardutdata holder ren JSON for samler lesing.

I tverrkjerneblokkerende kanal-scener ligger trådsnappingsrett hos operativsystemet; samme bygger kan stabile lande i to ulike vekslingsmoduser, og en-rundens median kan da variere med multiplum. Sub-2×-forskjeller bør ikke avgjøres fra en enkelt runde; gjenta innsamlingen eller øk `--sec` før sammenligning.

${ ./bench/detail.md }
