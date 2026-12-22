# hio_bench

Die hio-komponent se tydraam-oorskrydende baslyn-evaluasietoestelling. Alle baslyngroepe soos `buf`, `slab`, `queue`, `spawn` (insluitend kern-oorskrydende roosterwekking en blokkeringsontlaading), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns` en `mock` is met hio-geïmplementeerde weergawes ingekoppel en op dieselfde masjien met mededingers vergelyk.

Elke teikenmasien draai inheems op werklike hardeware, sonder heterogene simulasie: masienië met kompilmoglikheid kompilaer en uitvoer plaaslik; suiwer-drae-apparate met `build: false` (soos `6t`) word deur die in `build.js` gespesifiseerde boumasien gekruiskompileer, en produkte word na die fisiese masien versprei vir inheems uitvoering. Resultate word per masien as JSON ingesamel; by samesmelting word deterministiese vingerafdrukke geverifieer, en finaal gerender in die prestatieseksie van die dokument.

${ ./bench/overview.md }

## Regverdigheid en metadata

Elke resultaatreg dra `meta`: die implementasiebibliotheek se weergawe, kompilkarakteristieke, runtime-draadgetal, onderliggende gebeurtenisreaktor (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), of Direkte I/O, of SIMD, oorslaanrede, en die hardewareprofielopsomming wat werklik by die `hio`-runtime van toepassing is – `meta.profile`.

Linux-masienië waarvan die kern nie `io_uring` ondersteun nie (soos `6t` met Linux 4.9) dra alle `hio`-scenario's via outomatiese `epoll`-terugval; `compio` en `monoio` word op daardie masien oorgeslaan, sonder om Linux se vingerafdruk te beïnvloed. Oorgeslaan reëls word nie as 0 voorgegee nie; die ruwe JSON dra `meta.skip_reason`; die detailtabel lys slegs werklik gemeette reëls, en oorgeslaan reëls neem nie deel aan opsomming nie. Foute wat slegs tydens draai blootgestel word, verloor net daardie een reël: as 'n toetgeval in die meetdraad panieer (byvoorbeeld die kern weier 'n sokkel), vang die benchmark-reeks hierdie paniek op, registreer die hele reël as oorgeslaan met rede, en die oorblywende reëls word deur-ge-meet; meermasien-samestel word nie weens een omgewingsprobleem ongeldig gemaak nie.

Direkte I/O-reëls meet die teikenblad tydens registrasiefase: die deur `HIO_BENCH_DIRECT_DIR` gespesifiseerde blaaie het voorrang en is eksklusief; as nie ingestel nie, word stelseltempobladsie, `/var/tmp` en die huidige bladsie beurtelings ondersoek; enige mislukking van `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) lei tot oorslaan – nooit stilswygende terugval na bladsiekas terwyl nog `direct = true` aangedui word nie. `compio` op Linux registreer die `reactor`-veld as `io_uring`.

`meta.profile` tee die eintlik geldende waardes wat `Runtime::profile()` en `Runtime::cap()` rapporteer; `preset` tee apart die aangevraagde profiel. Die velds sluit in `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` en `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` en `poll_us`, `net_busy_poll_us`, `napi`, asook vermogsbiete `cap_sqpoll` / `cap_iopoll` / `cap_napi`. Deur die kernel afgewys of gedowndeerde `SqPoll` / `IoPoll` / NAPI verskyn as die teruggevallen `interrupt` en `napi = false`; die aangevraagde waarde word nie as feite aangegee nie.

Binne 'n enkele masien word versnellingstekens bereken binne groepe waar `direct`, draadgetal, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, vermoënbitek, `sq_cap` en `max_blocking` almal dieselfde is; dit is verbode om Direkte I/O met bladsiekas, enkel-draad met meerdraad, of reëls van verskillende hardewareprofieltekens in dieselfde gemiddelde te meng.

Kruismasien-opsomming smelt weer saam met masien-onafhanklike voorneme sleutels (scenario, `direct`, draadgetal, `preset`, bellingstrategie, NAPI en vermoënbitek); `page_byte`, `sq_cap`, `max_blocking` is slegs in plaaslike regtheidssleutels van toepassing; dus kan verskillende masien-bladsiegrootte of ringdiepte steeds na een geometriese gemiddelde saamgesmelt word, sonder om in meervoudige nie-opsombare groepe opgebreek te word. Mededingerreëls sonder `profile` volg die groepering van die verstek-`hio`-reël in dieselfde scenario, sodat die kontrolegroep steeds hou; historiese kas sonder enige `meta` word apart in 'n ou-datagroep gekategorieer en nie met enige gemeete profiël vermeng nie. `reqwest` en `hyper` vorm elkeen onafhanklike reëls, nie saamgesmelt as dieselfde hoë-/laevlak-kliënt nie. Ruwe detail behou alle reëls en metadata vir voorwaardelike hersiening.

### Hardeware-profiel en NAPI-vergelyking

`net/tcp_echo_64b` het, bo en behalwe die verstek `hio`-reeks, drie eksplisiete profielverwysings en een NAPI-verwysing, almal met onafhanklike implementasie-aggies, sodat bestaande verstek-reeks-ID's en -betekenis ongewys bly en nie in die verstekgemiddeling ingaan nie:

- `hio-latency`: `.preset(ProfilePreset::Latency)`, verkort die tydwiel-tik en verstrak die in-vlug begroting; die voorinstelling lei nie tot 'n poollingmodus af nie.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, verdieper ringdiepte en vergrootte in-vlug-budget.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, versmalt ringdiepte en blokkade-poel-bohoring.
- `hio-napi`: lees die runtime-profiel, stel `napi = true` en verskaf sokkel busy-poll-voorraad; die stuur register NAPI by werklike bou. Meet slegs op Linux wanneer die kern registrasie aanvaar (`Runtime::profile().napi` is waar); anders word die rede via `meta.skip_reason` opgeteken en die reël tree nie in die detailtabel nie.

Die bogenoemde verwysingsrye word naas die verstek `hio`-reeks in die fynbeskrywingstabel vertoon; die oorsig se meetkundige gemiddeling tel slegs die verstek rye wat met mededingende produkte in dieselfde groep is; profiel- en NAPI-rye meng nie in die verstekgemiddeling nie.

Die oorsig gee eers die meetkundige gemiddelde versnellingverhouding vir alle vergelykbare skenarios en kategorieë, dan lys per skenario die vinnigste hio-ontleding, die beste mededingende produk en beide se mediaan-duur. Resultate van slegs een masien word direk as daardie getoetsde masien aangedui, nie as 'n veelmasien-opsum vermom nie.

NAPI is verstek af; eksplisiete profiëltekens beïnvloed slegs kontrole-reëls; verstek `RuntimeBuilder::new()` volg steeds `Balanced`-profiel. Nuwe kontrole-reëls verander die registre-vingerafdruk; by samesmelting van resultate moet alle masienië met dieselfde bou volledig deurloop word.

## Senario's

- `buf`: toeken/loslaai (64B–1MB, vier grade), handvatsel-klonering, interval-aansig, skryfvul. `hio_buf` word teen `Vec` en `bytes` vergelyk. Toeken, poel-ophaal, interval-aansig en `bytes`/`hio_buf` handvatsel-klonering verskuif nie biete nie, rapporteer slegs operasies per sekonde; slegs `Vec` se heel-blad kopieëring en skryfvul rapporteer bietiesnelheid.
- `slab`: slot-registrasie/afregistrasie en warm-sleutel soektogte. `hio_slab` se digte `Slab` word teen `slab` sonder genasverifikasie vergelyk; genas-gesonde `GenSlab` en bladsy `PagedSlab` word verder teen dieselfde genas-verifikasie `slotmap` vergelyk, sodat die beskermende laag se eie oorkoste en die mededingende produk se genas-beveiligingsprys apart sigbaar is.
- `queue`: enkel-draad rondgang, kruiskern enkel-maakker-enkel-verbruiker en vier-maakker-vier-verbruiker-uitsprei. Kapasiteit-1024 `SpscRing`, `MpmcRing`, `OneSpsc` word teen `crossbeam-queue` se `ArrayQueue` vergelyk; die enkel-maakker-enkel-verbruiker-ring word ook teen `rtrb` vergelyk; onbegrensde gesegmenteerde `SpscSeg`, `MpmcSeg` word teen `SegQueue` vergelyk. Kruiskern-scenario's het 65536 boodskappe per batch; vaste batch-tydmeting word gebruik; die enkele-tyd en stertvertraag in die tabel is daardie batch se duur, en deursput is omgereken na boodskappe per sekonde. Kruiskern-batches stuur slegs take na bewoonde werkerpoele, sonder draad-herbouing.
- `spawn`: leë-taak skep en saamvoeg, opoffering-rondgang, 64-taak batch-skep, kruiskern-rooster-afstandwekker, enkel en 64-konkurserende blokkerende onlaai. `hio_exec` word teen `tokio` (enkel-draad en meerdraad), `smol`, `compio` vergelyk; op Linux addisioneel `monoio`; `spawn/remote_wake` word deur `hio_mesh::Sharded` oor vier bewoonde skerms beurtelings gedeel; `spawn/blocking_round` en `spawn/blocking_batch64` gebruik `hio_exec::spawn_blocking` teen `tokio::task::spawn_blocking`; beide kante behou die runtime-verstek blokkerende-pool-breedte (hio verstek maksimum 16, tokio verstek 512). Meerdraad-`tokio`-reëls gebruik `tokio::spawn` om batch-take werklik na work-stealing-werkerdraad te stuur, in plaas van in `LocalSet` te draai.
- `timer`: slaap-bou dan kanselleer, duisend-vlak konkurrente slaap-batch-afloop, gereed-versoek timeout vinnige pad. Virtuele-klok-scenario's (`timer/fire_batch_virtual`, hio en tokio met gestopte tyd) en werklike-muurklok-scenario's (`timer/fire_batch`, ander runtimes) gebruik verskillende scenario-ID's; die verslag meng nie twee kloeke in dieselfde vergelyking nie; elke scenario se `Work::Op` batch-telling (batch × konkurrensie) bly konsistent oor alle runtimes.
- `sync`: onbestrede mutex, lees-skryf-sluitel gedeelde lees en uitgeslote skryf, semafore, oneshot, begrens mpsc, kennisgewing-pingpong. `hio_sync` en `tokio::sync` word elk met hulle eie tydskrif op dieselfde stak vergelyk.
- `signal`: elke ronde stuur 'n self-signal en wag vir aflewering; meet die kernel-lewering plus tydskrif-wekkingspad. `hio_signal` gebruik `SIGUSR1`, `tokio::signal` gebruik `SIGUSR2`; die twee hanteringstekste kan in dieselfde proses saam bestaan; slegs Unix registreer hierdie skenario.
- `chan`: blokkerende volledige matriks en selfde-stapel asinkrone matriks.
  - Blokkerende matriks: kapasiteit 1, begrensde 100, onbegrensde, dek `spsc`, `mpsc` (1/2/4/8/16 maakkers) en `mpmc` (2/4/8/16 simmetriese uitsprei), plus `select` (poling/sond/bias), geweegde multi-opleiding (`multiplex`), wag-groepe en asinkrone `oneshot`.
  - Mededingers: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; `hio_chan` al ingebou. Blokkerende batch maakkers/verbruikers is bewoonde prosesis-vlak werkerpoele; batches stuur slegs take.
  - Asinkrone matriks `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, plus kapasiteit-1 parkeer-reëls `rt_spsc_park`, `rt_mpsc4_park` en geforseerde asimmetriese kontrole-reëls `rt_spsc_park_asym`, `rt_mpsc4_park_asym` (implementasienaam `hio-chan-asym`), deursput-reël geforseerde SC-kontrole `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc` (implementasienaam `hio-chan-sc`).
  - Reëls vir kantkeuse: By 'n kapasiteit `<= 256` staan `bounded_async` standaard vir simmetriese SC; die `_asym`-kontrole vir stilstand-rye dwing die ander kant; `./tool/benchGuard.js` stel 'n regressiegrens met twee groepe mediaan-verhoudings. `rt_select4_typed_rr` en `rt_select4_rr` gebruik dieselfde protokol en parameters, slegs die selekteur word vervang met `TypedSelect` (die gelyksoortige tipe-skel van `Select`), om te bevestig dat die tipe-skel nie bykomende last inbring nie; `rt_*_local_b100` gebruik `!Send`-plaaslike eindpunte en word slegs op 'n enkeltraad-`HioCore` geregistreer.
  - Mededinger-maatstaf: `hio_chan` asinkrone eindpunte dra op `hio_exec`; `select` gebruik `SelectMode::Rr`; `multiplex` gebruik vier onafhanklike rings se `Multiplex`; `oneshot` gebruik inheems implementasie; `tokio` se spsc/mpsc gebruik `tokio::sync::mpsc`; `rt_select4_rr` en `rt_multiplex4` is albei vier onafhanklike kanale met roteer-startpunt se `tokio::select!` (kanselleer-veilig, geen boodskapverlies nie); `rt_oneshot` gebruik `tokio::sync::oneshot`; `rt_mpmc4_b100` word oorgeslaan omdat mpsc-ontvanger nie kloonbaar is nie; `async-channel`, `kanal` en `crossfire` het geen inheems vierweg-asinkrone select/multiplex nie; hulle ooreenstemmende reëls gebruik werklik opgeskorte billike `select`; `rt_oneshot` word deur 'n onafhanklike sender-taak gedryf wat die ontvanger ophang; `async-channel`/`kanal` se oneshot word met `bounded(1)` gesimuleer vir enkel oordrag.
- `net`: lus TCP, UDP en Unix-domein scenario's.
  - Scenario's: 64B echo, 64-verbinding konkurrente echo, 4KiB vierlaag proxy, 64KiB pypstroom, verbinding-opstellings tempo, UDP ping-pong, 64-pak UDP batch, `net/udp_managed_64` (beheerde gepooe ontvang teen klassieke ontvangerbuffer-ontvang vergelyking op dieselfde lusbediener), Unix-domein echo en vierkern echo-rooster.
  - Mededingers: `std::net`, `tokio`, `smol`, `compio` (Linux het ook `monoio`) en `hio_tcp`/`hio_udp`/`hio_uds`.
  - Enkel-draad model: enkel-verbinding echo, vierlaag proxy, UDP ping-pong, 64-pak UDP batch, verbinding-opstellings tempo (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) en twee pypstrome (`net/tcp_pipe_64k`, `net/uds_echo_64k`) deel dieselfde runtime-draad tussen kliënt- en bediener-take, konsekwent met `tokio`/`smol`/`compio` se teëgenmodel, om kruis-draad-wekker-skeduleringsvertraag uit oordragkoste uit te sluit. `net/udp_batch_64` se hio-reël gebruik slegs 1 draad; beide kante gebruik nie-blokkerende batch-ontvang met opoffering om vordering te maak, tree nie in stuurparkeer nie.
  - Tweedraadmodel: Die 64-koppelvlak-ewecho (`net/tcp_echo_multi_64`) en `net/udp_managed_64` se beheerde/klassieke twee reëls behou onafhanklike bedienerdrade; hio se gedrag in eersgenoemde gebruik 2 drade (1 kliënt + 1 bediener), die `std`-reël gebruik 'n permanente werkspoel — drade word by eerste toetstrykkomsting volgens die aantal gelyktydige take geskep en daarna oor herhalings hergebruik, en met slegs die enkelkern-asinchrone model gemeet, nie saam met modelle van dieselfde kerngetal nie.
  - Implementasiestruktuur: `bench/suite/src/case/net/scene.rs` gebruik `NetRt` om 'n trait aan te pas sodat elke scenario-likama slegs een keer geskryf hoef te word; `tokio`, `smol`, `std` en `compio` (met `monoio` as bykomende opsie op Linux) implementeer elk slegs hul tipes en stuur-/ontvangsadapters; `hio` behou 'n onafhanklike implementering weens sy spesifieke drade en rooster, en hergebruik slegs konstantes en die registrasietabel.
  - Lewensiklus: Tydens registrasie van bestendige scenario's word slegs 'n tydraamhandvatsel geskep, geen sokkete word geopen en geen drade word geskep nie; nadat die eerste `prep` 'n ketting gebou het, word dit oor herhalings hergebruik, en tydens dekonstruksie word koppelvlakke gesluit en werksdrade terugbesorg.
  - Protokolbesonderhede: hio-verbindings word oor batches hergebruik; alle TCP-stekkers het `TCP_NODELAY` geaktiveer; volle `write_all`; EOF word met `got == 0` nagegaan en opgeruim om te sluit.
- `fs`: 64MiB ewekante lees (1MiB blokke), 4KiB lukraak lees (warm bladsiekas), 64MiB ewekante skryf (1MiB blokke), skakel-lêer, 4×4KiB batch-vektor skryf, plus hio-kant 4KiB Direkte lukraak lees, 4KiB Direkte lukraak skryf en QD=16 hoë-ry-diepte Direkte lees.
  - Mededingers: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` en `hio_fs` op dieselfde masien.
  - Buffer en opruiming: buffers word buite meet-lusse vortoegeken en oor batches hergebruik; skryf-teikens word eksplisiet `truncate`. Tydelike lêers word deur RAII-bewake verwyder: skryf-teikens word met die toetgeval vrygestel; gedeelde data-lêers word by die einde van die volledige loop (insluitend paniek-ontwikkeling) verenig verwyder. `1m`, `4k` in skenaam verwys na blokgrootte; ewekante lees en skryf verplaas elkeen 64MiB.
- `req`: HTTP/1.1 en HTTPS langverbinding-hergebruik, 16 konkurrente versoek en 64KiB antwoordlys.
  - Kliënte: `hio::req`, hoëvlak asinkrone `reqwest` (`resp.bytes().await`) en laevlak `hyper 1.x`; bediener is buite meet-batch bewoon; asinkrone kliënte val nie terug na blokkerende interfaces nie.
  - Billikheid: `hyper` het twee reëls: tokio enkel-draad (`hyper-ct`) en 4-werker multi-draad (`hyper-mt`), en gebruik dieselfde terugkoppelbediener as `hio`/`reqwest`, dieselfde HTTP/1.1-verbindinghergebruik, dieselfde TLS-verskaffer (rustls + Graviola) met sessietikette uitgeskakel; `reqwest` en `hyper` word afsonderlik aangedui en nie saamgevoeg nie. Rapporteer die muurkloktyd per versoek (`ns_med`) en versoeke per sekonde; groot-responsliggaamreëls word volgens byt-deurset gemeting.
- `tls`: TLS 1.3 volledige handdruk (`tls/handshake_full`), sessie-hervatting handdruk (`tls/handshake_resume`), 4KiB echo, 16MiB enkelrigting-stroom. `hio_tls` op `hio_tcp` teen `tokio-rustls`; bediener gebruik onafhanklike draad en runtime; volledige-handdruk groep ontaktiveer sessiekaarte; hervatting-groep bediener uit sessiekaart, kliënt hergebruik dieselfde sessie-opberging; echo en enkelrigting-stroom bou verbinding in eerste batch en hergebruik warm verbinding oor batches, meet slegs oordrag, meng nie handdruk by elke monster nie. Alle sokkels aktiveer `TCP_NODELAY`.
- `dns`: statiese rekord-tref, lus-UDP volle-pad navraag, 64 konkurrente selfde-naam navrae en suiwer kodeer/ontkodeer mikro-benchmark. `hio_dns` teen 'n minimaal `tokio`-basis: treffenscenario gebruik 'n nae hash-tabel as ondergrens; navraagscenario onaktiveer kas; meet slegs werklike oorkoste van kodeer, stuur/ontvang en onkodeer; `dns/singleflight_64` verifieer dat hio 64 wagters na een in-uit navraag saamvoeg, tokio basis stuur 64 datagrams. `dns/codec_encode_query` en `dns/codec_decode_reply_a4` gebruik dieselfde naam en dieselfde vier A-rekord boodskap, vergelyk `hio_dns` stapel kodeer/ontkodeer met `hickory-proto` 0.26. `hickory-resolver` sou 'n tweede volledige asinkrone DNS-stapel met heeltemal verskillende kas/transport/singleflight verstekwaarde invoer, dus word dit steeds nie ingebou nie.
- `mock`: `hio_mock` volle-lingtjie-echo-tergang en chaos-oorkoste-koers, geen mededingende produkte nie.

## Toets-aansluiting

trait is die inspanningsvlak: sinkrone scenario's implementeer `SyncCase`; asinkrone scenario's skryf een keer op `Drive`-aanpasser en instantieer vir alle runtimes; kanaal-biblioteek implementeer `ChanLib` (blokkerend), `MpmcLib` (multi-verbruiker) of gedeelde `RtLib` (asinkrone eindpunte, blokkerend en `rt` matriks deel een smaak) volgens topologie. Mededingers word per `bench-lêernaam`-kenmerk afgesny; `bench`-kenmerk sluit alles in; `monoio` word slegs onder Linux se `bench-monoio`-kenmerk gekompileer, tree nie in Darwin/Windows-afhanklikheidgrafiek nie.

Vinnige herhaling op die plaaslike masien:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

Benchmark-binêre gebruik `bench`-kompilasielad: Cargo forceer `panic = "unwind"` vir benchmark-teikens; `release`-lad gebruik `panic = "abort"`.

`--filter` filter per skenaionaam, `--imp` filter per implementasienaam, as subtekenreekse, oorlaebaar. 'n Enkele implementasie alleen uitvoer maklik om met `sample`, `perf`-profiel te koppel. `--exact` verander beide na volledige-reeks gelykheid: sommige skenaionawe is voorskrifte van maat-skenarios (`chan/rt_spsc_b100` en sy geforseerde SC-verwysing `chan/rt_spsc_b100_sc`), subtekenreeks-filter sal per definie albei rye kies, en prosesvlak-tellings kan nie per ry opgebreek word nie, slegs volledige-reeks-oenkoming kan 'n enkele ry kies. `--sec` stel die teiken-sekondes vir 'n enkele timing-voorbeeld, aanvaar slegs 0.001 tot 1, buite reikings gee 'n fout en stap, doen nie stil afdak nie; nadat filter geen meetbare toetsgevalle oorlaat nie, word ook met 'n nie-nul-koontrokop gepaai, en word die gebruiker aangemoedig om 'n wyer `--filter` te probeer.

Die deur `--out` gespesifiseerde verslaglêer word na elke voltooide toetgeval herskryf; as 'n enkele geval vasloop, word voltooide gevalle steeds in die lêer bewaar en kan met per-kategorie herloop-resultate saamgesmelt word; slegs normale onttrekking verteenwoordig 'n volledige loop; die versamelaar bepaal steeds met uitkode en registre-vingerafdruk of resultate bruikbaar is.

Eenkliek-evaluering en dokument-oplewering (die gasheerlys staan in die geëksporteerde array van `~/.config/action/bench.js`; vir 'n enkele `--local`-hardloop is hierdie konfigurasie nie nodig nie):

```sh
./bench/suite/bench/bench.js                        # Alle gasheers
./bench/suite/bench/bench.js --local                # Werk slegs die plaaslike masjien by (gebruik hostname as verstek)
./bench/suite/bench/bench.js --local c1             # Werk slegs die plaaslike kas met die naam c1 by (of --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # Herloop slegs die aangeduide gasheers en voeg die bestaande kasse van die ander gasheers by
./bench/suite/bench/bench.js --local c1 --offline   # --offline kan met enige modus gebruik word om S3-oordragte oor te slaan en bestaande SVG-skakels te behou
./bench/suite/bench/bench.js --render --offline     # Hervertoon slegs die grafieke en dokumentasie op grond van die kas
```

Elke gasheerkie werk onafhanklik: 'n mislukking op een beïnvloed nie die ander nie; 'n mislukte gasheerkie sal nie outy resultate gebruik om die huidige verslag oor te skryf nie; gedeeltelike opdaterings (`--local` / `--host`) behou standaard die bestaande kasse van die ander gasheerkies en voeg 'n samevattiging na voltooiing van die oplewing. Linux-gasheerkies gebruik standaard inheemse `glibc` (`unknown-linux-gnu`) om die evaluering te compileer en uit te voer, om die `musl`-toewyser se uitwerking op deurvoering-data te vermy. As mislukte gasheerkies bestaan, lys die skrip die misluk-oorsake na voltooiing van die oplewing en sluit met 'n nie-nulkode af.

## Prosesvlak-bewys

`./tool/perfAudit.js` versamel bewys wat stabiele mediaan nie kan antwoord nie, en skryf uit na `target/perf/<run_id>/<host>/`; stap of ontving 'n seintekst en skoonmaak die tydelike bladwerk:

```sh
./tool/perfAudit.js hyperfine   # koue opstart: net/tcp_conn_rate en fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` gebruik verkieslik `sync; echo 3 > /proc/sys/vm/drop_caches` as `--prepare`; wanneer die kern dit verwerp, val dit terug op 'n langer opwarmfase; `asm` bou `hio --bench audit_atomic`-produkte en gebruik dan `objdump` om masjiene-kode vir gespesifiseerde simbole te onttrek (die teiken kan met `--package`/`--bench`/`--example` gewysig word); `mca` stuur dieselfde simbool na `llvm-mca` om 'n flesnek-tabel uit te voer; `strace` tel stelselaanroepings soos `epoll_wait`/`io_uring_enter`/`read`/`write`. `--runs` word geverifieer as 'n positiewe heelgetal, `--warmup` as 'n nie-negatiewe heelgetal, `--symbol` moet na kommafiltering minstens een simbool behou; slegs subbevels wat werklik uitgevoer word, skep die ooreenstemmende uitvoer-ondirectorie. Die hulpprogram vereis inheems plaaslike kompilering; verre hosties het tans geen eenheidlike roete nie – jy kan hierdie skrif inheems op die teikenmasjien via SSH uitvoer (`tool/testRun.js` en ander uitvoering-omhulsels is nog nie in `perfAudit.js` geïntegreer nie, dit word later gekoppel).

## Laai-onafhanklike per-eenheid werk

`./tool/insBench.js` gebruik `perf stat` om te tel hoeveel werk 'n skenario doen, in plaas van hoeveel tyd dit kos: bureprosesse, tikkels en frekwensiebo-grens sal `ns_med` met dertig persentasiepunte beweeg, maar die instruksiegetal bly konstant. Gebruik dit dus om te beoordeel "het die verandering werklik minder gebruik", en gebruik `ns_med` slegs om te bepaal "hoe lank moet die gebruiker wag".

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` bedek die hele benchmark-proses: verhit, kalibreer en meet monsters dra almal dieselfde reël; die gereedskap herbou dus die werklike eenhede wat die proses verwerk volgens `hio_bench` se monsterstruktuur (`iter`, `lat_iter`, `retry_cnt`), dan omreken na per-boodskap (of per-byt, per-bewerking) instruksies, siklusse, takings, tak-mis en L1-mis. `--repeat` neem mediaan en gee die variasiekoeffisiënt tussen herhalinge; instruksietelling hermetings onder dieselfde bou het baie klein variasie; kruissessie het 'n bietjie sistematiese foute weens verskillende kalibreertrap-proporsie. `--base` wissel basis en huidige binêre beurtelings per ronde, meer drift-weer as enkel-ronde volgorde loop.

`--check` voer die ingeboude selfkontrole uit. Rigting: `TypedSelect` is die tipeskulp van `Select`; die instruksies per eenheid vir die twee reëls moet binne toleransie ooreenstem; nadat die selekteur-wekpad geoptimaliseer is, moet instruksiegetal en siklusgetal beiden daal en in dieselfde rigting as veranderinge in `ns_med`.

Benchmark-filtering verstek is subtekenreeks-oenkoming en telling is heelproses, dus slegs 'n enkele ry per keer getoets: wanneer 'n meerdere-ry-tref voorkom, gebruik die gereedskap outomaties `--exact` om te her probeer, en rapporteer slegs 'n fout wanneer steeds nie gekies kan word, nie 'n uitgedunde foutiewe getal nie. `perf_event_paranoid` te hoog gee ook 'n fout en stap, keur nie stil 0 terug nie.

## Indikators

Elke item kalibreer eers die aantal iterasies totdat 'n batch die steekproefvenster volledig vul, waarna vyftien steekproefitems gety word en die mediaan, mediaan absolute afwyking, P05 en P95, sowel as die P50 / P99 / P999 stertvertraag afgeleë uit 128 individuele enkeloperasie-ondersoeke gerapporteer word; wanneer 'n enkele operasie korter duur as die platform se klokgranulariteit, ty die ondersoek outomaties oor 'n batch van verskeie operasies en skaleer dit om, en word dit in batch in `lat_iter` opgeteken om te voorkom dat nanosekonde-bestro operasies na 0 gekwantiseer word. In vaste batch-senarios (bv. 'n volledige lêerskakel) kan enkeloperasies nie apart gehanteer word nie; dan word die bo-stert van die volledige batch as vervanger gebruik en bly die veld intact (`lat_iter` is 0). Deurspek word in `Work`-eenhede uitgewys: byte-rye verskaf bandbreedte, boodskap-rye verskaf msg/s, en operasie-rye verdraai geen byte-tempo nie. As 'n steekproef se absolute afwyking meer as 10% van die mediaan is, of P95 meer as 1.5 keer die mediaan is (sporadiese stilstande), word tot by twee ekstra groepe hergemeet en die groep met die kleinste dispersie gebruik; die aantal hermetings word per ry opgeteken om te voorkom dat tydelike besetting op 'n gedeelde masien die samenvatting besmet. Wanneer meer as een hio-implementasie vir dieselfde scenario geregistreer is, gebruik die samenvatting die vinnigste een om teen die beste kompeteer te vergelyk. Vordering word op standaardfout gegee, en standaarduitvoer bly suiwer JSON vir die versamelaar om te lees.

By interkern blokkerende kanaal-senarios lê die draadbeplanningsreg by die bedryfstelsel; die selfde opbou kan konsekwent in een van twee verskillende opwekpatrone beland, en die mediaan van 'n enkele ronde kan hiermee verskeie keer verander. 'n Verskil van minder as 'n faktor 2 behoort nie uit 'n enkele ronde geoordeel te word nie; herhaal die versameling of verhoog `--sec` voor jy vergelyk.

${ ./bench/detail.md }
