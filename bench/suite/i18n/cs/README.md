# hio_bench

Benchmarkovací sada pro cross-runtime testování komponent hio. Všechny benchmarkové skupiny `buf`, `slab`, `queue`, `spawn` (včetně wake-upu cross-core gridu a offloadu blokování), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns` i `mock` jsou propojeny s implementací hio a porovnány se konkurenčními řešeními na stejném stroji.

Každý cílový host běží nativně na reálném hardwaru, nepoužívá se heterogenní simulátor: hosti s kompilační schopností kompilují a spouští lokálně, čistě runtime zařízení s `build: false` (např. `6t`) jsou křížově kompilována stavebním hostem zadaným v `build.js`, artefakty se distribuují na skutečný stroj a běží nativně. Výsledky se sbírají podle hosta do JSON, při sloučení se ověřuje deterministický otisk, nakonec se vykreslí do sekce výkonu v dokumentaci.

${ ./bench/overview.md }

## Slušnost a metadata

Každý řádek výsledku nese `meta`: verze implementační knihovny, kompilační vlastnosti, počet vláken runtime, spodní event reaktér (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), zda je zapnut Direct I/O, zda je zapnut SIMD, důvod vynechání a shrnutí skutečně platné hardwarové úrovně runtime `hio` — `meta.profile`.

Pokud jádro Linuxového hosta nepodporuje `io_uring` (např. Linux 4.9 na `6t`), běží všechna `hio` scénáře přes automatický fallback na `epoll`; `compio` a `monoio` se na tomto hosti vynechávají, což neovlivňuje otisk Linuxu. Vynechané řádky se nepodvádějí jako 0, v původním JSON je `meta.skip_reason`; detailní tabulka uvádí pouze skutečně změřené řádky, vynechané se do součtu nezapočítávají. Chyba odhalená až v průběhu runtime ztrácí také jen jeden řádek: když testovací příklad ve měřicím vlákně vyhodí výjimku (např. jádro odmítlo soket), bencmarkovací framework tuto panic chytí, označí celý řádek jako vynechaný s důvodem, zbývající řádky se změří do konce, sběr na více hostech se jednou chybou v prostředí neznehodnotí.

Řádky Direct I/O testují cílový adresář v době registrace: adresář zadaný v `HIO_BENCH_DIRECT_DIR` má prioritu a je exkluzivní, pokud není nastaven, postupně se zkoušejí systémový dočasný adresář, `/var/tmp` a aktuální adresář; selhání libéh z `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) znamená vynechání, nikdy se ticho nevrací na stránkovou cache s označením `direct = true`. `compio` na Linuxu má v poli `reactor` uvedeno `io_uring`.

`meta.profile` eviduje skutečně platné hodnoty z `Runtime::profile()` a `Runtime::cap()`, `preset` zaznamenává požadovanou úroveň samostatně. Pole zahrnují `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` a `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` a `poll_us`, `net_busy_poll_us`, `napi` a schopnostní bity `cap_sqpoll` / `cap_iopoll` / `cap_napi`. Jádro odmítnuté nebo degradované `SqPoll` / `IoPoll` / NAPI se projeví jako fallback s `interrupt` a `napi = false`, požadovaná hodnota se nepíše jako skutečný stav.

Uvnitř jednoho stroje se nejprve počítá zrychlení v skupině, kde jsou všechny parametry `direct`, počet vláken, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, capability bity, `sq_cap` a `max_blocking` identické; je zakázano dávat řádky Direct I/O a stránkové cache, single-thread a multi-thread nebo různé hardwarové úrovně do jednoho průměru.

Slučování napříč hosty dále agreguje podle hostově nezávislých záměrových klíčů (scénář, `direct`, počet vláken, `preset`, polling stratégia, NAPI a capability bity); `page_byte`, `sq_cap`, `max_blocking` platí pouze v lokálním fair-use klíči; proto i různá velikost stránky nebo hloubka prstence na různých hostech se sloučí do jednoho geometrického průměru a nerozdělí se na nesoučitatelné skupiny. Konkurenční řádky bez `profile` dědí skupinu výchozího `hio` řádku ve stejném scénáři, čímž se zachová platnost kontrolní skupiny; historická cache bez `meta` se samostatně zařadí do skupiny starých dat a nemíchá se s žádnou reálně změřenou úrovní. `reqwest` a `hyper` tvoří samostatné řádky, neslučují se do jednoho vysokohladinového/nízkohladinového klienta. Původní detaily uchovávají všechny řádky i metadata pro kontrolu podle podmínek.

### Hardwarové profily a srovnání NAPI

`net/tcp_echo_64b` kromě výchozího řádku `hio` registrová dalších tři explicitní srovnávací profily a jedno srovnání NAPI, všechna s nezávislými implementačními příponami, takže ID a semantika výchozích řádků se nemění a nezúčastňují se výchozího průměru:

- `hio-latency`: `.preset(ProfilePreset::Latency)`, zkrácení úseku časového kola a zúšení rozpočtu pro operace v průběhu; preset nederivuje režim opatování.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, zhlubší kriz a vyšší rozpočet in-flight operací.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, menší kriz a limit blokovacího poolu.
- `hio-napi`: čte detekovanou úroveň runtime, nastaví `napi = true` a určí rozpočet busy-poll soketu, o registraci NAPI se postává ovladač při skutečné stavbě. Měří se pouze na Linuxu, pokud jádro registraci přijme (`Runtime::profile().napi` je pravda); jinak se na řádku v `meta.skip_reason` zaznamená důvod a nezařadí se do detailní tabulky.

Uvedené srovnávací řádky se vedle výchozího řádku `hio` zobrazují v detailní tabulce; geometrický průměr v přehledu počítá jen výchozí řádky ve skupině s konkurencí, profilové a NAPI řádky se do výchozího průměru nemíchají.

Přehled nejdřív uvádí geometrický průměr poměru zrychlení pro všechny srovnatelné scénáře a kategorie, pak po scénářích vypisuje nejrychlejší implementaci hio, nejlepší konkurenci a mediány časů obou stran. Výsledky z jediného hostitele se explicitně označí měřeným hostitelem, nepřetvářejí se za souhrn více hostitelů.

NAPI je výchozí vypnuté, explicitní úroveň působí pouze na kontrolní řádky; výchozí `RuntimeBuilder::new()` stále používá úroveň `Balanced`. Nové kontrolní řádky změní otisk registru, při slučování výsledků je nutné na všech hostech spustit plné přeměření se stejnou stavební konfigurací.

## Scénáře

- `buf`: alokace a uvolnění (4 úrovně 64B–1MB), klonování handle, rozsahové zobrazení, zápis výplně. `hio_buf` se srovnává s `Vec` a `bytes`. Alokace, vyzvednutí z poolu, rozsahové zobrazení i klonování handle u `bytes`/`hio_buf` nepřenášejí bájty – reportuje se jen počet operací za sekundu; jen celobloková kopie `Vec` a zápis výplně reportují rychlost v bajtech.
- `slab`: registrace a odregistrování slotů a vyhledávání horkých klíčů. Hustý `Slab` z `hio_slab` se srovnává s `slab` bez generací; generovaný `GenSlab` a stránkový `PagedSlab` se dále srovnávají s `slotmap` s generacemi – náklady ochranné vrstvy samy o sobě a cena za generovou bezpečnost u konkurence jsou vidět zvlášť.
- `queue`: jednovláknový roundtrip, mezijádrový single-producer single-consumer a four-producer four-consumer fan-out. `SpscRing`, `MpmcRing`, `OneSpsc` s kapacitou 1024 se srovnávají s `ArrayQueue` z `crossbeam-queue`, SpscRing navíc s `rtrb`; neomezené segmentové `SpscSeg`, `MpmcSeg` se srovnávají s `SegQueue`. Mezijádrové scénáře mají 65 536 zpráv na dávku, měří se podle fixních dávek, jednorázový čas a tail-latency v tabulce jsou časy dané dávky, throughput je převeden na zpravy za sekundu. Mezijádrové dávky pouze dosouvají úlohy do trvalého pracovního poolu, vlákna se nebudují znovu.
- `spawn`: generování prázdné úlohy a setkání, yield roundtrip, hromadné generování 64 úloh, vzdálené probuzení přes mezijádrovou mřížku, jednotlivé i 64-souběžné odložení blokujícího. `hio_exec` se srovnává s `tokio` (jednovlákné i multivlákné), `smol`, `compio`, na Linuxu navíc `monoio`; `spawn/remote_wake` dosouvá `hio_mesh::Sharded` mezi čtyři trvalé shlíčky; `spawn/blocking_round` a `spawn/blocking_batch64` srovnávají `hio_exec::spawn_blocking` s `tokio::task::spawn_blocking`, obě strany si ponechávají výchozí šířku blocking poolu runtime (hio výchozí maximum 16, tokio výchozí 512). Multivlákný `tokio` řádek skrze `tokio::spawn` skutečně dosouvá hromadné úlohy do work-stealing pracovních vláken, nečeká marně v `LocalSet`.
- `timer`: zrušení po sestavení spánku, hromadné vypršení tisíců souběžných spánků, fast path timeoutu pro již hotové požadavky. Virtuální hodinové scénáře (`timer/fire_batch_virtual`, hio a tokio s pozastaveným časem) a reálné wall-clock scénáře (`timer/fire_batch`, zbývající runtime) používají různé ID scénáře, report je nerozumává do jednoho srovnání; batch count `Work::Op` (dávka × souběžnost) je konzistentní napříč všemi runtime.
- `sync`: nezávazná mutex, sdílené čtení a exkluzivní zápis rwlock, sémfor, oneshot, hranicové mpsc, ping-pong notifikace. `hio_sync` a `tokio::sync` se srovnávají každý na stejném stacku se svým runtime.
- `signal`: v každém kole se pošle jednorázový signál sám sobě a čeká se na doručení, měří se cesta jádrového doručení plus runtime probuzení. `hio_signal` používá `SIGUSR1`, `tokio::signal` používá `SIGUSR2`, obě handler mohou kointistovat v jednom procesu; scénář se registrová jen na Unixu.
- `chan`: kompletní blocking matice a asynchronní matice ve stejném stacku.
  - Blocking matice: kapacita 1, omezená 100, neomezená, pokrývá `spsc`, `mpsc` (1/2/4/8/16 producerů) a `mpmc` (2/4/8/16 symetrický fan-out), dále `select` (round-robin / náhodný / bias), vážený multiplex (`multiplex`), čekací skupina a asynchronní `oneshot`.
  - Konkurence: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; `hio_chan` je plně napojeno. Produceri a konsuméti blocking dávek běží v trvalém process-level pracovním poolu, uvnitř dávky se jen dosouvají úlohy.
  - Asynchronní matice `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, dále parkované řádky s kapacitou 1 `rt_spsc_park`, `rt_mpsc4_park` a kontrolní řádky s vynucenou asymetrií `rt_spsc_park_asym`, `rt_mpsc4_park_asym` (implementační název `hio-chan-asym`), throughput řádky s vynuceným SC `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc` (implementační název `hio-chan-sc`).
  - Pravidla výběru strany: při kapacitě `<= 256` používá `bounded_async` výchozí symetrické SC, `_asym` srovnání u zastavených řádků vynutí druhou stranu; `./tool/benchGuard.js` nastaví regresní práh podle mediánového poměru dvou skupin. `rt_select4_typed_rr` a `rt_select4_rr` mají stejný protokol a stejné parametry, jedinou změnou je výměna selektoru za `TypedSelect` (typová skořápka stejného tvaru jako `Select`), čímž se ověřuje, že typová skořápka nepřináší dodatečné náklady; `rt_*_local_b100` používá lokální koncové body `!Send` a jsou registrovány pouze v jednovlákňovém `HioCore`.
  - Konkurenční metodika: asynchronní endpointy `hio_chan` běží na `hio_exec`, `select` používá `SelectMode::Rr`, `multiplex` používá `Multiplex` se čtyřmi nezávislými ringy, `oneshot` používá nativní implementaci; spsc/mpsc `tokio` používá `tokio::sync::mpsc`, `rt_select4_rr` i `rt_multiplex4` jsou `tokio::select!` s rotujícím startem na čtyřech nezávislých kanálech (cancel-safe, bez ztráty zpráv), `rt_oneshot` používá `tokio::sync::oneshot`, `rt_mpmc4_b100` se vynechává, protože mpsc receiver nelze klonovat; `async-channel`, `kanal` a `crossfire` nemají nativní čtyřcestný asynchronní select/multiplex, odpovídající řádky používají skutečně čekající fair `select`, `rt_oneshot` řídí nezávislá odesílací úloha čekajícího receiveru, oneshot `async-channel`/`kanal` simuluje jednorázový handover pomocí `bounded(1)`.
- `net`: loopback TCP, UDP a Unix domain scénáře.
  - Scénáře: 64B echo, 64-souvislostní souběžné echo, 4KiB Layer-4 proxy, 64KiB pipeline stream, rychlost navazování spojení, UDP ping-pong, 64-packet UDP batch, `net/udp_managed_64` (srovnání managed pool receiver a klasického caller-buffer receiver na stejném loopback serveru), Unix domain echo a čtyřjádrová echo mřížka.
  - Konkurence: `std::net`, `tokio`, `smol`, `compio` (na Linuxu navíc `monoio`) a `hio_tcp`/`hio_udp`/`hio_uds`.
  - Jednovlákný model: jedno-spojené echo, Layer-4 proxy, UDP ping-pong, 64-packet UDP batch, rychlost navazování spojení (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) a dva pipeline streamy (`net/tcp_pipe_64k`, `net/uds_echo_64k`) — client i server úloha sdílí totéž runtime vlákno, v souladu s proti-život modely `tokio`/`smol`/`compio`, aby scheduling latency mezi-vláknenného probuzení nebyla započtena do přenosových nákladů. Hio řádek `net/udp_batch_64` používá pouze 1 vlákno, obě strany používají neblokující batch receive s yielding, nescházejí do driver park.
  - Dvěvlákenný model: echo pro 64 spojení (`net/tcp_echo_multi_64`) i `net/udp_managed_64` – v obou řádcích (managed i klasická varianta) se zachovává nezávislé serverové vlákno. U prvního hio pracuje se 2 vlákny (1 klient + 1 server), řádek `std` využívá trvalý pracovní pool: při prvním vstupu do testu se vlákna vytvoří podle počtu souběžných úloh a následně se mezi opakováními znovu používají. Měří se výhradně asynchronní model na jednom jádře, výsledky se nemíchají s modelem se stejným počtem jader.
  - Struktura implementace: `bench/suite/src/case/net/scene.rs` pomocí adaptérního traitu `NetRt` umožňuje popsat tělo každého scénáře jen jednou; `tokio`, `smol`, `std` a `compio` (na Linuxu navíc `monoio`) implementují pouze typy a adaptéry pro odesílání a příjem. `hio` si kvůli dedikovaným vláknům a gridu drží samostatnou implementaci a reutilizuje jen konstanty a registry.
  - Životní cyklus: při registraci stabilního scénáře se vytvoří pouze runtime handle, bez otevírání socketů ani zakládání vláken. Po prvním vytvoření spojení v `prep` se spojení mezi opakováními znovu používá; při destrukci se spojení uzavře a pracovní vlákna se uvolní.
  - Detaily protokolu: spojení hio se opakovaně využívají napříč dávkami; u všech TCP socketů je zapnuto `TCP_NODELAY`; psaní probíhá plným `write_all`; EOF se kontroluje podmínkou `got == 0` a následně se provádí čištění a uzavření.
- `fs`: 64MiB sekvenční čtení (1MiB bloky), 4KiB náhodné čtení (hřející page cache), 64MiB sekvenční zápis (1MiB bloky), open/close soubor, 4×4KiB batch vektorový zápis, dále na hio straně 4KiB Direct náhodné čtení, 4KiB Direct náhodný zápis a QD=16 high-queue-depth Direct čtení.
  - Konkurence: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` a `hio_fs` srované na stejném stroji.
  - Buffery a úklid: buffery se předalokují mimo měřicí smyčku a reuses napříč dávkami, cíl zápisu se explicitně `truncate`uje. Dočasné soubory maže RAII guard: cíl zápisu se uvolní s testovacím příkladem, sdílený datový soubor se smaže po celém běhu (včetně panic unwindu). `1m` a `4k` v názvech scénářů označují délku bloku; sekvenční čtení i zápis přesunou 64MiB.
- `req`: HTTP/1.1 i HTTPS keep-alive spojení, 16 souběžných requestů a 64KiB response body.
  - Clienti: `hio::req`, vysokohladinový asynchronní `reqwest` (`resp.bytes().await`) a nízkohladinový `hyper 1.x`; server běží trvale mimo měřicí dávku, asynchronní client se nevrací na blocking rozhraní.
  - Spravedlnost: `hyper` má dva řádky – jednovláknový tokio (`hyper-ct`) a čtyřpracovníkový vícevláknový (`hyper-mt`) – oba používají se `hio`/`reqwest` stejný zpětný smyčkový server, stejné opětovné používání spojení HTTP/1.1 a stejný poskytovatel TLS (rustls + Graviola) s deaktivovanými session tickety; `reqwest` a `hyper` jsou označeny samostatně a neslučují se. Uveden je zeďový čas na požadavek (`ns_med`) i počet požadavků za sekundu; řádky s velkými odpovědními těly se vyhodnocují podle bytové propustnosti.
- `tls`: TLS 1.3 kompletní handshake (`tls/handshake_full`), session resumption handshake (`tls/handshake_resume`), 4KiB echo, 16MiB unidirectional stream. `hio_tls` běží na `hio_tcp` a srovnává se s `tokio-rustls`; server používá nezávislé vlákno i runtime, v plném handshake skupině jsou session tickets vypnuté, v resumption skupině server vydá ticket a client reuses stejné session storage; echo i unidirectional stream po první dávce naváží spojení a dále ho reuses napříč dávkami, měří se pouze přenos, handshake se nemíchá do každého vzorku. Všechny sokety mají zapnutý `TCP_NODELAY`.
- `dns`: hit statického záznamu, loopback UDP full-path dotaz, 64 souběžných dotazů se stejným jménem a čistý codec microbenchmark. `hio_dns` se srovnává s minimální `tokio` baseline: hit scénář používá surovou hash tabulku jako dolní hranici, query scénář má cache vypnutou, měří se pouze skutečné náklady na enkódování, send/receive a dekódování; `dns/singleflight_64` ověřuje, že hio sloučí 64 čekatelů do jednoho in-flight dotazu, tokio baseline odešle 64 datagramů. `dns/codec_encode_query` i `dns/codec_decode_reply_a4` používají stejné jméno i stejnou zprávu se čtyřmi A záznamy, srovnávají on-stack codec `hio_dns` s `hickory-proto` 0.26. `hickory-resolver` by zaváděl druhý kompletní asynchronní DNS stack s odlišnými defaulty cache/transport/singleflight, proto se stále nenapojuje.
- `mock`: celá cesta echo regres `hio_mock` a multiplikátor chaosu, bez konkurence.

## Napojení benchmarků

Trait je rozhraním pro napojení: synchronní scénáře implementují `SyncCase`, asynchronní scénáře se napíší jednou na `Drive` adaptéru a instanciují se pro všechny runtime; channel knihovny implementují dle topologie `ChanLib` (blocking), `MpmcLib` (více konzumentů) nebo společný `RtLib` (asynchronní endpoint, blocking i `rt` matice sdílí jeden flavour). Konkurence se stříhá samostatně přes `bench-název-knihovny` feature, feature `bench` obsahuje vše; `monoio` se kompiluje pouze pod Linux `bench-monoio` feature, nezařazuje se do závislostí Darwin/Windows.

Rychlá iterace na lokálním hostiteli:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

Bencmarkovací binárka používá `bench` kompilační profil: Cargo pro bench cíl vynutí `panic = "unwind"`, profil `release` používá `panic = "abort"`.

`--filter` filtruje podle názvu scénáře, `--imp` podle názvu implementace jako podřetězec, lze kombinovat. Samostatné spuštění jedné implementace usnadňuje kombinaci s `sample`, `perf` profilaží. `--exact` změní obojí na celkový řetězcový ekvivalence: některé názvy scénářů jsou prefixem sourozených scénářů (`chan/rt_spsc_b100` a jeho vynucený SC srovnávací `chan/rt_spsc_b100_sc`), podřetězcový filtr vždy vybere oba řádky, procesní counting se nenechá rozestřít na řádky, jen celkový match vybere jeden řádek. `--sec` nastaví cílovou délku jednoho měřicího vzorku v sekundách, přijímá jen hodnoty 0.001 až 1, out-of-range se ukončí chybou bez tichého ořezání; po filtrování bez žádných měřitelných příkladů se rovněž ukončí nenulovým kódem s radou rozšířit `--filter`.

Soubor reportu zadaný `--out` se přepíše po každém dokončeném testovacím příkladu, při zamrznutí jednoho příkladu zůstanou dokončené v souboru a sloučí se s výsledky přeběhu dle kategorie; jen běžný exit signalizuje kompletnost celého kola, kolektor stále posuzuje použitelnost podle exit kódu a otisku registru.

Benchmarkování a renderování dokumentace na jedno kliknutí (seznam hostitelů je v exportovaném poli v `~/.config/action/bench.js`; při samostatném spuštění `--local` se tato konfigurace nepoužívá):

```sh
./bench/suite/bench/bench.js                        # Všechny hostitele
./bench/suite/bench/bench.js --local                # Aktualizovat pouze místního hostitele (výchozí: hostname)
./bench/suite/bench/bench.js --local c1             # Aktualizovat pouze místní mezipaměť s názvem c1 (nebo --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # Přespustit pouze zadané hostitele a sloučit s existujícími mezipaměťmi ostatních hostitelů
./bench/suite/bench/bench.js --local c1 --offline   # --offline lze kombinovat s libovolným režimem; přeskočí nahrání do S3 a zachová stávající odkazy na SVG
./bench/suite/bench/bench.js --render --offline     # Pouze znovu vykreslit grafy a dokumentaci na základě mezipaměti
```

Každý hostitel běží nezávisle: selhání jednoho neovlivní ostatní, selhavý hostitel nepřepíše aktuální zprávu starými výsledky; částečná aktualizace (`--local` / `--host`) ve výchozím nastavení zachová existující mezipaměti ostatních hostitelů a po dokončení renderování sloučí souhrn. Hostitelé Linux používají výchozí nativní `glibc` (`unknown-linux-gnu`) pro kompilaci a spuštění benchmarků, aby se předešlo vlivu alokátoru `musl` na data o propustnosti. Pokud se vyskytnou selhávající hostitelé, skript po dokončení renderování vypíše příčiny selhání a ukončí se nenulovým kódem.

## Procesní důkazy

`./tool/perfAudit.js` sbírá důkazy, které steady-state medián neodpoví, výstup je pevně do `target/perf/<run_id>/<host>/`, při ukončení nebo signálu se uklidí dočasné adresáře:

```sh
./tool/perfAudit.js hyperfine   # cold start: net/tcp_conn_rate a fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` přednostně používá `sync; echo 3 > /proc/sys/vm/drop_caches` jako `--prepare`; pokud jádro operaci odmítne, přejde na delší zahřívání. `asm` po sestavení artefaktu `hio --bench audit_atomic` pomocí `objdump` extrahuje strojový kód zadaných symbolů (cíl lze změnit pomocí `--package`/`--bench`/`--example`); `mca` předává stejný symbol nástroji `llvm-mca`, který vypíše tabulku úzkých míst; `strace` počítá systémová volání, jako jsou `epoll_wait`/`io_uring_enter`/`read`/`write`. `--runs` se ověřuje jako kladné celé číslo, `--warmup` jako nezáporné celé číslo a po filtrování podle čárek musí `--symbol` ponechat alespoň jeden symbol; příslušné výstupní podadresáře vytvářejí pouze skutečně spuštěné dílčí příkazy. Nástroj vyžaduje nativní kompilaci na místním počítači; pro vzdálené hostitele zatím neexistuje jednotné směrování, tento skript však můžete sami spustit nativně na cílovém počítači přes SSH (spouštěcí obaly, jako je `tool/testRun.js`, zatím nejsou napojeny na `perfAudit.js`; napojení bude doplněno později).

## Na load nezávislé na jednotku práce

`./tool/insBench.js` přes `perf stat` počítá kolik práce dělá jeden scénář, ne kolik času trvá: sousední procesy, turbo boost a frekvenční limit posouvají `ns_med` o desítky procent, instrukce se nezmění. Proto pro rozhodování „zda změna opravdu šetří" se používá tento, pro „jak dlouho uživatel čeká" teprve `ns_med`.

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` pokrývá celý bencmarkovací proces: warmup, kalibrace i měřené vzorky běží na stejném řádku, proto tool rekonstruuje skutečný počet zpracovaných jednotek podle vzorkovací struktury `hio_bench` (`iter`, `lat_iter`, `retry_cnt`) a převede na instrukce, periody, branchy, branch mispredikce a L1 miss na zprávu (nebo na byte, na operaci). `--repeat` bere median a uveďe koeficient variace mezi opakováními; u stejné stavební konfigurace má měření počtu instrukcí velmi malou variaci, mezi sesuvání se liší o malý systémový posun kvůli různému poměru kalibrační schody. `--base` střídá měření baseline a aktuálního binárního souboru každé kolo, což je odolnější vůči driftu než single-run sekvence.

`--check` spustí vestavěnou sebevalidaci. Směr: `TypedSelect` je typová obalovka `Select`; počet instrukcí na jednotku u obou řádků by se měl v rámci tolerance shodovat; po optimalizaci cesty probuzení selektoru by se počet instrukcí i cyklů měl snižovat srovnatelně a ve stejném směru jako změna `ns_med`.

Filtrace benchmarků výchozí používá shodu podřetězce a počítání se vztahuje na celý proces, takže najednou lze změřit jen jednu řádku: pokud se shodou trefí více řádků, nástroj automaticky přepne na `--exact` a chybu hlásí až tehdy, když se stále nepodaří vybrat jednu, nikoli tím, že vrátí chybný zředěný počet. Při příliš vysoké hodnotě `perf_event_paranoid` se rovněž ukončí s chybou a nevrátí mlčky 0.

## Metriky

Každý záznam nejdřív zkálíruje počet iterací do zaplnění vzorkovacího okna jednou dávkou, pak zmerí 15 vzorků a v zprávě uvádí medián, medián absolutních odchylek, P05, P95 a tail latence P50 / P99 / P999 ze 128 samostatných detekcí jedné operace. Je-li operace kratší než rozlišení hodin platformy, detekce automaticky měří přes několik operací v dávce a přepočítává; velikost dávky se zapíše do `lat_iter`, aby se předešlo kvantizaci nanosekundových operací na 0. U pevnodávkových scénářů (např. sken celého souboru), kde se operace nedá rozdělit, nahrazuje se horní tail vzorků celé dávky a pole zůstávají kompletní (`lat_iter` je 0). Propustnost se vykazuje v jednotkách `Work`: bytové řádky uvádějí přenos, zpravové řádky msg/s, operační řádky se nedoplní fiktivním bytovým tempem. Překročí-li absolutní odchylka vzorků 10 % mediánu nebo P95 přesáhne 1,5× medián (příležitostné zdržení), provede se nejvýce dvě opakovaná měření a přijme se méně disperzní skupina; počet opakování se zaznamená do řádku, aby se zabránilo kontaminaci souhrnu chwilovým obsazením sdíleného stroje. Je pro stejný scénář registrováno více implementací hio, souhrn vezme nejrychlejší a porovná s nejlepším konkurentem. Průběh běhu jde na standardní chybový výstup, standardní výstup zůstává čistý JSON pro sběrače.

Práva nad rozvrhování vláken u scénářů s cross-core blokovacím kanálem drží operační systém; stejný build se může stabilně usadit do dvou různých režimů buzení a medián jednoho kola se tím mění násobkově. Rozdíl pod 2× není vhodné vyhodnocovat na základě jednoho kola – opakujte sběr nebo zvýšte `--sec` a teprve pak srovnávejte.

${ ./bench/detail.md }
