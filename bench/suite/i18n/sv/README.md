# hio_bench

Benchmarkssvit för hio-komponenter över runtime-miljöer. Alla benchmarkgrupper – `buf`, `slab`, `queue`, `spawn` (inklusive kärnövergripande gridväckning och blockerande avlastning), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns`, `mock` – är integrerade med hio-implementationen och jämförs med konkurrenter på samma maskin.

Alla målmaskiner kör nativt på riktig hårdvara utan heterogena simulatorer: maskiner med kompileringskapacitet kompilarer och kör lokalt, rent körande enheter (som `6t`) med `build: false` korskompilaras av den bygmaskin som `build.js` anger, och artefakterna distribueras till den faktiska maskinen och körs nativt. Resultat samlas in per maskin som JSON, deterministiska fingeravtryck verifieras vid sammanslagning, och slutligen renderas de i dokumentets prestandasektion.

${ ./bench/overview.md }

## Rimlighet och metadata

Varje rad i resultatet har `meta`: versionsnummer för implementeringsbiblioteket, kompileringsflaggor, antal runtime-trådar, underliggande händelsereaktor (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), Direct I/O ja/nej, SIMD ja/nej, orsak till hopp, samt en sammanfattning av vilken hårdvaruprofil som faktiskt är aktiv i hio-runtime: `meta.profile`.

Om en Linux-maskins kärna inte stödjer `io_uring` (t.ex. Linux 4.9 på `6t`) körs alla `hio`-scenarier via automatisk `epoll`-fallback; `compio` och `monoio` hoppas över på denna maskin, vilket inte påverkar Linux-fingeravtrycket. Rader som hoppar över förfalskas inte som 0 – det råa JSON:et innehåller `meta.skip_reason`; detaljtabeln listar endast faktiskt mätta rader och hoppade rader ingår inte i sammanställningen. Fel som endast avslöjas vid körtid påverkar lika mycket en enda rad: om ett testfall kastar ett undantag i mättråden (t.ex. att kärnan avvisar ett socket) fångar benchmarkramverket paniken, markerar hela raden som hoppad och anger orsaken, medan övriga rader fortsätter att mätas – flermaskinsinsamling skadas inte av ett enda miljöproblem.

Direct I/O-rader mäter faktiskt målkatalogen vid registreringsfasen: katalogen angiven av `HIO_BENCH_DIRECT_DIR` har prioritet och är exklusiv, saknas den undersöks systemens temp-katalog, `/var/tmp` och aktuell katalog i turordning; om någon av `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) misslyckas hoppas raden över, och det sker aldrig en tyst fallback till sidcachen med `direct = true` kvar. `compio` registreras på Linux med fältet `reactor` som `io_uring`.

`meta.profile` registrerar de faktiskt gällande värdena som rapporteras av `Runtime::profile()` och `Runtime::cap()`, medan `preset` separat registrerar den begärda nivån. Fälten inkluderar `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` och `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` och `poll_us`, `net_busy_poll_us`, `napi`, samt kapabilitetsbitarna `cap_sqpoll` / `cap_iopoll` / `cap_napi`. Kerneln nekar eller nedgraderade `SqPoll` / `IoPoll` / NAPI framträder som `interrupt` efter fallback och `napi = false`, och begärda värden skrivs aldrig in som faktum.

Inom en enskild maskin beräknas accelerationsfaktorer först gruppvis, där `direct`, trådantal, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, funktionsbitar, `sq_cap` och `max_blocking` alla är identiska; det är förbjudet att blanda Direct I/O med sidcachen, enkelt med flertal trådar, eller rader från olika hårdvaruprofiler i samma medel.

Flermaskinssammanställning slås samman ytterligare efter maskinoberoende intentionsnycklar (scenario, `direct`, trådantal, `preset`, pollningsstrategi, NAPI och funktionsbitar); `page_byte`, `sq_cap` och `max_blocking` gäller endast som lokala rättvisesnycklar. Skillnader i sidstorlek eller ringdjup mellan maskiner kan därför sammanställas till en enda geometriska medelvärde utan att delas upp i omöjligt-additiva grupper. Konkurrenrader utan `profile` återspeglar grupperingen för standard-`hio`-raden i samma scenario, vilket säkerställer att kontrollgruppen håller; historiska cachar helt utan `meta` placeras i en egen äldre-datagrupp och blandas aldrig med mätta profiler. `reqwest` och `hyper` bildar var sin egen rad och slås inte samman till en gemensam hög-/låggradig klient. Det råa underlaget behåller alla rader och metadata för att underlätta konditionsspecifik granskning.

### Hårdvarunivåer och NAPI-jämförelse

Utöver default `hio`-raden för `net/tcp_echo_64b` registreras ytterligare tre explicita nivåjämförelser och en NAPI-jämförelse, alla med oberoende implementeringssuffix; befintliga standardraders ID och semantik är oförändrade och de tas inte med i standardmedelvärde:

- `hio-latency`: `.preset(ProfilePreset::Latency)` kortar tidsrattens ticklängd och stramar åt in-flight-budgeten; preset-inställningen härleder inte ett pollningsläge.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, fördjupad ringdjup och utökad utestående budget.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, reducerad ringdjup och blockerande pooltäckning.
- `hio-napi`: läser den uppmätta runtimeprofilen, sätter `napi = true` och anger en busy-poll-budget för socket; drivrutinen registrerar NAPI vid faktisk byggning. Mäts endast på Linux och när kärnan accepterar registration (dvs. `Runtime::profile().napi` är sann); annars registreras orsaken i `meta.skip_reason` och raden ingår inte i detaljtabeln.

Ovanstående jämförelserader visas sida vid sida med default `hio`-raden i detaljtabellen; översikts vyns geometriskt medelvärde räknar enbart de standardrader som delas grupp med konkurrenter – nivå- och NAPI-rader blandas inte in i standardmedelvärde.

Översiktsvyn presenterar först det geometriska medelvärdet av hastighetsfaktorn över alla jämförbara scenarier och kategorier, därefter per scenario den snabbaste hio-implementeringen, bästa konkurrenten samt respektive mediantid. Resultat från en enda värdmaskin märks direkt med den mätta värdmaskinens namn och påstås inte som ett flervärdsmaskinsaggregat.

NAPI är inaktiverat som standard; explicit profiler påverkar endast kontrollrader. Standard-`RuntimeBuilder::new()` följer fortfarande `Balanced`-profilen. Nya kontrollrader ändrar registerfingeravtrycket, och vid sammanslagning av resultat måste en fullständig körning med samma bygg utföras på alla maskiner.

## Scenarier

- `buf`: tilldelnings-/frihetscykler (64 B–1 MB i fyra steg), handtagsklon, intervallvyer och skrivfyllning. `hio_buf` jämförs med `Vec` och `bytes`. Tilldelning, poolhämtning, intervallvyer och handtagsklon i `bytes`/`hio_buf` flyttar inga byte och rapporteras enbart i operationer per sekund; endast `Vec`s helkroppskopiering och skrivfyllning rapporteras i bytes per sekund.
- `slab`: slotregistrering/avregistrering och varmhitt på nyckel. `hio_slab`s täta `Slab` jämförs med `slab` utan generationsverifiering; `GenSlab` (generationsbaserad) och `PagedSlab` (sidspecificerad) jämförs åtskilt med `slotmap` som också verifierar generationer, så att skyddslagets egna kostnad respektive konkurrenternas generationsäkerhetspris var och för sig framträder.
- `queue`: enkeltråds round-trip, inter-kärn 1-producent 1-konsument samt 4-producenter 4-konsumenter fan-out. `SpscRing`, `MpmcRing`, `OneSpsc` med kapacitet 1024 jämförs mot `crossbeam-queue` `ArrayQueue`; 1-producent 1-konsument-ring kontrolleras dessutom mot `rtrb`; obegränsade segmenterade `SpscSeg` och `MpmcSeg` jämförs mot `SegQueue`. Inter-kärnscenarier skickar 65 536 meddelanden per batch, tidtagning sker i fasta batchar; enskild varaktid och svanslatens i tabellen motsvarar batchaktiden, och genomsnit har omräknats till meddelanden per sekund. Inter-kärnbatches skickar bara uppgifter till en permanenta arbetspool, trådar skapas inte om.
- `spawn`: tom uppgifts- och mötesgenerering, yield-round-trip, batchgenerering av 64 uppgifter, inter-kärngrid fjärrväkning, enskild respektive 64-samtidiga blockerande offload. `hio_exec` jämförs mot `tokio` (enkelt och flertal trådar), `smol`, `compio`; på Linux även `monoio`. `spawn/remote_wake` skickas roterande mellan fyra permanenta shardingar via `hio_mesh::Sharded`; `spawn/blocking_round` och `spawn/blocking_batch64` kör `hio_exec::spawn_blocking` jämfört med `tokio::task::spawn_blocking`, där båda sidor behåller runtimeens standard blockerande poolbredd (hio standard max 16, tokio standard 512). Flertal-tråds-`tokio`-raden använder `tokio::spawn` för att faktiskt släppa batchuppgifter till work-stealing-arbetstrådar, snarare än att spinnings i en `LocalSet`.
- `timer`: inställd men avbruten sömnsession, batchutgång av tusenvis samtidiga sovtimerar, snabb väg för timeout på redan redo begäran. Virtuella klockscenarier (`timer/fire_batch_virtual`, hio och pausad tid i tokio) och verkliga väggklockscenarier (`timer/fire_batch`, övriga runtime) använder olika scenarioidentifier, så rapporten placerar aldrig de två klockmodellerna i samma jämförelse; `Work::Op`-batchräkningen (batch × samtidighet) hålls konstant i alla runtime.
- `sync`: okontenderad exklusiv lås, läs-/skrivlåst delad läsning och exklusiv skrивning, semaforer, oneshot, begränsad mpsc, notifikationsping-pong. `hio_sync` och `tokio::sync` jämförs var och en med sin egen runtime på samma stack.
- `signal`: varje omgång skickas ett signal till sig själv och väntar på leverans, vilket mäter kärnans signalleverans plus runtimens uppväckningsväg. `hio_signal` använder `SIGUSR1`, `tokio::signal` använder `SIGUSR2`; de två signalhanteringarna kan koexistera i samma process; scenariet registreras enbart på Unix.
- `chan`: blockerande fullmatris och samstackasynkron matris.
  - Blockerande matris: kapacitet 1, begränsad 100, obegränsad; täcker `spsc`, `mpsc` (1/2/4/8/16 producenter) och `mpmc` (2/4/8/16 symmetrisk fan-out), samt `select` (round-robin/slumpvis/biasad), viktad multiplex (`multiplex`), väntgrupp och asynkron `oneshot`.
  - Konkurrenter: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; `hio_chan` är fullt anslutet. Blockerande batches producenter/konsumenter är permanenta i en processnivå-arbetspool; inom batchen skickas bara uppgifter.
  - Asynkron matris `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, samt parkerade rader med kapacitet 1 `rt_spsc_park`, `rt_mpsc4_park` och tvångs-asymmetrisk kontrollrad `rt_spsc_park_asym`, `rt_mpsc4_park_asym` (implementeringsnamn `hio-chan-asym`), samt tvångs-SC-kontroll för genomsnitt `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc` (implementeringsnamn `hio-chan-sc`).
  - Sidvaljningsregler: Vid kapacitet `<= 256` går `bounded_async` som standard via symmetrisk SC, medan den stoppade radens `_asym`-jämförelse tvingar den andra sidan; `./tool/benchGuard.js` sätter regressionsgränser baserat på två gruppmediansättningar. `rt_select4_typed_rr` och `rt_select4_rr` delar protokoll och parametrar, där endast selektorn byts ut mot `TypedSelect` (ett typskall av samma typ som `Select`) för att verifiera att typskallet inte introducerar extra kostnad; `rt_*_local_b100` använder `!Send`-lokala ändpunkter och registreras enbart i en-trådad `HioCore`.
  - Konkurrenternas referensram: `hio_chan` asynkrona ändar kör på `hio_exec`, `select` med `SelectMode::Rr`, `multiplex` med `Multiplex` över fyra oberoende ringar, `oneshot` med inbyggd implementering. `tokio` spsc/mpsc använder `tokio::sync::mpsc`; `rt_select4_rr` och `rt_multiplex4` är båda `tokio::select!` med roterade startpunkter över fyra oberoende kanaler (avbrottsäker, inga förlorade meddelanden); `rt_oneshot` använder `tokio::sync::oneshot`; `rt_mpmc4_b100` hoppas över eftersom mpsc-mottagaren inte kan klonas. `async-channel`, `kanal` och `crossfire` saknar inbyggd fyrvägs asynkron select/multiplex; deras motsvarande rader använder en genuinet hängande fair `select`, `rt_oneshot` drivs av en oberoende sänduppgift som håller mottagaren hängande, och `async-channel`/`kanal` oneshot simulerar en enskild överlämning via `bounded(1)`.
- `net`: loopback TCP, UDP och Unix domain-scenarier.
  - Scenarier: 64 B eko, 64 samtidiga anslutningar eko, 4 KiB L4-proxy, 64 KiB pipesström, anslutningsupprättningstakt, UDP ping-pong, 64-packet UDP-storvolym, `net/udp_managed_64` (hanterad poolad inkommande mottagning vs. klassisk anroparsidebuffrad mottagning på samma loopback-server), Unix domain eko och fyrkärns ekogrid.
  - Konkurrenter: `std::net`, `tokio`, `smol`, `compio` (Linux dessutom `monoio`) samt `hio_tcp`/`hio_udp`/`hio_uds`.
  - Enkelt-trådsmodell: enkelanslutningseko, L4-proxy, UDP ping-pong, 64-packet UDP-storvolym, anslutningsupprättningstakt (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) samt två pipesströmmar (`net/tcp_pipe_64k`, `net/uds_echo_64k`) där klient- och serveruppgifter delar samma runtime-tråd, i enlighet med `tokio`/`smol`/`compio` motsatsmodell, för att undvika att intertråds vaknande schemaläggningssläpp räknas in i överföringskostnaden. `net/udp_batch_64` hio-rad använder endast 1 tråd; båda ändar använder icke-blockerande batchmottagning med yield för att driva fram, utan att gå in i drivrutinspark.
  - Tvåtrådsmodell: De två räderna (hanterad/klassisk) för 64-anslutningars eko (`net/tcp_echo_multi_64`) respektive `net/udp_managed_64` behåller separata servertrådar. hio-raden i det första fallet kör med 2 trådar (1 klient + 1 server); `std`-raden använder en permanent arbetspool – vid första testtillfället skapas trådar utifrån antalet samtidiga uppgifter och återanvänds därefter i efterföljande körningar. Endast den asynkrona modellen på en enskild kärna mäts, utan att blandas med modeller som använder samma antal kärnor.
  - Implementationsstruktur: `bench/suite/src/case/net/scene.rs` använder `NetRt`-adaptertraiten så att varje scenkropp skrivs en gång; `tokio`, `smol`, `std` och `compio` (på Linux även `monoio`) implementerar respektive endast typer samt sändnings- och mottagningsadaptrar. `hio` behåller en fristående implementation på grund av sina dedikerade trådar och sitt grid, och återanvänder endast konstanter och registret.
  - Livscykel: Vid registrering av scenarier i stegatillstånd skapas enbart runtime-hanterare – inga sockets öppnas och inga trådar skapas. Efter att anslutningen etablerats vid första `prep`-anropet återanvänds den i efterföljande körningar. Vid destruktion stängs anslutningarna och arbets-trådarna frigörs.
  - Protokollspecifika detaljer: hio-anslutningar återanvänds över batcher; alla TCP-socketter aktiverar `TCP_NODELAY`; fullständig `write_all`; EOF detekteras med `got == 0` och städas av vid stängning.
- `fs`: 64 MiB sekventiell läsning (1 MiB-block), 4 KiB slumpvis läsning (varm sidcache), 64 MiB sekventiell skrivning (1 MiB-block), filopen/stäng, 4×4 KiB batch vektorsskrivning, samt hio-sida 4 KiB Direct slumpvis läsning, 4 KiB Direct slumpvis skrivning och QD=16 hög ködjup Direct läsning.
  - Konkurrenter: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` och `hio_fs` jämförs på samma maskin.
  - Bufar och rensning: buffertar förallokas utanför tidtagningsslingan och återanvänds mellan batchar; skrivmål skärts explicit `truncate`. Tempfil tas om hand av en RAII-vakt: skrivmålet frigörs vid testfalls avslut, gemensam datafil tas bort vid helkörningens slut (inklusive panic-utveckling). `1m` och `4k` i scenariunamn avser blocklängd; sekventiell läsning och skrivning transporterar var 64 MiB.
- `req`: HTTP/1.1 och HTTPS långtidsanslutning återanvänd, 16 samtidiga begäran och 64 KiB svarskropp.
  - Klienter: `hio::req`, höggradig asynkron `reqwest` (`resp.bytes().await`) och låggradig `hyper 1.x`; servern är permanent utanför tidtagningsbatchen, asynkrona klienter faller inte tillbaka på blockerande gränssnitt.
  - Rättvisa: `hyper` har två radrader, tokio enkeltråd (`hyper-ct`) och 4 workers flertråd (`hyper-mt`), och använder samma loopback-server, samma HTTP/1.1-anslutningsåteranvändning och samma TLS-leverantör (rustls + Graviola) som `hio`/`reqwest`, med session ticket inaktiverat; `reqwest` och `hyper` märks separat och slås inte samman. Rapportera väggklockstid per förfrågan (`ns_med`) och antal förfrågningar per sekund; för radrader med stora svarsbodyar, statistik per byte genomströmning.
- `tls`: TLS 1.3 fullständig handshake (`tls/handshake_full`), sessionåterställning (`tls/handshake_resume`), 4 KiB eko, 16 MiB enriktad ström. `hio_tls` kör på `hio_tcp` och jämförs mot `tokio-rustls`; servern använder oberoende tråd och runtime. Fullständiga handshake-gruppen inaktiverar sessionbiljett; återställningsgruppen utfärdar biljett av servern och klienten återanvänder samma sessionslagring. Eko och enriktad ström återanvänder heta anslutningar mellan batchar efter att de etablerats i den första batchen; endast överföring tidtas, inte handshaken i varje stickprov. Alla sockets har `TCP_NODELAY` aktiverat.
- `dns`: statiska postträffar, loopback UDP fullchainquery, 64 samtidiga namnsökningar med samma namn och ren kodning/avkodning mikrobenchmark. `hio_dns` jämförs mot en minimal `tokio`-baslinje: träffscenarier använder en naken hashtabell som nedre gräns, queriescenarier stänger cachen och mäter endast faktisk kodning, sändning/mottagning och avkodning; `dns/singleflight_64` verifierar att hio slår ihop 64 väntande till en enda in-flight-query, medan tokio-baslinjen skickar 64 datagram. `dns/codec_encode_query` och `dns/codec_decode_reply_a4` använder samma namn och samma fyra A-postmeddelanden för att jämföra `hio_dns` stackbaserad kodning/avkodning mot `hickory-proto` 0.26. `hickory-resolver` skulle introducera en helt annan fullständig asynkron DNS-stack med andra cache/transport/singleflight-standardvärden och ansluts därför inte.
- `mock`: `hio_mock` helkedjeko regression och kaosöverhållsmultiplikator, inga konkurrenter.

## Utvärderingsintegration

Trait är anslutningsytan: synkrona scenarier implementerar `SyncCase`, asynkrona scenarier skrivs en gång i `Drive`-adaptern och instansieras i alla runtime; kanallibberier implementeras enligt topologi som `ChanLib` (blockerande), `MpmcLib` (flera konsumenter) eller gemensamt `RtLib` (asynkrona ändar, blockerande och `rt`-matris delar samma flavour). Konkurrenter klippas separat via `bench-libnamn`-features, `bench`-feature inkluderar allt; `monoio` kompilaras endast under Linux `bench-monoio`-feature och ingår inte i Darwin/Windows beroendegraf.

Snabb lokal iteration:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

Benchbinaryt använder `bench`-kompilationsprofil: Cargo tvingar `panic = "unwind"` för bench-mål medan `release`-profilen använder `panic = "abort"`.

`--filter` filtrerar efter scenarionsnamn, `--imp` filtrerar efter implementationsnamn, båda via substringmatchning och kan kombineras. Att köra en enskild implementering separat underlättar profilering med `sample` och `perf`. `--exact` ändrar båda till exakt strängjämförelse: vissa scenarionsnamn är prefix för relaterade scenarion (t.ex. `chan/rt_spsc_b100` och dess tvingade SC-jämförelse `chan/rt_spsc_b100_sc`), där substringmatchning oundvikligen markerar båda raderna samtidigt och processnivåns räknare inte kan delas upp per rad – endast exakt matchning kan välja ut en enskild rad. `--sec` anger målsekunder för en enskild tidsmätningsprov, accepterar endast värden mellan 0.001 och 1; utanför intervall ger direkt fel och avslut, utan tyst avskärning. Om inga testbara fall återstår efter filtrering avslutas även detta med icke-noll statuskod, och meddelandet uppmanar att byta till en bredare `--filter` och prova igen.

Rapportfilen angiven av `--out` skrivs om efter varje slutfört testfall; om ett enskilt testfall hänger kvar behålls de slutförda i filen och kan slås ihop med kategoribaserad omkörning. Endast normal exit indikerar att hela körningen är komplett; samlaren avgör fortfarande om resultatet är användbart baserat på exit-kod och registerfingeravtryck.

Enklickutvärdering och dokumentrendering (värdlistan finns i exportarrayen i `~/.config/action/bench.js`; vid enskild körning av `--local` krävs inte denna konfiguration):

```sh
./bench/suite/bench/bench.js                        # Alla värdar
./bench/suite/bench/bench.js --local                # Uppdatera endast den lokala maskinen (använder hostname som standard)
./bench/suite/bench/bench.js --local c1             # Uppdatera endast den lokala cachen med namnet c1 (eller --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # Kör endast om angivna värdar och slå samman med befintliga cachar från övriga värdar
./bench/suite/bench/bench.js --local c1 --offline   # --offline kan kombineras med vilket som läge, hoppar över S3-uppladdning och behåller befintliga SVG-länkar
./bench/suite/bench/bench.js --render --offline     # Rendera endast om diagram och dokument baserat på cachen
```

Varje värd körs oberoende: om en värd misslyckas påverkar det inte övriga, och misslyckade värdar skriver inte över den aktuella rapporten med gamla resultat; partiella uppdateringar (`--local` / `--host`) behåller som standard befintlig cache för övriga värdar och slår ihop sammanfattningen efter rendering. Linux-värdar kompileras och körs som standard med native `glibc` (`unknown-linux-gnu`) för att undvika att `musl`-allokatorn påverkar genomströmningsdata. Om det finns misslyckade värdar listar skriptet misslyckandeorsakerna efter rendering och avslutar med icke-noll exitkod.

## Processnivå bevis

`./tool/perfAudit.js` samlar in bevis som steady-state median inte kan svara på, skrivs ut till `target/perf/<run_id>/<host>/`, och rensar tillfälliga kataloger vid avbrott eller signal:

```sh
./tool/perfAudit.js hyperfine   # kallstart: net/tcp_conn_rate och fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` använder i första hand `sync; echo 3 > /proc/sys/vm/drop_caches` som `--prepare` och faller tillbaka på längre föruppvärmning om kärnan avvisar; `asm` bygger `hio --bench audit_atomic`-artefakten och extraherar maskinkod för angivna symboler med `objdump` (mål kan ändras via `--package`/`--bench`/`--example`); `mca` skickar samma symbol till `llvm-mca` för att producera en flaskhalstabell; `strace` räknar systemanrop som `epoll_wait`/`io_uring_enter`/`read`/`write`. `--runs` valideras som positivt heltal, `--warmup` som icke-negativt heltal, och efter kommaseparerad filtrering av `--symbol` måste minst en symbol kvarstå; endast delkommandon som faktiskt exekveras skapar motsvarande utdataunderkataloger. Verktyget kräver nativ lokal kompileringsmiljö; fjärrvärdar saknar för närvarande en gemensam rutning – scriptet kan i stället köras nativt på målmaskinen via SSH (körförpackningar som `tool/testRun.js` är ännu inte integrerade i `perfAudit.js` och kommer att integreras i senare skede).

## Lastoberoende per arbetsenheter

`./tool/insBench.js` använder `perf stat` för att räkna hur mycket arbete ett scenario utför, inte hur lång tid det tar: grannprocesser, turbo och frekvensbegränsningar kan driva `ns_med` med flera procentenheter medan instruktionstal är oförändrat. Används därför för att avgöra om "ändringen faktiskt sparar", medan `ns_med` används för "hur länge användaren väntar".

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` täcker hela benchmarkprocessen: föruppvärmning, kalibrering och tidtagningsstickprov kör samma rad; verktyget rekonstruerar därför det faktiska antal enheter som processen hanterat enligt `hio_bench` stickprovsstruktur (`iter`, `lat_iter`, `retry_cnt`) och omvandlar till instruktioner, cykler, grenar, grenfelmisser och L1-cache misses per meddelande (respektive per byte eller per operation). `--repeat` tar medianen och anger variationskoefficient mellan upprepningar; inom samma bygg är variationsmåttet för instruktionstal minimalt, medan sessioner över tid kan visa viss systematisk avvikelse beroende på kalibreringsstegets andel. `--base` får baslinjen och det aktuella binäriet att mätas varannan runda, vilket är mer driftresistent än en enda sekventiell körning。

`--check` kör inbyggd självvalidering. Riktning: `TypedSelect` är typskål för `Select`; instruktionsantal per enhet i de två raderna bör vara överenskommande inom tolerans; efter optimering av selektorns vakningsväg bör både instruktionsantal och cykelantal sjunka proportionellt, i samma riktning som ändringen i `ns_med`.

Benchmarks standardfilter är substrängmatchning och räkning är processnivå, så endast en rad kan mätas per gång: vid flerträffar byter verktyget automatiskt till `--exact` för omprövning, felrapporteras först om inget väljs, ej ett fördelat felaktigt tal. Vid för högt `perf_event_paranoid` rapporteras fel och avbryts, ej tyst nollreturn.

## Mätvärden

Varje poster kalibrerar först iterationstallet tills en batch fyller urvalsfasadet, mäter sedan femton prov och rapporterar median, medianabsolutavvikelse, P05, P95 samt P50 / P99 / P999 svanslatens mätt via separat 128-stegs enkelsoperationsutforskning; när en enskild operation är kortare än plattformens klockgranularitet utför utforskningen automatiskt mätning över en batch av flera operationer och omräknar, med batchstorleken registrerad i `lat_iter`, för att undvika att nanosekundsnivåoperationer kvantifieras till 0. Fasta batchscenarion (t.ex. hel filskanning) kan inte splittras till enskilda operationer – i så fall ersätts den övre svansen med provet för hela batchen och fälten hålls kompletta (`lat_iter` är 0). Genomsnittleverans rapporteras i `Work`-enheter: byterader ger bandbredd, meddelanderader ger msg/s, operationsrader påstår ej bytehastighet. När ett provs absoluta avvikelse överstiger medianen med 10 % eller P95 når 1,5 × medianen (enstaka paus) mäts högst två grupper till och den med lägst spridning väljs; antalet remätningar noteras per rad för att undvika att tillfällig belastning på en delad maskin påverkar aggregatet. När ett scenario har flera registrerade hio-implementeringar väljs den snabbaste för jämförelse mot den bästa konkurrenten i aggregatet. Framsteg skriver till felströmmen (stderr), och standardutströmmen (stdout) hålls ren JSON för insamlarens läsläs.

I tvärkärniga scenarier med blockerande kanaler ligger trådschemaläggningen hos operativsystemet; samma byggd kan stabbilt landa i två olika vaknämönster, och mediana för en enskild omgång kan då ändras flerdubbelt. Skillnader under 2 gånger bör inte dömas utifrån en enskild omgång – upprepa insamlingen eller öka `--sec` före jämförelse.

${ ./bench/detail.md }
