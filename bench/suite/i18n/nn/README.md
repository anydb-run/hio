# hio_bench

Benchmarkpakke for hio-komponentar på tvers av køyretidssystem. Alle benchmarkgruppene `buf`, `slab`, `queue`, `spawn` (med kjerneoverskridande rutemønsteroppvakning og blokkerande avlasting), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns` og `mock` er integrerte med hio og samanlikna med konkurrentar på same maskin.

Kvar målmaskin køyrer natively på ekte hardware utan bruk av hetrogene simulator: maskinar med kompileringsdyktigg kompiler og køyrar lokalt, reine køyremaskinar med `build: false` (t.d. `6t`) krysskompilerast av byggemaskinen spesifisert i `build.js`, og produkta blir distribuerte til fysiske maskinar før dei køyrast natively. Resultat samlast per maskin som JSON, deterministiske fingeravtrykk validerast ved samanslåing, og til slutt rindast som ytingskapittelet i dokumentet.

${ ./bench/overview.md }

## Rettferd og metadata

Kvar resultatlinje har `meta`: versjon av implementeringsbiblioteket, kompilerings-eigenskapar, tal på runtime-trådar, underliggjande hendingareaktor (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), om Direct I/O er på, om SIMD er på, huggingrsaksgrunn, og `meta.profile` som viser den faktisk gjeldande hardwareprofilen til `hio`-runtime.

Linux-maskinar utan kjerne-støtte for `io_uring` (t.d. `6t` med Linux 4.9): alle `hio`-scenarier køyrer med automatisk `epoll`-tilbakesving; `compio` og `monoio` hoppast over på denne maskinen og påverkar ikkje Linux-fingeravtrykket. Hoppa linjer maske ikkje som 0; opphavlege JSON inneheld `meta.skip_reason`; detaljtabellen listar berre faktisk målte linjer, og hoppa linjer deltek ikkje i oppsummeringa. Feil som først blir avdekt under køying koster berre éin linje: når ein testtilfall kastar ein feil i målingstråden (t.d. at kjernen nektar ein sokkel), fangar evalueringsramma denne panica, markerer heile linja som huggingre og skriv grunnen; øvrig linjer blir målte vidare, og flermaskin-samling blir ikkje gjelda pga. éin miljøfeil.

Direct I/O-linjer: mål av målmappa i registreringsfasen: katalogen spesifisert av `HIO_BENCH_DIRECT_DIR` har prioritet og er eksklusiv; er ikkje sett, så blir systemtemporære katalogar, `/var/tmp` og gjeldande katalog utforska i rekkefjelde; dersom `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) feilar, hoppast det over — aldri stille tilbakesving til sidebuffer med `direct = true` likevel. `compio` sitt `reactor`-felt på Linux blir notert som `io_uring`.

`meta.profile` registrerer faktisk gjeldande verdiar rapporterte av `Runtime::profile()` og `Runtime::cap()`, medan `preset` eigenskapsvis registrerer det etterspørde nivået. Felta inkluderer `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` og `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` og `poll_us`, `net_busy_poll_us`, `napi`, og kapasitetsbitar `cap_sqpoll` / `cap_iopoll` / `cap_napi`. Kjernen sine avviste eller nedgraderte `SqPoll` / `IoPoll` / NAPI dukkar opp som `interrupt` og `napi = false` etter fallback, ikkje som dei etterspurte verdiane sett fram som fakta.

Intra-maskin: først reknar ein ut akselerasjonsfaktor innanfor grupper der `direct`, trådatail, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, evnebitar, `sq_cap` og `max_blocking` alle er identiske. Det er forbyden å blande Direct I/O med sidebuffer, éin tråd med fleire trådar, eller linjer med ulike hardwareprofilar i same gjennomsnitt.

Mellom-masking-samanslåing brukar éin hensiktsnøkkel uavhengig av maskin (scenario, `direct`, trådatail, `preset`, pollingsstrategi, NAPI og evnebitar); `page_byte`, `sq_cap`, `max_blocking` gjeld berre i lokal rettferdighetsnøkkel; dermed kan ulike sidestørleikar eller ringleigdar på ulike maskinar samlast i éin geometrisk gjennomsnitt utan at dei blir brotne opp i uforbindande grupper. Konkurrentlinjer utan `profile` følgjer gruppa for same scenario som standard `hio`-linje, slik at samanlikningsgruppa framleis held; historiske cache utan `meta` i det heile blir sett i eige gammeldatagruppe og blanda ikkje med nokon faktisk målt profil. `reqwest` og `hyper` er kvar for seg i eigne linjer og blir ikkje samanslått som éin høg/nedre klient. Opphavlege detaljar med alle linjer og metadata blir bevarte for etterkroning ved vilkår.

### Hardvarenivå og NAPI-kontroll

`net/tcp_echo_64b` registrerar i tillegg til standard `hio`-linja, tre eksplisitte nivåkontrollar og éin NAPI-kontroll, alle med eigen implementeringssuffiks, slik at eksisterande standardlinje-ID og semantik endrar seg ikkje, og dei ikkje går inn i standardgjennomsnittet:

- `hio-latency`: `.preset(ProfilePreset::Latency)`, kortar tidsrullegraden og strammar inno in-flight budsjett; preseten deriver ikkje pollingsmodus.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, fordyppar ringdjupn og aukar in-flight budsjett.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, krymper ringdjupn og blokkerande pullettak.
- `hio-napi`: les runtime-profilen, set `napi = true` og gjev sokkel busy-poll-tiltaking, og driveren registrerer NAPI ved faktisk bygg. Måling berre når Linux og kjernen aksepterer registrering (når `Runtime::profile().napi` er sann); elles blir linja notert med `meta.skip_reason` og går ikkje inn i detaljtabellen.

Nemnde kontrolllinjer viser seg ved sidan av standard `hio`-linja i detaljtabellen; oversikta sine geometrisk gjennomsnitt tel berre standardlinjer i same gruppe som konkurranseløysingane — nivå- og NAPI-linjer vert ikkje blanda inn i standardgjennomsnittet.

Oversikta gjev først det geometriske gjennomsnitt akselerasjonsforhold for alle samanliknbare scenarier og kategoriar, og deretter listar kvar scenario sin raskaste hio-implementering, beste konkurranse og median-tid for begge. Resultata frå berre éin vertsmaskin markerar eksplisitt kva maskin det er målt på, utan å late det sjå ut som krytt-vertsmaskin-samling.

NAPI er av som standard, og eksplisitte profiler gjeld berre for samanlikningslinjer; standard `RuntimeBuilder::new()` følgje framleis `Balanced`-profilen. Ny samanlikningslinje endrar registernafingeravtrykk, og samanslåing krev at alle maskinar køyrer eit fullt nytt bygg med same bygge.

## Scenarier

- `buf`: allokering/frigjering (fire nivå 64B–1MB), handle-kloninger, intervjuvju, skrivefylling. `hio_buf` samanlikna med `Vec` og `bytes`. Allokering, poolhenting, intervjuvju og handle-kloninger i `bytes`/`hio_buf` flyttar ikkje byte — berre operasjonar per sekund blir rapporterte; berre `Vec` si heileboks-kopiering og skrivefylling rapporterer byterate.
- `slab`: slot-registrering/avregistrering og høgast-brukte-nøkkel-søk. `hio_slab` sin tette `Slab` samanlikna med `slab` utan generasjonssjekk; generasjonsbevisste `GenSlab` og sidebaserte `PagedSlab` samanlikna med `slotmap` som òg gjer generasjonssjekk — eiga verntlagskostnad og konkurranseprisen for generasjonsikkerheit blir begge synlege.
- `queue`: éin tråd tur-rett, kjerne-kross éin produsent éin forbrukar og fire produsentar fire forbrukarar spreidd. Kapasitet 1024 `SpscRing`, `MpmcRing`, `OneSpsc` samanlikna med `crossbeam-queue` si `ArrayQueue`, éin produsent éin forbrukar ring samanlikna med `rtrb`; ubundne segmenterte `SpscSeg`, `MpmcSeg` samanlikna med `SegQueue`. Kjerne-kross scenario har 65536 meldingar pr. batch, fast batch-mål, og enkeltforbruk og tilsenkvise latency i tabellen er for den batchen; gjennomsnitt er omrekna til meldingar per sekund. Kjerne-kross batch sender berre oppgåver til permanente arbeidspool, bygg ikkje om trådar.
- `spawn`: tom oppgåve-generering og samlingspunkt, sprett tur-rett, 64 oppgåve-batch-generering, kjerne-kross risted fjernvekk, éin og 64 parallelle blokkerande avlasting. `hio_exec` samanlikna med `tokio` (éin tråd og fleire trådar), `smol`, `compio`; Linux har også `monoio`; `spawn/remote_wake` køyrast av `hio_mesh::Sharded` som roterer sending mellom fire permanente snitt; `spawn/blocking_round` og `spawn/blocking_batch64` samanliknar `hio_exec::spawn_blocking` mot `tokio::task::spawn_blocking`, begge retener runtime-default blokkerande pool-brei (hio default overgang 16, tokio default 512). Flertråda `tokio`-linje kastar batch-oppgåver til work-stealing arbeidstrådar via `tokio::spawn`, i staden for å sprenne på `LocalSet`.
- `timer`: sova-oppsett-avbrot, tusen parallelle sova batch-utføring, timeout-snøgglei for allerei klare forspørsler. Virtuelle ur-scenar (`timer/fire_batch_virtual`, hio med pausa tid tokio) og ekte vegur-scenar (`timer/fire_batch`, andre runtimear) har ulike scenar-ID-ar, og rapporten set ikkje to ur i same samanlikning; kvart scenario sine `Work::Op` batch-teljingar (batch × parallellitet) er konstante i alle runtimear.
- `sync`: omstritt utelåsk, les/skriv-lås deltlesing og eksklusiv skriving, semafar, oneshot, begrensa mpsc, varsel ping-pong. `hio_sync` og `tokio::sync` samanlikna i same stakk med sine eigne runtimear.
- `signal`: kvar runde sender eit signal til seg sjølv og ventar på levering, måler kjernen sine leveransepluss runtime-vekking. `hio_signal` brukar `SIGUSR1`, `tokio::signal` brukar `SIGUSR2`; begge handterar kan koose i same prosess; scenarioet vert berre registrert på Unix.
- `chan`: blokkerande full matrise og sameddel asynkron matrise.
  - Blokkerande matrise: kapasitet 1, bunden 100, ubunden, dekkjer `spsc`, `mpsc` (1/2/4/8/16 produsentar) og `mpmc` (2/4/8/16 symmetrisk spreidd), også `select` (polling/slump/bias), vekta multimultiplex (`multiplex`), ventegruppe og asynkron `oneshot`.
  - Konkurrentar: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; `hio_chan` alle kopla. Blokkerande batch produsentar/forbrukarar er permanente prosjektnivå arbeidspool, batchen sender berre oppgåver.
  - Asynkron matrise `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, og kapasitet 1 park-linjer `rt_spsc_park`, `rt_mpsc4_park` og tvungen asymmetrisk samanlikningslinje `rt_spsc_park_asym`, `rt_mpsc4_park_asym` (implementeringsnamn `hio-chan-asym`); gjennomsnitt-linjer sin tvungen SC samanlikning `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc` (implementeringsnamn `hio-chan-sc`).
  - Sidevalreglar: Når kapasitet `<= 256`, går `bounded_async` som standard med symmetrisk SC; `_asym`-samanlikninga på parkeringslinja tvingar den andre sida; `./tool/benchGuard.js` brukar to mediane-forhold for å setje regresjonsterskelen. `rt_select4_typed_rr` og `rt_select4_rr` har same protokoll og parameter, og den einaste endringa er at selektoren er bytt ut med `TypedSelect` (eit type-skall av same type som `Select`), for å bekrefte at type-skallet ikkje gjev ekstra overhead; `rt_*_local_b100` brukar `!Send`-lokale endepunkt og er berre registrert på enkelttråda `HioCore`.
  - Konkurrent-metode: `hio_chan` asynkrone endepunkt køyrast på `hio_exec`, `select` bruker `SelectMode::Rr`, `multiplex` bruker fire uavhengige ring `Multiplex`, `oneshot` bruker nativ implementasjon; `tokio` spsc/mpsc bruker `tokio::sync::mpsc`, `rt_select4_rr` og `rt_multiplex4` er begge fire uavhengige kanaler med roterande startpunkt `tokio::select!` (avbrotssikkert, inga meldingstap), `rt_oneshot` bruker `tokio::sync::oneshot`, `rt_mpmc4_b100` hoppast over fordi mpsc mottaksende er ikkje klonbar; `async-channel`, `kanal` og `crossfire` har ingen native fire-veg asynkron select/multiplex, deira tilsvarende linjer brukar ekte hengande rettferd `select`, `rt_oneshot` drivast av uavhengig sendeoppgåve med mottaksende hengande, `async-channel`/`kanal` sin oneshot simulerast med `bounded(1)` for éin overgang.
- `net`: loopback TCP, UDP og Unix-domainscenar.
  - Scenar: 64B eko, 64-forbindjing-parallel eko, 4KiB fire-lags-proxy, 64KiB pipe-strøm, forbindjingsrate, UDP ping-pong, 64-pakke UDP batch, `net/udp_managed_64` (samme loopback-teneste med poola mottak og klassisk kallarside mottak-samanlikning), Unix-domains eko og fire-kjerne eko-rist.
  - Konkurrentar: `std::net`, `tokio`, `smol`, `compio` (Linux har også `monoio`) og `hio_tcp`/`hio_udp`/`hio_uds`.
  - Éin-tråds modell: éin-forbindjing eko, fire-lags-proxy, UDP ping-pong, 64-pakke UDP batch, forbindjingsrate (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) og to pipe-strøm (`net/tcp_pipe_64k`, `net/uds_echo_64k`) lar klient og tenaste oppgåver deile same runtime-tråd, konsistent med `tokio`/`smol`/`compio` motpart-modell, unngår å rekne kjerne-kross vekkscheduling latency inn i overføringskost. `net/udp_batch_64` si hio-linje brukar berre 1 tråd, begge endar bruker blokkfri batch-mottak med sprett for å framgå, entrer ikkje drivpark.
  - To-trådsmodell: Echo med 64 samband (`net/tcp_echo_multi_64`) og `net/udp_managed_64` har kvar sin eigen servertråd i dei to variantane (administrert/klassisk). Den førstnemnde hio-varianten nyttar to trådar (éin klient + éin server), medan `std`-varianten nyttar ein permanent arbeidspool. Ved første testoppstart blir trådar oppretta svarende til talet på samtidige oppgåver; deretter gjenbrukast dei på tvers av testrundene. Berre den asynkrone éinkjernemodellen blir målt; resultatet blir ikkje blanda med modellar som nyttar same talet på kjernar.
  - Implementasjonsstruktur: `bench/suite/src/case/net/scene.rs` nyttar `NetRt`-adaptertraiten til å skrive kvar scenariekropp berre éin gong. `tokio`, `smol`, `std` og `compio` (med `monoio` som tillegg på Linux) implementerer berre typar og sende-/mottaksadapterar. `hio` held ein eigen implementasjon på grunn av dei spesialiserte trådane og rutemønsteret, og gjenbrukar berre konstantar og registeret.
  - Livssyklus: Ved registrering av stabile scenarier blir det berre oppretta ein køyretidshandsam; ingen sokklar eller trådar opprettingstas. Etter at lenkja er oppretta ved første `prep`, gjenbrukast han på tvers av testrundene. Ved destruksjon blir sambanda lukka og arbeidstrådane teke tilbake.
  - Protokoldetaljar: hio-tilkoplingar gjenbrukast over partar, alle TCP-sockarar har `TCP_NODELAY` slått på, full `write_all`, EOF kontrollerast med `got == 0` og stenging ryddast.
- `fs`: 64MiB sekvensiell lesing (1MiB blok), 4KiB tilfeldig lesing (varm sidebuffer), 64MiB sekvensiell skriving (1MiB blok), open/steng fil, 4×4KiB batch vektor-skriving, pluss hio side 4KiB Direct tilfeldig lesing, 4KiB Direct tilfeldig skriving og QD=16 høg kø-leyd Direct lesing.
  - Konkurrentar: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` og `hio_fs` samanlikna på same maskin.
  - Buffer og rydding: buffr pre-allocert utanfor målsløyfa og gjenbrukt mellom batchar, skrivmål eksplicit `truncate`. Temporære filer sletta av RAII vakt: skrivmål frigjerd med tilfellet, delte datafil sletta ved heile runde-avgang (inkl. panic-utvikling). `1m`, `4k` i scenar-namn viser bloklengd; sekvensiell lesing og sekvensiell skriving flyttar kvar 64MiB.
- `req`: HTTP/1.1 og HTTPS lang-forbindjing gjenbruk, 16 parallelle forspørsler med 64KiB svarlegeme.
  - Klient: `hio::req`, høg-nivå asynkron `reqwest` (`resp.bytes().await`) og låg-nivå `hyper 1.x`; tenaste er permanent utanfor mål-batch, asynkrone klientar fell ikkje tilbake til blokkerande interface.
  - Rettferd: `hyper` har to rekkjar – tokio-eintreda (`hyper-ct`) og fleirtreda med 4 workerar (`hyper-mt`) – og deler same loopback-tenar, same gjenbruk av HTTP/1.1-tilkoplingar og same TLS-leverandør (rustls + Graviola) med `hio`/`reqwest`, med sesjonstikettar deaktiverte. `reqwest` og `hyper` blir merkte kvar for seg og ikkje slått saman. Rapporten viser veggtid per førespurnad (`ns_med`) og førespurnader per sekund; rekkjar med store svarbodyar blir statistisk vurderte etter bytegjennomstrøyming.
- `tls`: TLS 1.3 full hending (`tls/handshake_full`), sessjon-tilbakegang (`tls/handshake_resume`), 4KiB eko, 16MiB éin-rettningsstraum. `hio_tls` køyrast på `hio_tcp` samanlikna med `tokio-rustls`; tenaste bruker uavhengig tråd og runtime, full hending-gruppe deaktiverer sessjonstikkettar, tilbakegangsgruppens tenaste utgir tikkettar og klient gjenbrukar same sessjonslager; eko og éin-rettningsstraum etablerer forbindjing i første batch og gjenbrukar varma forbindjing mellom batchar, berre måler overføring, ikkje blandar hending med kvart uttak. Alle sokklar aktiverer `TCP_NODELAY`.
- `dns`: statisk opptreff, loopback UDP full-kjeðje spørring, 64 parallelle same-namn spørring og rein codec mikrobenchmark. `hio_dns` samanlikna med minimal `tokio` baseline: treffscenario bruker ren hashtabell som nedre grense, spørringscenario lukkar cache, måler berre ekte codec, send/mottak og dekoding kostnad; `dns/singleflight_64` validerer hio samlar 64 ventande til éin ondre spørring, tokio baseline sender 64 datagram. `dns/codec_encode_query` og `dns/codec_decode_reply_a4` bruker same namn og same fire A-opptreff-gram, samanliknar `hio_dns` stakke-basert codec mot `hickory-proto` 0.26. `hickory-resolver` ville innført éin togt cache/overføring/singleflight heilt anna asynkron DNS-stakk, er difor framleis ikkje kopla.
- `mock`: `hio_mock` fullkjedekko-regresjon og kaos-omkostningsfaktor, ingen konkurser.

## Benchmark-integrasjon

trait er koplingsflata: synkrone scenar implementer `SyncCase`, asynkrone scenar skrivast éin gong på `Drive` adapter og instansiert i alle runtimear, kanalsbibliotek implementerar `ChanLib` (blokkerande) per topologi, `MpmcLib` (fleir forbrukar) eller delte `RtLib` (asynkrone endepunkt, blokkerande og `rt` matrise delar same smak). Konkurrentar blir kuttet med eigne `bench-biblioteksnamn` feature, `bench` feature inneheld alle; `monoio` kompilar berre under Linux `bench-monoio` feature, går ikkje inn i Darwin/Windows avhengigheitograf.

Rask lokal iterasjon:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

Evalueringsbinærar bruker `bench` byggprofil: Cargo tvingar `panic = "unwind"` for bench-mål, medan `release` profil brukar `panic = "abort"`.

`--filter` gjer delstreksfiltrering etter scenarienamn, `--imp` etter implementeringsnavn; dei kan stikkast på kvarandre. Å køyre éin implementering isolert gjer det enklare å bruke saman med `sample`, `perf`-innsyn. `--exact` endrar begge til heilstrekkjamlikskap: nokre scenarienamn er prefiks til naboscenarier (`chan/rt_spsc_b100` og dess tvinga SC-kontroll `chan/rt_spsc_b100_sc`), delstreksfiltrering vel uunngåeleg begge linjene, medan prosessnivå telling ikkje kan splittast til linje — berre heilstrekkjamlikskap kan selektere éin linje. `--sec` set målsekund for éin timing-prøve, godtek berre verdiar mellom 0.001 og 1; utanfor intervallet gjev det direkte feil og exit, ingen stille avklipp; når inga testbar tilfel er att etter filtrering vert det òg avslutta med ikkje-null kode, og det anbefalast å prøve att med breiare `--filter`.

Rapportfil spesifisert av `--out` blir omskriven kvar gong éin tilfalle er fullført; når éin tilfalle hengar, fullførte tilfalle ver framleis i fila, kan samanslåast med kategoris-gjenkjøring; berre normal avgang representerer full runde, samlar sjølv om avgangskode og registernafingeravtrykk for å vurdere om resultatet er brukbart.

Einknapp-evaluering og dokumentrendring (vertslista finst i det eksporterte arrayet i `~/.config/action/bench.js`; ved éin enkeltkjøring med `--local` er denne konfigurasjonen ikkje nødvendig):

```sh
./bench/suite/bench/bench.js                        # Alle vertar
./bench/suite/bench/bench.js --local                # Oppdater berre lokal maskin (tek hostname som standard)
./bench/suite/bench/bench.js --local c1             # Oppdater berre lokal hurtigbuffer for maskina c1 (eller --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # Køyre berre dei oppgjevne vertane på nytt og slå saman med eksisterande hurtigbufferar frå andre vertar
./bench/suite/bench/bench.js --local c1 --offline   # --offline kan kombinerast med alle modusar; hoppar over S3-opplasting og held fast på eksisterande SVG-lenkjer
./bench/suite/bench/bench.js --render --offline     # Rendrar berre diagram og dokumentasjon på nytt ut frå hurtigbufferen
```

Kvar vert køyrar uavhengig: ein feil på éin vert påverkar ikkje dei andre, og ein vert med feil skryver ikkje over den gjeldande rapporten med gamle resultat; partielle oppdateringar (`--local` / `--host`) beheld som standard eksisterande cache frå andre vertar og slår saman samandraget etter at rendringa er ferdig. Linux-vertar brukar den native `glibc` (`unknown-linux-gnu`) som standard for kompilering og kjøring av evalueringane, for å unngå at `musl`-allokatoren påverkar gjennomstrømningsdata. Dersom det finst vertar med feil, listar skriptet feilårsaka etter at rendringa er ferdig og avslutar med ein avlutingskode som ikkje er null.

## Prosessnivå bevis

`./tool/perfAudit.js` samlar bevis som stabil median ikkje svarar på; utdata er festa til `target/perf/<run_id>/<host>/`, midlertidig katalog vert rydda ved avslutning eller signal:

```sh
./tool/perfAudit.js hyperfine   # kald start: net/tcp_conn_rate og fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` prioriterer `sync; echo 3 > /proc/sys/vm/drop_caches` som `--prepare`, når kjernen nektar, nedgraderer til lengre oppvarming; `asm` byggjer `hio --bench audit_atomic` produkt og extraherer spesifisert symbol sin maskinkode med `objdump` (kan endre mål med `--package`/`--bench`/`--example`); `mca` gir same symbol til `llvm-mca` for flaskehalstrabell; `strace` tel systemkall som `epoll_wait`/`io_uring_enter`/`read`/`write`. `--runs` validerer positiv heil, `--warmup` validerer negativ heil, `--symbol` kommasepara filtrering må halde minst éin symbol; berre faktisk kjørde underkommandoar lagar tilhøyrande utsubdir. Verktølet krev lokal native kompiler; fjernmaskinar har framleis ingen samla rute, kan sjølv køyre skriptet natively på målmaskin via SSH (`tool/testRun.js` og andre køyre-inkluderingar er framleis ikkje kopla til `perfAudit.js`, vil bli kopla seinare).

## Last-uavhengig arbeid per eining

`./tool/insBench.js` brukar `perf stat` til å telje kor mykje éin scenario gjer, i staden for å måle kor mykje tid det tok: naboprosessar, turbofrekvens og frekvensbegrensingar vil flytte `ns_med` med fleire tiar prosent, medan instruksjonstalet er uendra. Difor brukar ein dette når ein skal vurdere endra om endringa faktisk er sparsam, og `ns_med` når ein skal vurdere kor lenge brukaren ventar.

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` dekkjer heile benchmark-prosess: oppvarming, kalibrering og målisampel køyrer same linje, difor reknar verktøyet med `hio_bench` sin uttaksstruktur (`iter`, `lat_iter`, `retry_cnt`) for å gjenskape faktiske einingar prosessen har behandla, og omreknar til instruksar per melding (eller per byte, per operasjon), syklar, greiner, grein-feil og L1-kollisjonar. `--repeat` tek median og gjev variasjonskoeffisient mellom gjentakingar; same bygg har liten variasjon i instruks-teljing ved gjentakingar, men mellom sesjonar har litt systematisk avvik pga. ulik kalibreringstrappfordeling. `--base` gjer at baseline og gjeldande binær målast i skiftande omgangar, meir drift-robust enn éin-omgang sekvenskjøring.

`--check` køyrer innebygd sjølvvalidering. Retning: `TypedSelect` er ein typeskall av `Select`; instruksjonsmengda per eining i dei to radene bør vere einsamma innanfor toleransen. Etter optimalisering av vekjarvegen for veljaren bør instruksjonsmengd og syklusar senkast i same grad, og endringa skal vere i same retning som for `ns_med`.

Filteringa i benchmarken er som standard delstrengssamtaking, og tellinga gjeld heile prosessen, så ein kan berre teste éin linje om gongen: treiff fleire linjer, prøver verktøyet automatisk att med `--exact`, og berre dersom det framleis ikkje kan veljast, kjem det ein feilmelding, i staden for eit fortynnt feil tal. Dersom `perf_event_paranoid` er for høg, blir det òg feilmelding og avslutting, ikkje stille retur av 0.

## Indikatorar

Kvar post justerar fyrst iterasjonstalet inntil éin batch fyller opp samplingvinduet, deretter vert det målt over femten sample. Rapporten inneheld median, median avvik i absoluttverdi, P05, P95, og separat P50 / P99 / P999 for latens i endane frå 128 eigne enkeltoperasjonssondringar. Dersom éin enkelt operasjon er kortare enn klocke-granulariteten på plattformen, vert sonderinga gjort automatisk over ein batch med fleire operasjonar og rekna om; batchstorleiken vert notert i `lat_iter`, for å unngå at nanosekundoperasjonar vert kvantiserte til 0. I faste batch-scenarier (til dømes scan av heile fila) kan ein ikkje dele opp i enkeltoperasjonar; då vert den øvre enden av batch-samplei brukt som erstatning, og felta vert haldne heile (`lat_iter` er 0). Gjennemstrøyming vert rapportert i `Work`-enheter: byte-linjer gjev båndbreidde, meldingslinjer gjev msg/s, operasjonslinjer fiktar ikkje byte-rate. Dersom det absolutte avviket til samplei overgå medianen med meir enn 10 %, eller P95 overgå medianen med meir enn 1,5 gonger (sporadiske stallingar), vert det testa att i det meste to grupper, og den med lågast spreid blir teken; talet på omtestar vert notert ved linja, for å unngå at midlertidig bruk av delede maskiner forureinar samansetjinga. Dersom fleire hio-implementasjonar er registrerte for same scenario, tek samansetjinga den rasaste og samanliknar med den beste konkurrenten. Framgang vert skriven til feilstrøm, standardutskrifta held seg rein JSON for at samlarar skal lese.

I scenarier med blokkerande kanalar mellom kjernar har operativsystemet styringa av trådfordeilinga. Same bygg kan stable lande i to ulike vekkingsmønster, og medianen for éin runde endrar seg med fleirgangar. Ein sprett under 2 gonger bør ikkje konkluderast av éin runde; gjenta innsamlinga eller auk `--sec` før ein samanliknar.

${ ./bench/detail.md }
