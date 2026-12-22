# hio_bench

Скуп за референтно тестирање hio компонента преко различитих времена извршавања. Све групе референтних тестова — `buf`, `slab`, `queue`, `spawn` (укључујући међујезгарно бужњење мреже и исклањање блокирања), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns`, `mock` — прикључене су hio имплементацији и упоређене са конкурентима на истом систему.

Svaka ciljna mašina radi nativno na pravom hardveru, bez heterogenog emulisanja: mašine sa mogućnošću kompajliranja kompajriraju i izvršavaju na licu mesta, čisti runtime uređaji (npr. `6t`) sa `build: false` se prekrižno kompajriraju na build mašini koju navede `build.js`, a artefakti se distribuiraju na stvarne mašine gde se nativno izvršavaju. Rezultati se prikupljaju po mašinama u obliku JSON-a, pri spajanju se validira deterministički otisak, a na kraju se renderuje u performansu sekciju dokumenta.

${ ./bench/overview.md }

## Фејр плас и метаподаци

Svaka vrsta rezultata nosi `meta`: verzija implementacione biblioteke, kompajlacione funkcionalnosti, broj runtime nitova, donji nivo event reaktora (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), da li je Direct I/O, da li je SIMD, razlog skoka, kao i sažetak stvarno važećeg hardverskog profila `hio` runtime-a, `meta.profile`.

Linux mašine čiji kernel ne podržava `io_uring` (npr. `6t` sa Linux 4.9) — svi `hio` scenariji se automatski izvode preko `epoll` fallbacka; `compio` i `monoio` se na toj mašini skace, što ne utiče na Linux otisak. Preskočene linije se ne lažno predstavljaju kao 0, u sirovom JSON-u nosi se `meta.skip_reason`; detaljna tabela navodi samo stvarno izmerene linije, preskočene ne učestvuju u agregaciji. Neispravnosti otkrivene tek u runtime fazi takođe koštaju samo jednu liniju: kada case ubaci panic u merenom nitu (npr. kernel odbija soket), benchmark okvir hvata taj panic, celu liniju beleži kao preskočenu sa razlogom, a ostale linije nastavljaju da se mere; višeznačka prikupljana se ne poništava zbog jednog problemskog okruženja.

Direct I/O linije se u fazi registracije stvarno mere na ciljnoj direktoriji: direktorija koju navede `HIO_BENCH_DIRECT_DIR` ima prioritet i isključivost; kada nije postavljena, redom se probaju sistemski privremeni direktorijum, `/var/tmp` i tekući direktorijum; ako bilo koje od `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) ne uspe, skace se — nikada se tiho ne fallback-uje na page cache a da se i dalje označi `direct = true`. `compio` na Linux-u nosi `io_uring` u polju `reactor`.

`meta.profile` бележи стварно важеће вредности које извештавају `Runtime::profile()` и `Runtime::cap()`; `preset` одвојено бележи захтевани профил. Поља обухватају `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` и `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` и `poll_us`, `net_busy_poll_us`, `napi`, као и битове капабилности `cap_sqpoll` / `cap_iopoll` / `cap_napi`. Кернел одбија или деградира `SqPoll` / `IoPoll` / NAPI — тада се појављује као fallback `interrupt` и `napi = false`, не уписује захтевану вредност као чињеницу.

U jednoj mašini, ubrzanje se prvo računa unutar grupa gde su `direct`, broj nitova, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, sposobnosni bitovi, `sq_cap` i `max_blocking` svi identični; zabranjeno je mešati Direct I/O i page cache, jednonitno i višeditno, ili linije iz različitih hardverskih profila u istom proseku.

Agregacija preko više mašina se zatim spaja po namernim ključevima nezavisnim od mašine (scenarij, `direct`, broj nitova, `preset`, polling strategija, NAPI i sposobnosni bitovi); `page_byte`, `sq_cap` i `max_blocking` važe samo u lokalnom fer ključu; tako da se mašine sa različitim veličinama stranica ili dubinom prstena mogu spojiti u jednu geometrijsku sredinu, a da se ne razgrade na više nekompatibilnih grupa. Konkurentne linije bez `profile` prate grupaciju isto-scenarijskih podrazumevanih `hio` linija, čime se kontrolna grupa i dalje održava; potpuno bez `meta` istorijske keš vrednosti se zasebno svrstavaju u grupu starih podataka, bez mešanja sa stvarno izmerenim profilima. `reqwest` i `hyper` ostaju zasebne linije, ne spajaju se u isti visokorak/niskorak klijent. Sirovi detalji čuvaju sve linije i metapodatke, radi daljih provjera po uslovima.

### Хардверски профили и NAPI поређење

Поред подразаумског `hio` реда за `net/tcp_echo_64b`, регистрована су три експлицитна профила-поређења и једно NAPI поређење, сва са засебним имплементационим суфиксом, тако што се ID и семантика постојећег подразаумског реда не мењају и не улазе у подразаумски просек:

- `hio-latency`: `.preset(ProfilePreset::Latency)`, skraćivanje stepenica vremenskog točka i stišavanje budžeta za operacije u toku; preset ne generiše polling režim.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, продубљивање дубине прстена и повећање буџета у току.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, смањење дубине прстена и горње границе блокирајућег пола.
- `hio-napi`: čitajući profil runtime-a, postavlja `napi = true` i daje socket busy-poll budžet; driver u stvarnoj build fazi registruje NAPI. Meri se samo na Linux-u i samo kada kernel prihvati registraciju (`Runtime::profile().napi` je tačno); u suprotnom se linija beleži sa `meta.skip_reason` i ne ulazi u detaljnu tablu.

Горенаведене редове-поређења приказују се раме-уз-раме са подразаумским `hio` редом у табели детаља; геометарска средња у прегледу броји само подразаумске редове из исте групе са конкуренцијом, профили-поређења и NAPI редови се не мешају са подразаумским просеком.

Преглед прво даје геометарско средње убрзање за све упоредиве сцене и класе, затим по свакој сцени наводи најбржу hio имплементацију, најбољу конкуренцију и медијанско трајање обема. Резултат са једине машине експлицитно означава измерену мајстину, не маскира се као вишемашина агрегат.

NAPI je podrazumevano isključen, eksplicitni profili važe samo za kontrolne linije; podrazumevani `RuntimeBuilder::new()` i dalje ide kroz `Balanced` profil. Dovere kontrolne linije menjaju otisak registra, pa pri spajanju rezultata treba na svim mašinama ponovo pokretati pun set uz istu build.

## Сценарији

- `buf`: алокација/ослобађање (4 величине од 64B до 1MB), клонирање хендла, регионалне вијувови, write-fill. `hio_buf` се пореди са `Vec` и `bytes`. Алокација, узимање из пула, регионалне вијувови и клонирање хендла `bytes`/`hio_buf` не пребацују бајтове, пријављује се само број операција по секунди; само `Vec` блок копирање и write-fill пријављују брзину у бајтовима.
- `slab`: регистрација/дерегистрација слотова и претрага врућих кључева. Густа `Slab` из `hio_slab` се пореди са `slab` без generational провере; generational `GenSlab` и page-based `PagedSlab` се одвојено пореде са `slotmap` који такође врши generational проверу — тако се одвојено види сопствена цена заштитног слоја и цена коју конкуренција плаћа за generational безбедност.
- `queue`: jednonitni round-trip, prejemu jednog proizvodjača-jednog potrošača i četiri-proizvodjača-četiri-potrošača fanout. `SpscRing`, `MpmcRing`, `OneSpsc` kapaciteta 1024 se poredi sa `crossbeam-queue` `ArrayQueue`; jednog proizvodjača-jednog potrošača prsten se dodatno poredi sa `rtrb`; neograničeni segmentni `SpscSeg`, `MpmcSeg` se poredi sa `SegQueue`. Prejemu scenariji nose po 65536 poruka po batch-u, tajming je fiksno po batchu, jednorazno trajanje i tail latency u tabeli su trajanje tog batcha, throughput je preveden u poruke po sekundi. Prejemu batchovi samo šalju zadatke u permanentni worker pool, ne regrade nitove.
- `spawn`: generisanje i sinkronizacija praznog taska, yield round-trip, batch generisanje 64 taska, prejemu mrežno remote budjenje, jednostruko i 64-parallel blokiranje otpuštanje. `hio_exec` se poredi sa `tokio` (jednonitno i višeditno), `smol`, `compio`; na Linux-u i `monoio`; `spawn/remote_wake` se rotira kroz četiri permanentna shard-a preko `hio_mesh::Sharded`; `spawn/blocking_round` i `spawn/blocking_batch64` koriste `hio_exec::spawn_blocking` naspram `tokio::task::spawn_blocking`, obe strane čuvaju default blocking pool širinu (hio default limit 16, tokio default 512). Višeditni `tokio` linije preko `tokio::spawn` stvarno šalju batch taskove na work-stealing radne nitove, a ne samo kruže u `LocalSet`.
- `timer`: otkaži nakon sleep postavljanja, hiljade paralelnih sleep-ova koji istovremeno isteku, timeout fast-path za već spremne zahteve. Virtuelni clock scenariji (`timer/fire_batch_virtual`, hio i tokio sa pauziranim vremenom) i stvarni wall-clock scenariji (`timer/fire_batch`, ostali runtime-ovi) koriste različite scenarijske ID-jeve, izveštaj ne stavlja dva sata u isto poređenje; `Work::Op` batch brojač (batch × paralelnost) ostaje konzistentan na svim runtime-ovima.
- `sync`: бесспорни mutex, rw-lock shared read и exclusive write, semaphore, oneshot, ограничен mpsc, notify ping-pong. `hio_sync` и `tokio::sync` се пореде stack-to-stack, сваки са својим runtime-ом.
- `signal`: сваки круг шаље један сигнал самом себи и чека испоруку, мере се кернел-спроведба + runtime буђење. `hio_signal` користи `SIGUSR1`, `tokio::signal` користи `SIGUSR2`; оба хендлера коекзирају у истом процесу; сцена је регистрована само на Unix-у.
- `chan`: blokirajuća puna matrica i async matrica na istom stacku.
  - Blokirajuća matrica: kapacitet 1, ograničeno 100, neograničeno, pokriva `spsc`, `mpsc` (1/2/4/8/16 proizvodjača) i `mpmc` (2/4/8/16 simetrični fanout), plus `select` (round-robin/slučajno/prijašnjen), ponderisani multiplex (`multiplex`), wait-grupa i async `oneshot`.
  - Konkurencija: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; `hio_chan` je kompletno povezano. Proizvodjač/potrošač blokirajućeg batcha su permanentni process-level worker pool-ovi, unutar batcha se samo šalju zadaci.
  - Async matrica `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, plus kapacitet-1 park linije `rt_spsc_park`, `rt_mpsc4_park` i forsirano asimetrične kontrolne linije `rt_spsc_park_asym`, `rt_mpsc4_park_asym` (implementaciono ime `hio-chan-asym`); throughput linije sa forsiranim SC kontrolom `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc` (implementaciono ime `hio-chan-sc`).
  - Правила бирања стране: за капацитет `<= 256` `bounded_async` подразумевано користи симетричан SC, контрола `_asym` стационарне линије присиљава супротну страну; `./tool/benchGuard.js` користи два сета медијанских односа за постављање прага регресије. `rt_select4_typed_rr` и `rt_select4_rr` деле исти протокол и исте параметре, јединствена разлика је замена селектора са `TypedSelect` (изоморфни типски омотач у односу на `Select`), што служи за потврду да типски омотач не уноси додатно оптерећење; `rt_*_local_b100` користи `!Send` локалне тачке, регистроване искључиво на једнитредној `HioCore`.
  - Konkurentna metodologija: `hio_chan` async endpoint-ovi rade na `hio_exec`, `select` koristi `SelectMode::Rr`, `multiplex` koristi četiri nezavisna prstena `Multiplex`, `oneshot` koristi nativnu implementaciju; `tokio` spsc/mpsc koristi `tokio::sync::mpsc`, `rt_select4_rr` i `rt_multiplex4` su četiri nezavisna kanala sa rotiranim početkom `tokio::select!` (cancellation-safe, bez gubitka poruka), `rt_oneshot` koristi `tokio::sync::oneshot`, `rt_mpmc4_b100` se skace jer mpsc primljivač nije klonabilan; `async-channel`, `kanal` i `crossfire` nemaju nativni četvoroputni async select/multiplex, njihove odgovarajuće linije koriste stvarno suspendovan fer `select`, `rt_oneshot` pokreće nezavisni send task dok receiver čeka suspendovan, `async-channel`/`kanal` oneshot koristi `bounded(1)` za simulaciju jednog ručnog.
- `net`: loopback TCP, UDP i Unix domain scenariji.
  - Scenariji: 64B eho, 64-konekcije parallel eho, 4KiB četvoroslojni proxy, 64KiB pipe stream, connection establishment rate, UDP ping-pong, 64-paketni UDP batch, `net/udp_managed_64` (na istom loopback serviseru poredi managed pool receive i klasični caller-buffer receive), Unix domain eho i četvorogenerirni eho mreža.
  - Konkurencija: `std::net`, `tokio`, `smol`, `compio` (na Linux-u i `monoio`) i `hio_tcp`/`hio_udp`/`hio_uds`.
  - Jednonitni model: jednog konekcije eho, četvoroslojni proxy, UDP ping-pong, 64-paketni UDP batch, connection establishment rate (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) i dva pipe stream-a (`net/tcp_pipe_64k`, `net/uds_echo_64k`) dele isti runtime nit za klijentski i servisni task, u skladu sa `tokio`/`smol`/`compio` peer modelom, da se prejemu budjenje ne bi ušlo u trošak prenosa. `net/udp_batch_64` hio linija koristi samo 1 nit, obe strane koriste non-blocking batch receive plus yield, ne ulazi u driver park.
  - Двонитни модел: редови за управљани/класични режим са 64 повезања еха (`net/tcp_echo_multi_64`) и `net/udp_managed_64` задржавају независне серверске нити; hio у првом случају ради са 2 нити (1 клијентска + 1 серверска), а `std` ред користи стални радни пул — нити се стварају при првом уласку у тест у складу са бројем истовремених задатака, а затим се поново користе у наредним понављањима. Мери се само асинхрони модел на једном језгру и не меше се са моделима истог броја језгара.
  - Структура имплементације: `bench/suite/src/case/net/scene.rs` користи `NetRt` адаптер trait тако да се сваки сценарио пише само једном; `tokio`, `smol`, `std`, `compio` (на Linux-у постоји и `monoio`) имплементирају само типове и адаптере за пријем/слање; `hio` због посвећених нити и мреже задржава засебну имплементацију и поново користи само константе и регистар.
  - Животни циклус: при регистрацији стабилног сценарија ствара се само руковаљач времена извршавања, без отварања сокета или стварања нити; након првог `prep`-а веза се успоставља и поново користи у наредним понављањима, а при уништавању затварају се везе и враћају радне нити.
  - Детаљи протокола: hio везе се поново користе између серија, на свим TCP соковима укључен је `TCP_NODELAY`, слати се комплетно `write_all`, EOF се детектује провером `got == 0` уз чишћење и затварање.
- `fs`: 64MiB sequencijsko čitanje (1MiB blokovi), 4KiB nasumično čitanje (topli page cache), 64MiB sequencijsko pisanje (1MiB blokovi), otvoreni/zatvoreni fajlovi, 4×4KiB batch vector write, plus hio strana: 4KiB Direct nasumično čitanje, 4KiB Direct nasumično pisanje i QD=16 high-queue-depth Direct čitanje.
  - Konkurencija: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` i `hio_fs` na istom hardveru.
  - Buffering i čišćenje: bufferi se prealociraju izvan tajming petlje i reuse-uju se preko batcheva, write ciljevi se eksplicitno `truncate`. Privremeni fajlovi briše RAII guard: write ciljevi se oslobađaju sa case-om, shared data fajlovi se brišu na kraju celog run-a (uključujući panic unwind). `1m`, `4k` u imenima scenarija označavaju dužinu bloka; sequencijsko čitanje i pisanje svakom prenose 64MiB.
- `req`: HTTP/1.1 i HTTPS keep-alive reuse, 16 paralelnih zahteva i 64KiB response telo.
  - Klijenti: `hio::req`, visokoraki async `reqwest` (`resp.bytes().await`) i niskoraki `hyper 1.x`; server je permanentan izvan tajming batcha, async klijenti ne fallback-uju na blokiranje.
  - Правичност: `hyper` има два реда — tokio једнонитни (`hyper-ct`) и вишенитни са 4 радника (`hyper-mt`) — и користи исти повратни сервер, исту поновну употребу HTTP/1.1 веза и исти TLS провајдер (rustls + Graviola) са онемогућеним session ticket-овима, заједно са `hio`/`reqwest`; `reqwest` и `hyper` наводе се одвојено и не спајају се. Пријављују се реално време по захтеву (`ns_med`) и број захтева у секунди; редови са великим тијелом одговора статистички се воде по бајтовском проток.
- `tls`: TLS 1.3 pun handshake (`tls/handshake_full`), session resumption handshake (`tls/handshake_resume`), 4KiB eho, 16MiB unidirekcionalni stream. `hio_tls` radi na `hio_tcp` u poređenju sa `tokio-rustls`; server koristi nezavisan nit i runtime, pun handshake grupi se isključuje session ticket, resumption grupi server emituje ticket a klijent reuse-uje istu session store; eho i unidirekcionalni stream reuse-uju top konekciju nakon prvog batcha, tajmera se samo transport, handshake ne ulazi u svaku sampling. Svi soketi imaju `TCP_NODELAY`.
- `dns`: staticke record hit, loopback UDP puni put query, 64-parallel isti-naziv query i čisti encode/decode microbenchmark. `hio_dns` se poredi sa minimalnim `tokio` bazom: hit scenarij koristi goli hash table za donju granicu, query scenarij isključuje keš, meri samo stvarni encode, send/receive i decode trošak; `dns/singleflight_64` validira da hio spaja 64 čekalaca u jedan in-flight query, dok tokio baza šalje 64 datagrama. `dns/codec_encode_query` i `dns/codec_decode_reply_a4` koriste isti naziv i isti four-A-record poruku, poredi `hio_dns` stack encode/decode sa `hickory-proto` 0.26. `hickory-resolver` bi uveo drugi kompletan async DNS stack sa drugačijim default keš/transport/singleflight vrednostima, pa se ne povezuje.
- `mock`: `hio_mock` пун-ланац echo регресија и хаотска overhead множ, без конкуренције.

## Интегрисање у комплет

trait je interfacing sloj: sync scenariji implementiraju `SyncCase`, async scenariji se jednom pišu na `Drive` adapteru i instanciraju na svim runtime-ovima; kanal biblioteke implementiraju `ChanLib` (blokirajuće), `MpmcLib` (višeg potrošača) ili zajednički `RtLib` (async endpoint-ovi, blokirajuća i `rt` matrica dele isti flavour). Konkurencija se krase preko `bench-libime` feature, `bench` feature obuhvata sve; `monoio` se kompajlira samo na Linux `bench-monoio` feature, ne ulazi u Darwin/Windows zavisnosni graf.

Брза итерација на локалној машини:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

Benchmark binarna koristi `bench` compile profil: Cargo forsira `panic = "unwind"` za bench targete, dok `release` profil koristi `panic = "abort"`.

`--filter` филтрира по имену сцене, `--imp` филтрира по имену имплементације, оба су substring филтери и могу се комбиновати. Покрећење једне имплементације поједино је удобно за `sample`/`perf` профиле. `--exact` мења обоје у full-string једнакост: нека имена сцена су префикси сродних сцена (`chan/rt_spsc_b100` и његов форсирани SC поређење `chan/rt_spsc_b100_sc`), substring филтар ће увек изабрати оба реда, а процес-ниво бројачи се не могу распоставити по реду, тако да само full-string match може изабрати један ред. `--sec` поставља циљни број секунди за један timing узорак, прихвата само вредности од 0.001 до 1, ван границе директно грешка и излаз без тихог truncate-а; ако филтрирање не остави ни један мерљив случај, такође излази са non-zero кодом и сугерише да се поново покуша са ширим `--filter`.

`--out` navedeni izveštajni fajl se prepiše nakon svakog završenog case-a; kada jedan case zavesi, završeni case-ovi ostaju u fajlu i mogu se spojiti sa kategorizovanim re-run-ovima; samo normalan izlaz označava kompletan run, kolektor i dalje odlučuje o ispravnosti rezultata na osnovu izlaznog koda i registarskog otiska.

Евалуација једним кликом и рендеровање документације (списак хостова у извезеном низу у `~/.config/action/bench.js`; при појединачном покретању `--local` та конфигурација није потребна):

```sh
./bench/suite/bench/bench.js                        # Сви хостови
./bench/suite/bench/bench.js --local                # Ажурирај само локални хост (подразумевано се користи hostname)
./bench/suite/bench/bench.js --local c1             # Ажурирај само кеш локалног хоста c1 (или --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # Поново покрени само наведене хостове и споји постојеће кешеве осталих хостова
./bench/suite/bench/bench.js --local c1 --offline   # --offline се може користити са било којим режимом; прескаче отпремање на S3 и задржава постојеће SVG везе
./bench/suite/bench/bench.js --render --offline     # Само изнова рендуј графиконе и документацију на основу кеша
```

Сваки хост ради независно: неуспех једног не утиче на остале хостове, а неуспешни хост не преписује тренутни извештај старим резултатима; локално освежавање (`--local` / `--host`) подразумевано чува постојеће кешеве осталих хостова и споја сажетак након завршетка рендеровања. Linux хостови подразумевано користе нативну `glibc` (`unknown-linux-gnu`) за компилацију и извођење евалуације, избегавајући утицај `musl` алокатора на податке о пропусности. Ако постоје неуспешни хостови, скрипта након завршетка рендеровања наводи разлоге неуспеха и излази са не-нулом кодом.

## Процесни докази

`./tool/perfAudit.js` прикупља доказе које steady-state медијан не може да одговори, излаз је фиксан у `target/perf/<run_id>/<host>/`, при излазу или сигналу чишти привремене директоријуме:

```sh
./tool/perfAudit.js hyperfine   # хладан старт: net/tcp_conn_rate и fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` preferira `sync; echo 3 > /proc/sys/vm/drop_caches` kao `--prepare`, kernel odbijanje degraduje na duži warmup; `asm` build-uje `hio --bench audit_atomic` artefakt i `objdump`-uje mašinski kod za navedeni symbol (cilj se menja sa `--package`/`--bench`/`--example`); `mca` šalje isti symbol u `llvm-mca` za bottleneck tabelu; `strace` broji `epoll_wait`/`io_uring_enter`/`read`/`write` system call brojeve. `--runs` validira pozitivan ceo broj, `--warmup` validira ne-negativan ceo broj, `--symbol` comma-filter mora zadržati bar jedan symbol; samo stvarno pokrenuti podkomande kreiraju odgovarajuće output poddirektorijume. Alati zahtevaju lokalni nativan build; remote mašine još nemaju unifikovana routing, mogu se ručno pokretati SSH-om na ciljnoj mašini nativno (`tool/testRun.js` i slični run wrapperi još nisu povezani sa `perfAudit.js`, kasnije će biti).

## Рад по јединици независан од оптерећења

`./tool/insBench.js` користи `perf stat` да одреде колико посла једна сцена обави, а не колико времена је потрошила: суседни процеси, turbo boost и фреквенциски кап ће померити `ns_med` за десетине процената, али број инструкција остаје иста. Зато за „да ли промена стварно штеди" се користи овај алат, а за „колико корисник чека" се користи `ns_med`.

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` pokriva ceo benchmark process: warmup, kalibracija i tajming sample-ovi sve rade istu liniju, pa alat rekonstruiše stvarno obrađeni broj jedinica po `hio_bench` sampling strukturi (`iter`, `lat_iter`, `retry_cnt`), pa prevodi u instrukcije po poruci (ili po bajtu, po operaciji), cikluse, grane, branch mispredikcije i L1 cache miss. `--repeat` uzima median i daje inter-repeticiju koeficijent varijacije; pod istom build instrukcijska varijacija je mala, međusessijski zbog različitih kalibracionih stepenica postoji mala sistematska devijacija. `--base` alternira bazu i trenutni binarni po roundu, otpornije na drift od jednog rounda.

`--check` покреће уграђену самодиагностику. Смер: `TypedSelect` је типска шкољка за `Select`; број инструкција по јединици на два реда треба да буде конзистентан у оквиру толеранције; после оптимизације путање буђења селектора, број инструкција и број циклуса треба да опаду истим темпом и у истом смеру као промена `ns_med`.

Филтрирање бенчмарка је по подразумеваном substring match, а бројачи су на процес-нивоу, зато се једном може мерити само један ред: када substring филтар погоди више редова, алат аутоматски retry-ује са `--exact`; тек ако ни тада не изабере тачан ред, излази са грешком, не даје амортизовану нетачну вредност. Када је `perf_event_paranoid` преноскио, такође излази са грешком, не ти

## Метрике

Svaka stavka prvo kalibriše broj iteracija dok serija ne popuni prozor uzorkovanja, zatim meri petnaest uzoraka, a u izveštaju se navode medijan, medijanska apsolutna devijacija, P05, P95, kao i P50 / P99 / P999 kašnjenje u repu dobijeno iz 128 pojedinačnih sonda po operaciji. Kada je pojedinačna operacija kraća od granularnosti satnice platforme, sonda automatski meri na nekoliko operacija u seriji i preračunava, a veličina serije beleži se u `lat_iter`, čime se izbegava da nanosekundne operacije budu kvantizovane u nulu. U scenarijima sa fiksiranim serijama (npr. skeniranje celog fajla) nije moguće izdvojiti pojedinu operaciju, pa se kao zamena koristi gornji rep uzorka cele serije uz očuvanje kompletnosti polja (`lat_iter` je 0). Propusnost se izražava u jedinicama `Work`: redovi bajtova daju propusnost, redovi poruka daju msg/s, a redovi operacija ne izmišljaju brzinu bajtova. Kada apsolutna devijacija uzorka premaši 10% medijane ili kada P95 premaši 1,5× medijan (povremeni zastoji), ponovo se meri najviše dve grupe i uzima se grupa sa manjom disperzijom; broj ponovljenih merenja beleži se po redu, čime se izbegava da privremena zauzetost podeljene mašine zatroši zbir. Kada je za isti scenario registrovano više hio implementacija, u zbiru se uzima najbrža i poređuje sa najboljim konkurentom. Napredak se ispisuje na standardni izlaz grešaka, a standardni izlaz ostaje čist JSON za čitače.

Pravo nad raspoređivanjem nitiju u scenarijima blokirajućih kanala preko jezgara leži u operativnom sistemu; isti build može stabilno da upadne u dva različita obrasca buđenja, pa medijan po jednom krigu menja se za više puta. Razlika manja od 2× ne treba da se presuđuje po jednom krigu — ponoviti uzorkovanje ili povećati `--sec` pre poređenja.

${ ./bench/detail.md }
