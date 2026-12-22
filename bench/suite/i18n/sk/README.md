# hio_bench

Krosoviťový benchmarkový balík pre komponenty hio. Všetky benchmarkové skupiny – `buf`, `slab`, `queue`, `spawn` (vrátane medzijadrového budenia siete a blokovacieho odľahčenia), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns` a `mock` – sú pripojené k implementácii hio a porovnávané s konkurenčnými riešeniami na rovnakom stroji.

Každý cieľový hostiteľ beží natívne na skutočnom hardvéri bez heterogénneho emulátora: hostitelia schopní kompilácie kompilujú a spúšťajú lokálne; zariadenia iba na spustenie s `build: false` (napr. `6t`) sa cross-kompilujú na zostavovacom stroji určenom v `build.js` a artefakty sa distribuujú na reálny stroj, kde sa spúšťajú natívne. Výsledky sa zhromažďujú po hostiteľoch ako JSON, pri zlučovaní sa overuje deterministický odtlačok a nakoniec sa vykresľujú ako kapitola výkonnosti v dokumentácii.

${ ./bench/overview.md }

## Férovosť a metadáta

Každý riadok výsledku obsahuje `meta`: verziu implementačnej knižnice, kompilačné vlastnosti, počet vlákien runtime, podkladový event reactor (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), či je použité Direct I/O, či je použité SIMD, dôvod preskočenia a súhrn skutočne účinného hardvérového profilu runtime `hio` v `meta.profile`.

Ak jadro Linux hostiteľa nepodporuje `io_uring` (napr. Linux 4.9 na `6t`), všetky scenáre `hio` sa spúšťajú s automatickým fallbackom na `epoll`; `compio` a `monoio` sa na tomto hostiteľovi preskočia, čo neovplyvní fingerprint Linuxu. Preskočené riadky sa nepredstierajú ako 0, v pôvodnom JSON majú `meta.skip_reason`; podrobná tabuľka uvádza iba skutočne namerané riadky, preskočené riadky sa nezúčastňujú agregácie. Zlyhania odhalené až počas behu tiež stratia iba jeden riadok: keď prípad testu v meracom vlákne vyhodí chybu (napríklad jadro odmietne socket), benchmarkovací rámec zachytí tento panic, označí celý riadok ako preskočený a uvedie dôvod, ostatné riadky sa domerajú a zber z viacerých hostiteľov sa neznehodnotí kvôli jednému environmentálnemu problému.

Riadky Direct I/O sa počas registrácie reálne testujú v cieľovom adresári: adresár určený `HIO_BENCH_DIRECT_DIR` má prednosť a je výhradný; ak nie je nastavený, postupne sa skúšajú systémový dočasný adresár, `/var/tmp` a aktuálny adresár; ak zlyhá ktorýkoľvek z `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows), riadok sa preskočí a nikdy sa ticho nevráti k page cache a následne sa neoznačí `direct = true`. Pre `compio` na Linuxe sa pole `reactor` zapisuje ako `io_uring`.

`meta.profile` zaznamenáva reálne účinné hodnoty hlásané `Runtime::profile()` a `Runtime::cap()`; `preset` sa uvádza ako požiadavka. Polia zahŕňajú `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` a `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` a `poll_us`, `net_busy_poll_us`, `napi` a schopnostné bity `cap_sqpoll` / `cap_iopoll` / `cap_napi`. `SqPoll` / `IoPoll` / NAPI odmietnuté alebo degradované jadrom sa zobrazia ako fallback s `interrupt` a `napi = false` – požadovaná hodnota sa nepíše ako fakt.

Na jednom stroji sa najprv zrýchlenie počíta v rámci skupín, ktoré majú rovnaké všetky položky `direct`, počet vlákien, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, bity schopností, `sq_cap` a `max_blocking`; je zakázané dávať riadky s Direct I/O a page cache, jednovláknové a viacvláknové alebo riadky rôznych hardvérových profilov do jedného priemeru.

Agregácia naprieč hostiteľmi sa potom zlučuje podľa hostiteľsky nezávislých kľúčov zámeru (scenár, `direct`, počet vlákien, `preset`, stratégia pollovania, NAPI a bity schopností); `page_byte`, `sq_cap`, `max_blocking` sa uplatňujú iba v kľúči miestnej spravodlivosti, takže rôzne veľkosti stránok alebo hĺbky kruhu na rôznych hostiteľoch môžu byť zhrnuté do jedného geometrického priemeru a nie sú rozdelené do viacerých skupín, ktoré sa navzájom nesčítavajú. Konkurenčné riadky bez `profile` sa zaraďujú do skupiny predvoleného riadku `hio` rovnakého scenára, čím zostáva kontrolná skupina zachovaná; staršie cache úplne bez `meta` sa zaraďujú oddelene do skupiny starých dát a nemiešajú sa so žiadnym meraným profilom. `reqwest` a `hyper` sú každý samostatný riadok a nezlúčia sa do jedného klienta vyššej/nižšej úrovne. Pôvodný podrobný výpis zachováva všetky riadky a metadáta, aby bolo možné podľa podmienok overiť.

### Hardvérové tiry a NAPI porovnanie

`net/tcp_echo_64b` okrem výchozieho `hio` riadku registruje ešte tri explicitné tierové porovnania a jedno NAPI porovnanie, všetky s nezávislými implementačnými priezvkami – existujúce ID a sémantika výchozích riadkov sa nemenia a nezápájajú sa do výchozieho priemeru:

- `hio-latency`: `.preset(ProfilePreset::Latency)`, skracuje úseky časového kolesa a zúži rozpočet bežiacich operácií; tento preset nevyvoláva pollujúci režim.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, zväčšená hĺbka prstencov a rozpočet pre in-flight operácie.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, zmenšená hĺbka prstencov a horná hranica blokovacieho poolu.
- `hio-napi`: načíta profil runtime zistený pri sonde, nastaví `napi = true` a poskytne rozpočet busy-poll pre socket; ovládač zaregistruje NAPI pri skutočnom builde. Meria sa iba na Linuxe a keď jadro registráciu prijme (`Runtime::profile().napi` je pravda); inak tento riadok zaznamená dôvod do `meta.skip_reason` a nedostane sa do podrobnej tabuľky.

Tieto porovnávací riadky sa zobrazujú vedľa výchozieho `hio` riadku v detailnej tabuľke; geometrický priemer v prehľade zahŕňa iba výchozie riadky skupinované s konkurenciou – tierové a NAPI riadky sa nemiešajú do výchozieho priemeru.

Prehľad najprv uvádza geometrický priemer zrýchlenia pre všetky porovnateľné scény a kategórie, potom pre každú scénu najrýchlejšiu hio implementáciu, najlepšiu konkurenciu a mediánove doby oboch. Výsledky z jedného hostiteľa sa priamo označia ako meranie na danom hostiteľovi – nepretvarujú sa za viac-hostiteľové zhrnutie.

NAPI je predvolene vypnuté; explicitný profil pôsobí iba na porovnávací riadok. Predvolené `RuntimeBuilder::new()` stále používa profil `Balanced`. Pridanie porovnávacieho riadku zmení fingerprint registra, takže pri zlučovaní výsledkov sa musia všetky hostitelia úplne prebehnúť s rovnakým buildom.

## Scenár

- `buf`: alokácia a uvoľnenie (4 tiery 64B–1MB), klonovanie handle, intervalové zobrazenie, zápis zaplnenia. `hio_buf` sa porovnáva s `Vec` a `bytes`. Alokácia, z poolu, intervalové zobrazenie a klonovanie handle `bytes`/`hio_buf` neprenášajú bajty – reportuje sa len operácie za sekundu; iba celokópiové kopírovanie `Vec` a zápis zaplnenia sa reportuje ako byte/s.
- `slab`: registrácia a odhlásenie slotov a vyhľadávanie horúcich kľúčov. Hustý `Slab` v `hio_slab` sa porovnáva s `slab` bez generovej kontroly; `GenSlab` s generami a stránkový `PagedSlab` sa porovnáva s `slotmap` s rovnakou generovou kontrolou – overhead ochranné vrstvy samotnej a náklady konkurencie za generovú bezpečnosť sú viditeľné oddelene.
- `queue`: jednovláknový round-trip, medzijadrový single-producer single-consumer a fan-out so štyrmi producentmi a štyrmi konzumentmi. `SpscRing`, `MpmcRing` a `OneSpsc` s kapacitou 1024 sa porovnávajú s `ArrayQueue` z `crossbeam-queue`, SPSC ring sa navyše porovnáva s `rtrb`; neohraničené segmentované `SpscSeg` a `MpmcSeg` sa porovnávajú so `SegQueue`. Medzijadrové scenáre majú 65536 správ na dávku a merajú sa po pevných dávkach; jednorazová latencia a tail latencia v tabuľke predstavujú čas dávky a priepustnosť je prepočítaná na počet správ za sekundu. Medzijadrové dávky iba odovzdávajú úlohy do trvalého pracovného fondu a nevytvárajú vlákna nanovo.
- `spawn`: vytváranie a spájanie prázdnych úloh, round-trip s odovzdaním, dávkové vytvorenie 64 úloh, vzdialené prebudenie v medzijadrovej sieti, jednorazové a 64 súbežné blokovacie odloženie. `hio_exec` sa porovnáva s `tokio` (jednovláknové a viacvláknové), `smol`, `compio`, na Linuxe aj s `monoio`; `spawn/remote_wake` rozdeľuje `hio_mesh::Sharded` rotačne medzi štyri trvalé shardy; `spawn/blocking_round` a `spawn/blocking_batch64` porovnávajú `hio_exec::spawn_blocking` s `tokio::task::spawn_blocking`, pričom obe strany zachovávajú predvolenú šírku blokovacieho fondu runtime (hio predvolený strop 16, tokio predvolený 512). Viacvláknové riadky `tokio` skutočne odovzdávajú dávkové úlohy cez `tokio::spawn` do work-stealing pracovných vlákien, namiesto nečinného krúženia na `LocalSet`.
- `timer`: zrušenie po naplánovaní spánku, dávkové vypršanie tisícov súbežných spánkov, rýchla cesta timeoutu pre už pripravené požiadavky. Scenáre s virtuálnymi hodinami (`timer/fire_batch_virtual`, hio a tokio s pozastaveným časom) a scenáre so skutočnými hodinami steny (`timer/fire_batch`, ostatné runtim-y) používajú rôzne ID scenárov; správa nikdy neporovnáva tieto dva typy hodín v jednom porovnaní; dávkové počítadlo `Work::Op` v každom scenári (dávky × súbežnosť) zostáva rovnaké naprieč všetkými runtimami.
- `sync`: mutex bez contention, read-write lock – zdieľané čítanie a výlučný zápis, semafór, oneshot, obmedzený mpsc, notifikovaný ping-pong. `hio_sync` a `tokio::sync` sa porovnávajú na ich vlastných runtime so stackom.
- `signal`: každý kolo pošle jednorazový signál samému sebe a čaká na doručenie – meria sa jadro doručovanie + runtime prebúdzanie cesta. `hio_signal` používa `SIGUSR1`, `tokio::signal` používa `SIGUSR2` – obidve handler funkcie môžu koezistovať v tom istom procese; scéna sa registruje len na Unixe.
- `chan`: úplná matica blokujúcich a asynchrónna matica na rovnakom zásobníku.
  - Matica blokujúcich: kapacita 1, ohraničená 100, neohraničená, pokrýva `spsc`, `mpsc` (1/2/4/8/16 producentov) a `mpmc` (2/4/8/16 symetrický fan-out), navyše `select` (round-robin/náhodný/biased), vážený multiplex (`multiplex`), čakaciu skupinu a asynchrónny `oneshot`.
  - Konkurencia: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; `hio_chan` je zapojený do všetkých. Producenti/konzumenti blokovacích dávok sú trvalé procesné pracovné fondy; v rámci dávky sa iba odovzdávajú úlohy.
  - Asynchrónna matica `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, ako aj parkovacie riadky s kapacitou 1 `rt_spsc_park`, `rt_mpsc4_park` a porovnávacie riadky vynucujúce asymetriu `rt_spsc_park_asym`, `rt_mpsc4_park_asym` (názov implementácie `hio-chan-asym`), ďalej throughputové riadky s vynútenou SC kontrolou `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc` (názov implementácie `hio-chan-sc`).
  - Pravidlá výberu hrany: pri kapacite `<= 256` `bounded_async` predvolene používa symetrické SC; odpovedajúca hodnota `_asym` na parkovacom riadku núti druhú stranu; `./tool/benchGuard.js` stanovuje regresnú hranicu na základe pomeru mediánov dvoch skupín. `rt_select4_typed_rr` a `rt_select4_rr` zdieľajú rovnaký protokol a parametre, jediný rozdiel je výmena selektora za `TypedSelect` (typový obal rovnakej štruktúry ako `Select`), na overenie, že typový obal neprináša dodatočné náklady; `rt_*_local_b100` používa lokálne body `!Send` registrované výlučne na jednovláknovom `HioCore`.
  - Metodika konkurenčných riešení: asynchrónny koncový bod `hio_chan` beží na `hio_exec`, `select` používa `SelectMode::Rr`, `multiplex` používa `Multiplex` štyroch nezávislých ringov a `oneshot` používa natívnu implementáciu; `tokio` pre spsc/mpsc používa `tokio::sync::mpsc`, `rt_select4_rr` a `rt_multiplex4` sú `tokio::select!` so striedavým východiskovým bodom na štyroch nezávislých kanáloch (cancellation-safe, nestráca správy), `rt_oneshot` používa `tokio::sync::oneshot` a `rt_mpmc4_b100` sa preskakuje, pretože prijímaciu stranu mpsc nemožno klonovať; `async-channel`, `kanal` a `crossfire` nemajú natívny štvorcestný asynchrónny select/multiplex, ich zodpovedajúce riadky používajú skutočne pozastavený spravodlivý `select`, `rt_oneshot` je riadený samostatnou odosielacou úlohou a prijímacia strana sa pozastaví, `oneshot` v `async-channel`/`kanal` simuluje jednorazové odovzdanie cez `bounded(1)`.
- `net`: loopback scenáre TCP, UDP a Unix domény.
  - Scenáre: 64B echo, 64 súbežných echo spojení, 4KiB L4 proxy, 64KiB pipeline stream, rýchlosť nadväzovania spojení, UDP ping-pong, dávka 64 UDP paketov, `net/udp_managed_64` (na tom istom loopback serveri porovnanie spravovaného poolovaného prijímania paketov s klasickým prijímaním do volajúceho bufferu), Unix domain echo a echo mriežka so štyrmi jadrami.
  - Konkurencia: `std::net`, `tokio`, `smol`, `compio` (na Linuxe navyše `monoio`) a `hio_tcp`/`hio_udp`/`hio_uds`.
  - Jednovláknový model: echo s jedným spojením, L4 proxy, UDP ping-pong, dávka 64 UDP paketov, rýchlosť nadväzovania spojení (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) a dva pipeline streamy (`net/tcp_pipe_64k`, `net/uds_echo_64k`) nútia klientske a serverové úlohy zdieľať to isté vlákno runtime, v súlade s párovým modelom `tokio`/`smol`/`compio`, aby sa latencia plánovania z prebudenia medzi vláknami nepočítala do nákladov prenosu. Riadok hio pre `net/udp_batch_64` používa iba 1 vlákno, obe strany používajú neblokujúce dávkové prijímanie paketov a posun postupu cez odovzdanie (yield), nevstupujú do parkovania ovládača.
  - Model s dvoma vláknami: echo s 64 pripojeniami (`net/tcp_echo_multi_64`) a riadky managed/classic pre `net/udp_managed_64` si zachovávajú samostatné serverové vlákno. V prvom prípade sa hio správa ako 2 vlákna (1 klient + 1 server), riadok `std` používa trvalý pracovný pool – pri prvom vstúpení do testu sa vlákna vytvoria podľa počtu súbežných úloh a následne sa opakovane využívajú medzi jednotlivými spusteniami; merá sa iba asynchrónny model na jednom jadre a nezahŕňa sa do porovnaní s modelmi s rovnakým počtom jadier.
  - Štruktúra implementácie: `bench/suite/src/case/net/scene.rs` používa `NetRt` na prispôsobenie traitu, takže telo každého scenára sa píše iba raz; `tokio`, `smol`, `std` a `compio` (na Linuxe navyše `monoio`) implementujú iba typy a adaptéry pre odosielanie a prijímanie; `hio` si pre špecializované vlákna a sieť zachováva samostatnú implementáciu a opätovne využíva iba konštanty a registračný register.
  - Životný cyklus: pri registrácii stabilného scenára sa vytvorí iba rukoväť runtime prostredia, bez otvárania soketov ani zakladania vlákien; po prvom vytvorení reťazca v `prep` sa opakovane využíva medzi jednotlivými spusteniami, pri deštrukcii sa pripojenia zatvoria a pracovné vlákna uvoľnia.
  - Detaily protokolu: hio pripojenie sa opäť využíva naprieč dávkami; na všetkých TCP soketoch je zapnuté `TCP_NODELAY`, používa sa plné `write_all`, EOF sa deteguje kontrolou `got == 0` s následným upratovaním a uzavretím.
- `fs`: 64MiB sekvenčné čítanie (bloky 1MiB), 4KiB náhodné čítanie (teplá page cache), 64MiB sekvenčný zápis (bloky 1MiB), otváranie a zatváranie súborov, 4×4KiB dávkový vektorový zápis, navyše na strane hio 4KiB Direct náhodné čítanie, 4KiB Direct náhodný zápis a Direct čítanie s vysokou hĺbkou fronty QD=16.
  - Konkurencia: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` a `hio_fs` sa porovnávajú na tom istom stroji.
  - Buffer a čistenie: buffery sa predalokujú mimo meracej slučky a znovu používajú medzi dávkami, zápisový cieľ sa explicitne `truncate`. Dočasné súbory sa odstraňujú cez RAII guard: zápisový cieľ sa uvoľní spolu s testovacím prípadom, zdieľané dátové súbory sa hromadne odstránia po skončení celého behu (vrátane unwindingu pri panic). `1m` a `4k` v názve scenára označujú veľkosť bloku; sekvenčné čítanie a sekvenčný zápis presunú po 64MiB.
- `req`: opätovné použitie dlhých spojení HTTP/1.1 a HTTPS, 16 súbežných požiadaviek a telo odpovede 64KiB.
  - Klienti: `hio::req`, asynchrónny `reqwest` na vysokej úrovni (`resp.bytes().await`) a nízkoúrovňový `hyper 1.x`; server je trvalý mimo meracích dávok, asynchrónni klienti nepadajú späť na blokujúce rozhrania.
  - Spravodlivosť: `hyper` má dve vetvy: jednoveršnú s tokio (`hyper-ct`) a štvorpracovnú viatevlovú (`hyper-mt`); obe používajú rovnaký slučový server, rovnaké opätovné využitie pripojení HTTP/1.1 a rovnaký poskytovateľ TLS (rustls + Graviola), pričom sú vypnuté session tickety. `reqwest` a `hyper` sa označujú samostatne, nezlučujú sa. Uvádza sa reálny čas na požiadavku (`ns_med`) a počet požiadaviek za sekundu; radky s veľkým telom odpovede sa hodnotia podľa priepustnosti v bajtoch.
- `tls`: úplný handshake TLS 1.3 (`tls/handshake_full`), handshake obnovenia relácie (`tls/handshake_resume`), 4KiB echo, 16MiB jednosmerný stream. `hio_tls` beží na `hio_tcp` a porovnáva sa s `tokio-rustls`; server používa samostatné vlákno a runtime, skupina úplného handshake má zakázané session tickety, v skupine obnovenia server vydáva ticket a klient znovu používa to isté úložisko relácie; echo a jednosmerný stream po vytvorení spojenia v prvej dávke znovu používajú teplé spojenie medzi dávkami, meria sa iba prenos a handshake sa nemieša do každého vzorku. Všetky sockety majú zapnuté `TCP_NODELAY`.
- `dns`: zásah statického záznamu, celoreťazcová loopback UDP query, 64 súbežných query s rovnakým menom a čistý codec microbenchmark. `hio_dns` sa porovnáva s minimalistickým základom `tokio`: scenár zásahu používa holý hashovací slovník ako dolnú hranicu, query scenár má vypnutú cache a meria iba skutočné náklady na kódovanie, odosielanie/prijímanie a dekódovanie; `dns/singleflight_64` overuje, že hio zlúči 64 čakateľov do jedného in-flight query, zatiaľ čo základ tokio odošle 64 datagramov. `dns/codec_encode_query` a `dns/codec_decode_reply_a4` používajú ten istý názov a ten istý packet so štyrmi A záznamami a porovnávajú zásobníkové kódovanie/dekódovanie `hio_dns` s `hickory-proto` 0.26. `hickory-resolver` by zaviedol druhý úplný asynchrónny DNS stack s úplne odlišnými predvolenými hodnotami cache/transport/single-flight, preto sa stále nezapája.
- `mock`: `hio_mock` full-chain echo regresia a chaos overhead násobok, bez konkurencie.

## Napojenie na benchmark

Trait je integračná plocha: synchrónne scenáre implementujú `SyncCase`, asynchrónne scenáre sa píšu raz na adaptéri `Drive` a inštancujú sa pre všetky runtim-y, knižnice kanálov implementujú podľa topológie `ChanLib` (blokujúce), `MpmcLib` (viac konzumentov) alebo spoločný `RtLib` (asynchrónne koncové body; blokujúce a `rt` matice zdieľajú jednu flavour). Konkurenčné knižnice sa selektujú podľa vlastností `bench-库名`; vlastnosť `bench` obsahuje všetky; `monoio` sa kompiluje iba pod vlastnosťou `bench-monoio` na Linuxe a nedostáva sa do závislostného grafu Darwin/Windows.

Rýchla iterácia na lokálnom stroji:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

Benchmarkový binárny súbor používa kompilačný profil `bench`: Cargo pre cieľ bench vynucuje `panic = "unwind"`, zatiaľ čo profil `release` používa `panic = "abort"`.

`--filter` filtruje podľa scény mena, `--imp` podľa implementačného mena – podreťazový filter, dajú sa skladať. Spustenie jedného implementu samostatne je užitočné s `sample` a `perf` profilovaním. `--exact` zmení oba na celoporeťové porovnanie: niektoré scéna mená sú predpony k partner scéne (`chan/rt_spsc_b100` a jej vynútené SC porovnanie `chan/rt_spsc_b100_sc`) – podreťazový filter vždy vyberie obe riadky, a procesové počty sa nedajú rozdeliť na riadky, takže iba celoporeťové porovnanie vyberie jediný riadok. `--sec` nastaví cieľové sekundy na jedno merané sample – akceptuje iba hodnoty 0.001 až 1, out-of-range sa ukončí chybou bez ticheho skrátenia; ak po filtrácii nebde žiadny merateľný prípad, ukončí sa s nenulovým kódom a navodí na širší `--filter`.

Súbor správy určený `--out` sa prepíše po každom dokončenom testovacom prípade; ak jeden prípad zamrzne, dokončené prípady zostanú v súbore a možno ich zlúčiť s výsledkami opakovaného behu podľa kategórií; úplnosť celého kola znamená iba normálne ukončenie, zberač však stále podľa exit kódu a fingerprintu registra rozhoduje, či sú výsledky použiteľné.

Vyhodnotenie a vykreslenie dokumentácie na jedno kliknutie (zoznam hostí je v exportovanom poli v `~/.config/action/bench.js`; pri samostatnom spustení s `--local` sa táto konfigurácia nepotrebuje):

```sh
./bench/suite/bench/bench.js                        # Všetky hostitele
./bench/suite/bench/bench.js --local                # Aktualizovať iba lokálny stroj (predvolene sa použije hostname)
./bench/suite/bench/bench.js --local c1             # Aktualizovať iba lokálnu vyrovnávaciu pamäť s menom c1 (alebo --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # Znova spustiť iba uvedené hostitele a zlúčiť s existujúcou vyrovnávacou pamäťou zvyšných hostiteľov
./bench/suite/bench/bench.js --local c1 --offline   # --offline možno kombinovať s ľubovoľným režimom; preskočí sa odoslanie do S3 a zachovajú sa existujúce odkazy na SVG
./bench/suite/bench/bench.js --render --offline     # Iba na základe vyrovnávacej pamäte nanovo vykresliť grafy a dokumentáciu
```

Každý host beží nezávisle: zlyhanie jedného hosta neovplyvní ostatné; zlyhaný host neprepiše aktuálnu správu starými výsledkami. Lokálna aktualizácia (`--local` / `--host`) predvolene zachová existujúce cache ostatných hostov a po dokončení vykreslenia spojí a zosumarizuje výsledky. Linuxové hosty predvolene používajú natívne `glibc` (`unknown-linux-gnu`) na kompiláciu a spustenie vyhodnotenia, aby sa vyhnuli vplyvu alokovateľa `musl` na dáta o prietoku. Ak existujú zlyhané hosty, skript po vykreslení vypíše príčiny zlyhania a skončí s nenulovým ukončovacím kódom.

## Procesové dôkazy

`./tool/perfAudit.js` zbiera dôkazy, ktoré mediánové hodnoty v steady-state nevedia odpovedať, výstup sa fixuje do `target/perf/<run_id>/<host>/`; pri ukončení alebo signáli sa dočasný adresár vymaže:

```sh
./tool/perfAudit.js hyperfine   # cold start: net/tcp_conn_rate a fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` prioritne používa `sync; echo 3 > /proc/sys/vm/drop_caches` ako `--prepare`; ak kernel odmietne, spadne na dlhší ohrev; `asm` zostaví artefakt `hio --bench audit_atomic` a následne pomocou `objdump` extrahuje strojový kód zadaného symbolu (cieľ je možné zmeniť cez `--package`/`--bench`/`--example`); `mca` predá ten istý symbol do `llvm-mca` na vytvorenie tabuľky úzkych miest; `strace` získa počet systémových volaní `epoll_wait`/`io_uring_enter`/`read`/`write` a pod. `--runs` sa overí ako kladné celé číslo, `--warmup` ako nezáporné celé číslo, `--symbol` po filtrovaní čiarkou musí nechať aspoň jeden symbol; výstupnú podsložku vytvorí iba skutočne spustený podpríkaz. Nástroj vyžaduje natívne kompilovanie na lokálnom stroji; pre vzdialené hostovateľe zatiaľ neexistuje jednotné smerovanie – skript je možné natívne spustiť na cieľovom stroji cez SSH (obaly pre spustenie, napr. `tool/testRun.js`, zatiaľ nie sú zapojené do `perfAudit.js`, neskôr sa pripoja).

## Na load nezávislé množstvo práce na jednotku

`./tool/insBench.js` s `perf stat` meria, koľko práce robí scéna, nie koľko času trvá: susedné procesy, turbo frekvencia a frekvenčný strop posúvajú `ns_med` o desiatky percent – počet inštrukcií zostane rovnaký. Na posúdenie „či zmena skutočne šetrí" sa používa ten, na „ako dlho čaká používateľ" sa používa `ns_med`.

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` pokrýva celý benchmarkový proces: zahrievanie, kalibrácia a meracie vzorky bežia na tom istom riadku, preto nástroj podľa štruktúry vzoriek `hio_bench` (`iter`, `lat_iter`, `retry_cnt`) rekonštruuje počet jednotiek skutočne spracovaných procesom a potom ich prepočíta na počet inštrukcií, cyklov, vetiev, nesprávnych predpovedí vetiev a L1 missov na správu (alebo na bajt, na operáciu). `--repeat` berie medián a uvádza variačný koeficient medzi opakovaniami; opakované meranie počtu inštrukcií pri rovnakom builde má veľmi malú variabilitu, medzi reláciami sa pre rôzny podiel kalibračných krokov objaví malá systematická odchýlka. `--base` necháva základ a aktuálny binárny súbor striedavo merať kolo po kole, čo je odolnejšie voči driftu ako jednorazové sekvenčné spustenie.

`--check` spustí zabudované samokontroly. Smer: `TypedSelect` je typová obálka `Select`; počet inštrukcií na jednotku v oboch riadkoch by mal byť v rámci tolerance konzistentný; po optimalizácii cesty prebudzovania selektora by mali počet inštrukcií aj počet cyklov klesať súčasne a v rovnakom smere ako zmena `ns_med`.

Benchmark filter výchozo používa podreťazové porovnanie a počty sú procesové – preto za raz sa dá merať iba jeden riadok: ak narazí na viac riadkov, nástroj automaticky retryuje s `--exact`; ak to stále nevyberie, vypíše chybu namiesto vyhladeného nesprávneho čísla. Príliš vysoký `perf_event_paranoid` tiež spôsobí chybové ukončenie – never ticho vráti 0.

## Metriky

Každý vstup najprv kalibruje počet iterácií, kým sa dávka nezaplní výberové okno, potom meria čas 15 vzoriek a hlási medián, mediánnu absolútnu odchýlku, P05, P95, ako aj P50 / P99 / P999 prahové latencie získané zo samostatného prieskumu 128 jednotlivých operácií; keď je jednotlivá operácia kratšia ako granulita hodinového signálu platformy, prieskum automaticky meria čas na dávke viacerých operácií a následne ho prepočíta, dávkové záznamy sa uvádzajú v `lat_iter`, čím sa zabraňuje kvantizácii nanosekundových operácií na 0. V scenároch s pevne stanovenou dávkou (napr. skenovanie celého súboru), kde nie je možné rozdeliť jednotlivé operácie, nahradí sa horný chod vzoriek celou dávkou a zachová sa kompletnosť polí (`lat_iter` je 0). Výkon sa uvádza v jednotkách `Work`: riadky s bajtmi poskytujú priepustnosť, riadky s správami poskytujú msg/s, riadky s operáciami nevytvárajú falošnú rýchlosť v bajtoch. Keď absolútna odchýlka vzorky presiahne medián o viac ako 10 %, alebo P95 presiahne 1,5-násobok mediánu (príležitostné zastavenia), opäť sa premeria najviac dve sady a vyberie sa tá s menšou rozptýlenosťou; počet opätovných meraní sa zaznamená v riadku, čím sa zabraňuje tomu, aby dočasné obsadenie zdieľaného stroja znečistilo súhrn. Ak je v rovnakom scenári registrovaných viac implementácií hio, súhrn sa porovnáva s najrýchlejšou z nich a s najlepším konkurentom. Pokrok sa zobrazuje na štandardný výstup chýb, štandardný vý zostáva čistý JSON pre zberač.

Právomoc k plánovaniu vlákien v scenároch s medzijadrovými blokujúcimi kanálmi patrí operačnému systému; rovnaká build môže stabilne spadať do dvoch rôznych režimov budenia, pričom medián jediného kola sa v dôsledku toho mení násobne. Rozdiel pod 2-násobok by sa nemal určiť na základe jedného kola; opakujte zber údajov alebo zvýšte `--sec` pred porovnaním.

${ ./bench/detail.md }
