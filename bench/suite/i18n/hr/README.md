# hio_bench

Benchmarkni paket hio komponenti za usporedbu između runtimea. Sve benchmark skupine — `buf`, `slab`, `queue`, `spawn` (uključujući buđenje mreže između jezgri i blokiranje s otpremanjem), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns`, `mock` — su implementirane u hio i uspoređene s konkurentskim rješenjima na istom stroju.

Svaka ciljna hosta izvodi se izvorno na stvarnom hardveru, bez heterogenih emulatora: hoste koje mogu kompilirati kompiliraju i izvršavaju lokalno, dok se uređaji samo za izvršavanje s `build: false` (poput `6t`) cross-compiliraju na build stroju koji zadaje `build.js`, a artefakti se distribuiraju na stvarni hardver i tamo izvode izvorno. Rezultati se prikupljaju po hosti kao JSON, pri spajanju se provjerava deterministički fingerprint i na kraju se renderiraju u poglavlje o performansama u dokumentaciji.

${ ./bench/overview.md }

## Feritnost i metapodaci

Svaki redak rezultata nosi `meta`: verziju implementacijske biblioteke, značajke kompilacije, broj runtime dretvi, donji event reactor (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), je li uključen Direct I/O, je li uključen SIMD, razlog preskakanja te sažetak hardverskog profila koji hio runtime stvarno koristi, `meta.profile`.

Ako kernel na Linux hosti ne podržava `io_uring` (npr. Linux 4.9 na `6t`), svi `hio` scenariji izvode se kroz automatski `epoll` fallback; `compio` i `monoio` se na toj hosti preskaču, što ne utječe na Linux fingerprint. Preskočeni reci ne pretvaraju se u 0, a izvorni JSON sadrži `meta.skip_reason`; detaljna tablica prikazuje samo stvarno izmjerene retke, preskočeni reci ne ulaze u sažetak. Kvarovi koji se otkriju tek tijekom izvođenja također koštaju samo jedan redak: kada test slučaj baci grešku u mjernoj dretvi (npr. kernel odbije socket), benchmark okvir uhvati taj panic, zabilježi cijeli redak kao preskočen uz navedeni razlog, a ostali se reci dovrše; prikupljanje s više hosti neće biti poništeno zbog jednog problema u okolini.

Direct I/O retci stvarno se testiraju na ciljnom direktoriju tijekom registracije: direktorij naveden u `HIO_BENCH_DIRECT_DIR` ima prioritet i ekskluzivan je; ako nije postavljen, redom se ispituju sistemski privremeni direktorij, `/var/tmp` i trenutni direktorij; ako bilo koji od `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) ne uspije, redak se preskače i nikada se ne označava kao `direct = true` nakon tihog povratka na page cache. `compio` na Linuxu polje `reactor` bilježi kao `io_uring`.

`meta.profile` bilježi stvarno aktivne vrijednosti koje izvještavaju `Runtime::profile()` i `Runtime::cap()`, dok `preset` zasebno bilježi traženi profil. Polja uključuju `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` i `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` i `poll_us`, `net_busy_poll_us`, `napi` te bitove sposobnosti `cap_sqpoll` / `cap_iopoll` / `cap_napi`. Kernel odbijene ili degradirane `SqPoll` / `IoPoll` / NAPI pojavit će se kao `interrupt` nakon fallbacka i `napi = false`, a tražena vrijednost se ne bilježi kao činjenica.

Unutar jednog stroja ubrzanje se najprije računa unutar grupa u kojima su `direct`, broj dretvi, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, capability bitovi, `sq_cap` i `max_blocking` potpuno isti; zabranjeno je stavljati retke s Direct I/O i page cacheom, jednu i više dretvi ili različite hardverske profile u isti prosjek.

Agregacija preko hosti zatim se spaja prema ključevima namjere neovisnima o hosti (scenarij, `direct`, broj dretvi, `preset`, polling strategija, NAPI i capability bitovi); `page_byte`, `sq_cap` i `max_blocking` djeluju samo u ključevima pravičnosti na lokalnom stroju. Zato se različite veličine stranice ili dubine prstena na različitim hostama ipak mogu sažeti u jednu geometrijsku sredinu, a ne razdvojiti u više grupa koje se međusobno ne zbrajaju. Konkurentski reci bez `profile` koriste grupiranje zadanih `hio` redaka istog scenarija, čime kontrolna skupina i dalje ostaje valjana; povijesni cache potpuno bez `meta` zasebno se svrstava u grupu starih podataka i ne miješa se ni s jednim izmjerenim profilom. `reqwest` i `hyper` svaki su zaseban redak i ne spajaju se u isti high-level/low-level klijent. Izvorni detalji zadržavaju sve retke i metapodatke radi provjere po uvjetima.

### Usporedba hardverskih profilea i NAPI

Osim zadanih `hio` redova, `net/tcp_echo_64b` registrira još tri eksplicitna usporedna profila i jedan NAPI kontrolni red, svi s neovisnim sufiksima implementacije; stoga postojeći ID-ovi i semantika zadanih redova ostaju nepromijenjeni, a ne ulaze u zadanu sredinu:

- `hio-latency`: `.preset(ProfilePreset::Latency)`; skraćuje tickove vremenskog kotača i zateže proračun operacija u tranzitu; preset ne derivira način opitovanja.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, produbljuje dubinu prstena i povećava budžet u tijeku.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, sužava dubinu prstena i gornju granicu blokirajućeg poola.
- `hio-napi`: čita profil probnog izvođenja, postavlja `napi = true` i daje budžet busy-poll za socket, a upravljački program registrira NAPI tijekom stvarnog builda. Mjeri se samo na Linuxu i kada kernel prihvati registraciju (`Runtime::profile().napi` je istinit); u suprotnom se razlog za taj redak bilježi u `meta.skip_reason` i redak ne ulazi u detaljnu tablicu.

Gornji usporedni redovi prikazuju se uz zadane `hio` redove u tablici detalja; geometrijska sredina u pregledu obuhvaća samo zadane redove iz istih grupa kao konkurencija – profili i NAPI redovi ne miješaju se u zadanu sredinu.

Pregled prvo navodi geometrijsku sredinu omjera ubrzanja za sve usporedivim scenarije i kategorije, zatim po scenariju izdvaja najbržu hio implementaciju, najbolju konkurenciju i medijansko vrijeme obje strane. Rezultati s jednog hosta eksplicitno označavaju mjereni host, bez maskiranja kao međustrojno zbrajanje.

NAPI je prema zadanim postavkama isključen, a eksplicitni profil djeluje samo na kontrolne retke; zadani `RuntimeBuilder::new()` i dalje koristi profil `Balanced`. Dodavanje novog kontrolnog retka mijenja fingerprint registra, pa se pri spajanju rezultata na svim hostama mora u cijelosti ponovno pokrenuti ista build verzija.

## Scenariji

- `buf`: dodela i oslobađanje (četiri razine 64B–1MB), kloniranje ručke, intervalni prikaz, pisanje popunjavanja. `hio_buf` uspoređuje se s `Vec` i `bytes`. Dodela, crpanje iz poola, intervalni prikaz i kloniranje ručaka `bytes`/`hio_buf` ne prenose bajtove – izvješćuje se samo broj operacija po sekundi; samo kopiranje cijelog bloka `Vec`-a i pisanje popunjavanja izvješćuju bajtnu brzinu.
- `slab`: registracija i odjava slotova te pretraga toplih ključeva. Gusti `Slab` u `hio_slab`-u uspoređuje se s `slab`-om bez provjere generacije; generacijski `GenSlab` i stranica-bazirani `PagedSlab` dodatno se uspoređuju s `slotmap`-om koji također provjerava generacije – vlastiti troškovi zaštitnog sloja i cijena koju konkurencija plaća za sigurnost generacija vidljivi su odvojeno.
- `queue`: jednotretveni round-trip, SPSC i 4P4C fan-out preko jezgri. `SpscRing`, `MpmcRing` i `OneSpsc` kapaciteta 1024 uspoređuju se s `ArrayQueue` iz `crossbeam-queue`, a SPSC prsten dodatno s `rtrb`; neograničeni segmentirani `SpscSeg` i `MpmcSeg` uspoređuju se sa `SegQueue`. Međujezgrena scena svaka serija šalje 65536 poruka, mjeri se po fiksnim serijama; pojedinačno trajanje i repna latencija u tablici vrijeme su te serije, a propusnost je preračunata u poruke u sekundi. Međujezgrena serija zadatke samo predaje trajnom radnom poolu, ne ponovno stvara dretve.
- `spawn`: stvaranje i spajanje praznih zadataka, round-trip popuštanja, batch stvaranje 64 zadataka, mrežno udaljeno buđenje preko jezgri, jednostruko i 64-struko paralelno blokirajuće offloadinge. `hio_exec` se uspoređuje s `tokio` (jedno- i višedretveni), `smol`, `compio`, a na Linuxu i s `monoio`; `spawn/remote_wake` dodjeljuje `hio_mesh::Sharded` kruženjem između četiri trajna sharda; `spawn/blocking_round` i `spawn/blocking_batch64` uspoređuju `hio_exec::spawn_blocking` s `tokio::task::spawn_blocking`, pri čemu obje strane zadržavaju zadanu širinu blocking poola runtimea (hio zadani limit 16, tokio zadani 512). Višedretveni `tokio` redak preko `tokio::spawnInc` stvarno šalje batch zadatke na work-stealing radne dretve, umjesto da se vrti na `LocalSet`.
- `timer`: otkazivanje nakon postavljanja sleepa, masovni istek tisuća paralelnih sleepova, brzi put timeouta za već spremne zahtjeve. Scenariji s virtualnim satom (`timer/fire_batch_virtual`, hio i tokio sa zaustavljenim vremenom) i scenariji sa stvarnim wall-clockom (`timer/fire_batch`, ostali runtimeovi) koriste različite ID-eve scenarija, pa izvještaj ne stavlja dvije vrste satova u istu usporedbu; `Work::Op` batch brojanje (serija × paralelnost) u svim scenarijima dosljedno je kroz sve runtimeove.
- `sync`: bezspora mutex, čitaj-piši zaključavka (podijeljeno čitanje i ekskluzivno pisanje), semafor, oneshot, ograničeni mpsc, notifikacijski ping-pong. `hio_sync` i `tokio::sync` svaki s vlastitim runtimeom, usporedba na istom stacku.
- `signal`: svaki krug pošalje signal samom sebi i čeka isporuku, mjeri kernel isporuku uz put buđenja runtimea. `hio_signal` koristi `SIGUSR1`, `tokio::signal` koristi `SIGUSR2`; obje funkcije obrade koegzistiraju u istom procesu. Scenario se registrira samo na Unixu.
- `chan`: puna matrica blokirajućih i asinkronih matrica na istom stacku.
  - Blokirajuća matrica: kapacitet 1, ograničen na 100 i neograničen, pokriva `spsc`, `mpsc` (1/2/4/8/16 proizvođača) i `mpmc` (2/4/8/16 simetrični fan-out), uz `select` (polling/slučajno/pristrano), ponderirani multipleks (`multiplex`), wait group i asinkroni `oneshot`.
  - Konkurentska rješenja: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; svi su povezani s `hio_chan`. Proizvođači/potrošači u blokirajućim serijama trajno borave u procesnom radnom poolu, a unutar serije samo predaju zadatke.
  - Asinkrona matrica `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, te parking retci s kapacitetom 1 `rt_spsc_park` i `rt_mpsc4_park` te kontrolni retci s prisilnom asimetrijom `rt_spsc_park_asym` i `rt_mpsc4_park_asym` (naziv implementacije `hio-chan-asym`), kao i kontrolni retci s prisilnim SC-om u throughput redcima `rt_spsc_b100_sc` i `rt_mpsc4_b100_sc` (naziv implementacije `hio-chan-sc`).
  - Pravila odabira strane: pri kapacitetu `<= 256`, `bounded_async` zadano koristi simetrično SC; za stacionarne redove usporedba `_asym` primorava na drugu stranu; `./tool/benchGuard.js` postavlja prag regresije pomoću medijana dva skupa omjera. `rt_select4_typed_rr` i `rt_select4_rr` koriste isti protokol i iste parametre, jedina promjena je zamjena selektora s `TypedSelect`om (jednolična typeska ovojnica od `Select`a), radi potvrde da typeska ovojnica ne uvodi dodatni trošak; `rt_*_local_b100` koristi lokalne `!Send` krajnje točke, registrirane samo na jednoj niti `HioCore`.
  - Konkurentski pristup: `hio_chan` asinkroni endpointi rade na `hio_exec`; `select` koristi `SelectMode::Rr`; `multiplex` koristi `Multiplex` s četiri neovisna ringa; `oneshot` koristi izvornu implementaciju. `tokio` spsc/mpsc koristi `tokio::sync::mpsc`; `rt_select4_rr` i `rt_multiplex4` su `tokio::select!` s izmjenjujućom početnom točkom na četiri neovisna kanala (cancel-safe, bez gubljenja poruka); `rt_oneshot` koristi `tokio::sync::oneshot`; `rt_mpmc4_b100` se preskače jer se mpsc prijemna strana ne može klonirati. `async-channel`, `kanal` i `crossfire` nemaju izvorni četverosmjerni asinkroni select/multiplex, pa njihovi odgovarajući retci koriste stvarno suspendirajući pravični `select`; `rt_oneshot` pokreće zasebni zadatak pošiljatelja koji suspendira prijemnu stranu, a oneshot kod `async-channel`/`kanal` simulira se s `bounded(1)` za jedno predavanje.
- `net`: loopback TCP, UDP i Unix domain scenariji.
  - Scenariji: 64B echo, 64 paralelne echo veze, 4KiB L4 proxy, 64KiB pipe stream, brzina uspostave veza, UDP ping-pong, UDP batch od 64 paketa, `net/udp_managed_64` (usporedba upravljanog pooliranog primanja i klasičnog primanja u buffer pozivatelja na istom loopback serveru), Unix domain echo i echo mreža na četiri jezgre.
  - Konkurentska rješenja: `std::net`, `tokio`, `smol`, `compio` (na Linuxu dodatno `monoio`) i `hio_tcp`/`hio_udp`/`hio_uds`.
  - Jednodretveni model: echo s jednom vezom, L4 proxy, UDP ping-pong, UDP batch od 64 paketa, brzina uspostave veza (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) te dva pipe streama (`net/tcp_pipe_64k`, `net/uds_echo_64k`) tjeraju klijentske i poslužiteljske zadatke da dijele istu runtime dretvu, u skladu s modelom suprotne strane kod `tokio`/`smol`/`compio`, kako bi se spriječilo da se latencija raspreme zbog međudretvenog buđenja uračuna u trošak prijenosa. `net/udp_batch_64` hio redak koristi samo 1 dretvu; oba kraja koriste neblokirajuće batch primanje paketa uz yield napredak, bez ulaska u driver parkiranje.
  - Model s dva threada: eho s 64 veze (`net/tcp_echo_multi_64`) i `net/udp_managed_64` — managed te klasična varijanta — zadržavaju zaseban server thread. Kod hio u prvom slučaju radi se s 2 threada (1 klijent + 1 server); `std` koristi stalni radni bazen: pri prvom ulasku u test stvara threadove prema broju konkurentnih zadataka, zatim ih ponovno koristi između iteracija. Mjeri se samo asinkroni model na jednoj jezgri, bez mješanja s modelima s istim brojem jezgri.
  - Struktura implementacije: `bench/suite/src/case/net/scene.rs` pomoću `NetRt` adaptacijskog traita tijelo svakog scenarija piše se samo jednom; `tokio`, `smol`, `std` i `compio` (na Linuxu postoji i `monoio`) implementiraju samo tipove te adaptere za slanje i primanje. `hio` zbog namjenskih threadova i mreže zadržava zasebnu implementaciju te ponovno koristi samo konstante i registar.
  - Životni ciklus: pri registraciji stabilnih scenarija stvara se samo runtime handle, bez otvaranja soketa ni stvaranja threadova. Nakon prvog izgradnje veze u `prep`, veze se ponovno koriste između iteracija; pri uništavanju zatvaraju se veze i oslobađaju radni threadovi.
  - Detalji protokola: hio veze ponovno se koriste kroz serije, na svim TCP utičnicama je omogućeno `TCP_NODELAY`, potpuno `write_all`, EOF se provjerava uvjetom `got == 0` uz čišćenje i zatvaranje.
- `fs`: sekvencijalno čitanje 64MiB (blokovi 1MiB), slučajno čitanje 4KiB (topli page cache), sekvencijalno pisanje 64MiB (blokovi 1MiB), otvaranje/zatvaranje datoteke, batch vektorsko pisanje 4×4KiB te na hio strani slučajno Direct čitanje 4KiB, slučajno Direct pisanje 4KiB i Direct čitanje s visokom dubinom reda QD=16.
  - Konkurentska rješenja: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` i `hio_fs` uspoređuju se na istom stroju.
  - Buffering i čišćenje: bufferi se prethodno alociraju izvan mjernog ciklusa i ponovno koriste između serija; ciljevi pisanja eksplicitno se `truncate`. Privremene datoteke brišu RAII čuvari: ciljevi pisanja oslobađaju se s testnim slučajem, a dijeljene podatkovne datoteke brišu se objedinjeno na kraju cijelog izvođenja (uključujući panic unwind). `1m` i `4k` u nazivima scenarija označavaju veličinu bloka; sekvencijalno čitanje i sekvencijalno pisanje prenose po 64MiB.
- `req`: ponovno korištenje HTTP/1.1 i HTTPS keep-alive veza, 16 paralelnih zahtjeva i 64KiB tijelo odgovora.
  - Klijenti: `hio::req`, high-level asinkroni `reqwest` (`resp.bytes().await`) i low-level `hyper 1.x`; poslužitelj trajno boravi izvan mjernih serija, a asinkroni klijenti ne vraćaju se na blokirajuća sučelja.
  - Pravednost: `hyper` ima dvije linije – jednu s tokio jednim vlaknom (`hyper-ct`) i jednu s četiri radna vlakna (`hyper-mt`), a zajedno s `hio`/`reqwest` koriste isti loopback poslužitelj, istu ponovnu uporabu HTTP/1.1 veza i isti TLS pružatelj (rustls + Graviola), s onemogućenim TLS session ticketima; `reqwest` i `hyper` označavaju se zasebno, ne spajaju se. Prijavi se stvarno vrijeme po zahtjevu (`ns_med`) i broj zahtjeva u sekundi, a za redke s velikim tijelom odgovora statistika se obračunava prema bajtnom protoku.
- `tls`: puni TLS 1.3 handshake (`tls/handshake_full`), handshake s nastavkom sesije (`tls/handshake_resume`), 4KiB echo, 16MiB jednosmjerni stream. `hio_tls` radi na `hio_tcp` i uspoređuje se s `tokio-rustls`; poslužitelj koristi zasebne dretve i runtime; skupina s punim handshakeom isključuje session tickete, a skupina s nastavkom sesije dobiva tickete od poslužitelja i klijent ponovno koristi isti spremnik sesije; echo i jednosmjerni stream nakon prve serije uspostavljaju veze i ponovno koriste tople veze između serija, mjereći samo prijenos, bez miješanja handshakea u svaki uzorak. Svi socketi imaju uključen `TCP_NODELAY`.
- `dns`: pogodak statičkog zapisa, loopback UDP upit punog puta, 64 paralelna upita istog imena i čisti codec mikrobenchmark. `hio_dns` uspoređuje se s minimalističkom `tokio` osnovom: scenarij pogotka koristi golu hash tablicu kao donju granicu, scenariji upita isključuju cache i mjere samo stvarni trošak kodiranja, slanja/primanja i dekodiranja; `dns/singleflight_64` provjerava kako hio spaja 64 čekatelja u jedan upit u letu, dok tokio osnova šalje 64 datagrama. `dns/codec_encode_query` i `dns/codec_decode_reply_a4` koriste isti naziv i istu poruku s četiri A zapisa te uspoređuju hio_dns stack codec s `hickory-proto` 0.26. `hickory-resolver` uvodi drugi potpuni asinkroni DNS stack s posve različitim zadanim postavkama cachea/transporta/singleflighta, pa se i dalje ne povezuje.
- `mock`: puna veza echo regresija i omjereni trošak kaosa u `hio_mock`, bez konkurencije.

## Priključivanje u benchmarking

Trait je integracijska površina: sinkroni scenariji implementiraju `SyncCase`, asinkroni scenariji pišu jednom na `Drive` adapteru i instanciraju se za sve runtimeove; biblioteke kanala implementiraju `ChanLib` (blokirajuće), `MpmcLib` (više potrošača) ili zajednički `RtLib` (asinkroni endpointi, blokirajuće i `rt` matrice dijele isti flavour). Konkurenti se zasebno kroje kroz feature `bench-ime_biblioteke`, feature `bench` sadrži sve; `monoio` se kompilira samo na Linuxu pod featureom `bench-monoio` i ne ulazi u dependency graf za Darwin/Windows.

Brza lokalna iteracija:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

Benchmark binary koristi `bench` build profil: Cargo za bench cilj prisilno postavlja `panic = "unwind"`, dok `release` profil koristi `panic = "abort"`.

`--filter` filtrira po nazivu scenarija, `--imp` filtrira po nazivu implementacije – podnizno, moguće je kombinirati. Pokretanje jedne implementacije zasebno olakšava upotrebu s `sample` i `perf` profiliranjem. `--exact` mijenja oba na puno slaganje stringa: neki scenarijski nazivi su prefiksi srodnih (`chan/rt_spsc_b100` i njegov prisilni SC kontrolni `chan/rt_spsc_b100_sc`), podnizno filtriranje nužno odabere oba reda, a procesno brojanje ne može se podijeliti po redovima – samo puno slaganje može odabrati jedan red. `--sec` postavlja ciljno trajanje jednog mjernog uzorka u sekundama; prihvaća samo vrijednosti od 0.001 do 1, izvan raspona daje direktnu grešku s izlazom, bez tiho trunciranja; kad filtriranje ne ostavi nijedan mjerljiv slučaj, također izlazi s neto kodom i sugestijom da se ponovi sa širim `--filter`.

Datoteka izvještaja navedena s `--out` ponovno se piše nakon svakog dovršenog test slučaja; ako se jedan test slučaj zablokira, dovršeni slučajevi ostaju u datoteci i mogu se spojiti s rezultatima ponovnog pokretanja po kategorijama. Samo normalan izlaz znači da je cijeli ciklus potpun, a prikupljač i dalje na temelju exit kôda i fingerprinta registra određuje jesu li rezultati upotrebljivi.

Jednim klikom – evaluacija i renderiranje dokumentacije (popis hostova u izvoženom polu u `~/.config/action/bench.js`; pri samostalnom pokretanju s `--local` ta konfiguracija nije potrebna):

```sh
./bench/suite/bench/bench.js                        # Svi strojevi
./bench/suite/bench/bench.js --local                # Ažurira samo lokalni stroj (zadano se uzima hostname)
./bench/suite/bench/bench.js --local c1             # Ažurira samo lokalnu predmemoriju s imenom c1 (ili --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # Ponovno pokreće samo navedene strojeve i spaja s postojećom predmemorijom ostalih strojeva
./bench/suite/bench/bench.js --local c1 --offline   # --offline se može kombinirati s bilo kojim načinom rada, preskače prijenos na S3 i zadržava postojeće SVG poveznice
./bench/suite/bench/bench.js --render --offline     # Samo ponovno izradi grafikone i dokumentaciju na temelju predmemorije
```

Svaki host radi neovisno: neuspjeh jednog ne utječe na ostale hostove, neuspješan host ne prekriva trenutni izvještaj starim rezultatima; lokalna ažuriranja (`--local` / `--host`) zadano zadržavaju postojeću keš memoriju ostalih hostova i nakon renderiranja spajaju sažetak. Hostovi s Linuxom zadano koriste nativni `glibc` (`unknown-linux-gnu`) za kompilaciju i pokretanje evaluacija, izbjegavajući utjecaj `musl` alokatora na podatke o propusnosti. Ako postoji neuspješan host, skripta nakon renderiranja izlistava razloge neuspjeha i izlazi s nenultim kodom.

## Procesna dokaza

`./tool/perfAudit.js` prikuplja dokaze koje stabilna medijana ne može odgovoriti, izlaz je fiksiran u `target/perf/<run_id>/<host>/`, privremeni direktorij se čisti pri izlazu ili signalu:

```sh
./tool/perfAudit.js hyperfine   # hladni start: net/tcp_conn_rate i fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` primarno koristi `sync; echo 3 > /proc/sys/vm/drop_caches` kao `--prepare`; ako kernel odbije, prelazi na duže zagrijavanje; `asm` izgradi artefakt `hio --bench audit_atomic` te `objdump`-om izvlači mašinski kod navedenih simbola (cilj se može promijeniti s `--package`/`--bench`/`--example`); `mca` prosljeđuje isti simbol `llvm-mca` za ispis tablice uskih grla; `strace` bilježi broj poziva sustava kao što su `epoll_wait`/`io_uring_enter`/`read`/`write`. `--runs` provjerava da je pozitivan cijeli broj, `--warmup` da je nenegativan cijeli broj, a `--symbol` nakon filtriranja zarezom mora zadržati barem jedan simbol; samo stvarno pokrenute potkomande stvaraju odgovarajuće poddirektorije za izlaz. Alat zahtijeva lokalno nativno kompiliranje; za udaljene domaćine trenutno ne postoji ujednačena ruta, pa se skriptu može ručno pokrenuti putem SSH-a nativno na ciljnom stroju (omotači za pokretanje poput `tool/testRun.js` još nisu integrirani u `perfAudit.js`; integracija je predviđena za kasnije).

## Rad po jedinici nezavisan o opterećenju

`./tool/insBench.js` koristi `perf stat` da broji koliko posla obavlja jedan scenarij, a ne koliko vremena potroši: susjedni procesi, turbo frekvencija i gornja granica frekvencije mogu pomaknuti `ns_med` za desetine postotnih bodova, ali broj instrukcija ostaje nepromijenjen. Stoga ga koristite za procjenu „da li promjena zaista štedi", a `ns_med` tek kad mjerite „koliko korisnik čeka".

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` pokriva cijeli benchmark proces: warmup, kalibracija i mjerni uzorci izvode se u istom retku, pa alat prema strukturi uzorkovanja `hio_bench` (`iter`, `lat_iter`, `retry_cnt`) rekonstruira stvarni broj obrađenih jedinica procesa i preračunava ga u broj instrukcija, ciklusa, grananja, promašaja grananja i L1 promašaja po poruci (ili po bajtu, po operaciji). `--repeat` uzima medijan i daje koeficijent varijacije između ponavljanja; ponovljena mjerenja broja instrukcija pod istim buildom vrlo malo variraju, a među sesijama postoji mala sustavna pristranost zbog različitog udjela kalibracijske stepenice. `--base` čini da se baseline i trenutni binary mjere naizmjenično iz kruga u krug, što je otpornije na drift od jednokratnog sekvencijalnog izvođenja.

`--check` pokreće ugrađenu samoprovjera. Smjer: `TypedSelect` je omotač tipa za `Select`; broj instrukcija po jedinici za obje vrste trebao bi biti unutar tolerancije; nakon optimizacije putanje buđenja selektora, broj instrukcija i ciklusa trebao bi opadati, i to u istom smjeru kao promjena `ns_med`.

Zadano filtriranje benchmarka je podnizno slaganje, a brojanje je procesno – stoga se odjednom mjeri samo jedan red: kad podniz pogoduje više redova, alat automatski prelazi na `--exact` i ponavlja; tek kad ni to ne odabere, prijavljuje grešku, umjesto da vrati amortiziranu pogrešnu vrijednost. Kad je `perf_event_paranoid` previsok, također izlazi s greškom – ne vraća tiho 0.

## Metrike

Za svaki stupac prvo se kalibrira broj iteracija dok jedna partija ne popuni uzorkovni prozor, zatim se izmjeri vrijeme za petnaest uzoraka, a izvješćuju se medijan, medijansko apsolutno odstupanje, P05, P95 te rep zakašnjenja P50 / P99 / P999 dobiven iz zasebnog istraživanja od 128 pojedinačnih operacija; kad je pojedinačna operacija kraća od granularnosti platforminog sata, istraživanje automatski mjeri vrijeme na skupini operacija te preračunava, a serijski se broj bilježi u `lat_iter`, čime se izbjegava da se nanosekundne operacije kvantiziraju u 0. U scenarijima s fiksnom partijom (npr. skeniranje cijele datoteke) pojedinačna operacija se ne može odvojiti, pa se za zamjenu koristi gornji rep cijelog uzorka partije uz zadržavanje svih polja (`lat_iter` je 0). Propusnost se izražava u jedinicama `Work`: redovi bajtova daju propusnost, redovi poruka daju msg/s, redovi operacija ne izmišljaju bajtnu brzinu. Kad apsolutno odstupanje uzorka premaši 10 % medijana ili kad P95 premaši 1,5× medijan (sporadično kašnjenje), ponovno se izmjeri najviše dvije skupine i uzme se skupina s manjom dispersijom; broj ponovnih mjerenja bilježi se po retku, čime se sprječava da trenutačna zauzetost podijeljenog stroja onesposobi sažetak. Kad istom scenariju bude registrirano više hio implementacija, za sažetak se uzima najbrža među njima za usporedbu s najboljim konkurentom. Napredak se ispisuje na standardnu grešku, a standardni izlaz ostaje čist JSON za sakupljač.

Pravo o rasporedu niti u scenarijima blokirajućih kanala između jezgre pripada operativnom sustavu; isti izgradnji može se stabilno smjestiti u dva različita obrasca buđenja, a medijan pojedine runde time se mijenja za višekratno. Razlike ispod 2× ne bi trebale biti donesene na temelju jedne runde; ponovite uzorkovanje ili povećajte `--sec` prije usporedbe.

${ ./bench/detail.md }
