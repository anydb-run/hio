# hio_bench

hio komponentide üle-aegsuste vaheline võrdlev testimiskomplekt. Kõik põhikatsed – `buf`, `slab`, `queue`, `spawn` (sealhulgas tuumadeülene võrgustiku äratus ja blokeerimise maha laadimine), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns` ja `mock` – on hio rakendusega integreeritud ning neid võrreldakse konkurentide omadega samas masinas.

Iga sihtmasin töötab reaalriistvaral natiivselt, heterogeenseid simulaatoreid ei kasutata: kompileerimisvõimekusega masinad kompileerivad ja käivitavad kohapeal; `build: false` puhul on tegemist puhtalt käivitava seadmega (nt `6t`), mille jaoks `build.js` määratud ehitusmasin teeb ristkompileerimise, toode jaotatakse reaalmasinale ja käivitatakse natiivselt. Tulemused kogutakse masinit kaupa JSON-ina, ühendamisel kontrollitakse deterministlikku sõrmõjajälge, lõppjärgus koostatakse dokumendis jõudluse peatükk.

${ ./bench/overview.md }

## Õiglasus ja metaandmed

Iga tulemusrida kannab `meta`: teostuskirjastiku versioon, kompileerimise omadused, runtime'i lõimituste arv, alamsüsteemi sündmusreageerija (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), kas Direct I/O, kas SIMD, läbetäitmata põhjus ning `hio` runtime'i tegelikult kehtiva riistvarataseme kokkuvõte `meta.profile`.

Kui Linuxi masina tuum ei toeta `io_uring`i (nt `6t` puhul Linux 4.9), käitavad kõik `hio` stsenaariumid automaatselt `epoll`i tagasirke kaudu; `compio` ja `monoio` jäetakse sellel masinal vahele, mis ei mõjuta Linuxi sõrmõjajälge. Välistatud ridade ei varjata nulliks, algne JSON sisaldab `meta.skip_reason`; üksikasjalik tabel loetleb ainult tegelikult mõõdetud ridad, välistatud ridad ei osale kokkuvõttes. Säilitusfaasis tuvastatud rikke kahjustavad samuti ainult ühte rida: kui testijuhtumi mõõtmislõimitus viskab vea (nt tuum keelab pesa), püüab põhimõõtmisraamistik selle paniku kinni, märgib kogu rea välistatuna ja toob välja põhjuse, ülejäänud ridad mõõdetakse edasi — mitme masina andmekogumine ei nullita ühe keskkonnaviga tõttu.

Direct I/O ridad mõõdavad sihthelget registreerimisperioodil: `HIO_BENCH_DIRECT_DIR` määratud kaust on eelistatud ja ainus, kui see pole määratud, uuritakse järjest süsteemi ajutist kausta, `/var/tmp` ja praegust kausta; `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) — ükskõik millise ebaõnnestumise puhul jäetakse vahele, mitte kunagi ei lange vaikuselt lehekülgede puhverile, märkides samas `direct = true`. `compio` puhul on Linuxi `reactor` väli märgitud kui `io_uring`.

`meta.profile` salvestab `Runtime::profile()` ja `Runtime::cap()` teatatud tegelikult kehtivad väärtused; `preset` märgib eraldi taotletud profiili. Vald hõlmavad `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` ja `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` ja `poll_us`, `net_busy_poll_us`, `napi` ning võimekusbitid `cap_sqpoll` / `cap_iopoll` / `cap_napi`. Tuumast keeldunud või langetatud `SqPoll` / `IoPoll` / NAPI ilmuvad tagasilangenud `interrupt` ja `napi = false` kujul; taotletud väärtust ei esitata tegelikkusena.

Üksikmasinas arvutatakse kiirendustegur esmalt rühmas, kus `direct`, lõimituste arv, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, võimelisusbitid, `sq_cap` ja `max_blocking` on kõik samad; keelatud on panema Direct I/O ja lehekülgede puhvri, ühe- ja mitmelõimituse või erineva riistvarataseme ridad samasse keskmisse.

Masinatevaheline kokkuvõte liidetakse samuti masinast sõltumatute taotlusvõtmete (stsenaarium, `direct`, lõimituste arv, `preset`, pollimisstrateegia, NAPI ja võimelisusbitid) alusel; `page_byte`, `sq_cap` ja `max_blocking` kehtivad ainult kohaliku aususe võtme sees; seega ka erinevate masinate leheküljesuuruse või ringusügavuse erisused võimaldavad koondada üheks geomeetriliseks keskmiseks, mitte murra teineteisest eraldatuteks rühmadeks. Profili puuduvad konkurendiridad järgivad sama stsenaariumi vaikimisi `hio` rea rühmitust, et kontrollrühm kehtiks edasi; täielikult ilma `meta`ta ajalooline vahemälu klassifitseeritakse eraldi vanade andmete rühma, ei segata mõõdetud tasemete arvutusega. `reqwest` ja `hyper` on igaüks oma eraldi rida, ei liideta üheks kõrgetaseme/alandtaseme kliendiks. Algne üksikasjlik andmekogum säilitab kõik ridad ja metaandmed, et tingimustel tagasi kontrollida.

### Riistvaraprofiil ja NAPI võrdlus

`net/tcp_echo_64b`-i puhal, lisaks vaikimisi `hio` reale, on registreeritud kolm eksplitseeritud profiili võrdlust ja üks NAPI võrdlus; kõik kasutavad eraldi implementatsiooni järelliidet, seega olemasolevate vaikimisi ridade ID ja semantika ei muutu ning need ei satu vaikelikesse keskmisse:

- `hio-latency`: `.preset(ProfilePreset::Latency)`, lühendab aegrida sammu ja kitsendab teele ootava eelarve; preset ei tuletada pollimist režiimi.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, süvendab rõngu sügavust ja suurendab teele ootava eelarve.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, kitsendab rõngu sügavust ja blokeeriva baseni limiiti.
- `hio-napi`: loeb proovimise runtime'i taseme, määrab `napi = true` ja määrab pesa busy-poll eelarve, draiver registreerib NAPI tegelikus kordis. Mõõdetakse ainult Linuxil, kui tuum aktsepteerib registreerimist (`Runtime::profile().napi` on tõene); muul juhul märgitakse rida põhjusega `meta.skip_reason` ja see ei kuulu üksikasjalikku tabelisse.

Nimetatud võrdlusridad on üksikasjalikus tabelis paralleelselt vaikimisi `hio` ridadega; ülevaate geomeetriline keskmine arvestab ainult konkurentidega samas rühmas olevaid vaikimisi ridade, profiili ja NAPI read ei satu vaikelikesse keskmisse.

Ülevaade esitab esmalt kõigi võrreldavate stsenaaride ja kategooriate geomeetriline keskmine kiiruskord, seejärel iga stsenaariumi kohta kiireim hio implementatsioon, parim konkurent ja mõlema mediaanne kestus. Kui tulemused pärnevad ainult ühest masinast, märgitakse see otse testitud masinaga, ilma et see esitletaks mitme masina kokkuvotena.

NAPI on vaikimisi välja lülitatud, selgituslik taseme mõjutab ainult kontrollridade; vaikimisi `RuntimeBuilder::new()` kasutab endiselt `Balanced` taset. Uute kontrollridade lisamine muudab registri sõrmõjajälge, tulemusi ühendades tuleb kõigil masinatel sama kordi alusel täielikult uuesti käitada.

## Stseenid

- `buf`: eraldamine ja vabastamine (neli astet: 64B–1MB), käepide kloonimine, osavõte, kirjutus täitus. `hio_buf` võrreldes `Vec`-i ja `bytes`-i. Eraldamine, baseni hõivamine, osavõte ja `bytes`/`hio_buf` käepidekloonid ei liiguta bajte, vaid aruandlevad toimingute arvu sekundis; ainult `Vec` tükikeste kopeerimine ja kirjutus täitus aruandlevad baidri kiirusega.
- `slab`: pesa registreerimine ja tühistamine ning kuuma võtme otsing. `hio_slab` tihed `Slab` võrreldes põlvkondeta kontrolli `slab`-iga; põlvkondelisega `GenSlab` ja lehekäsikindlusega `PagedSlab` võrreldakse lisaks samuti põlvkondi kontrolliva `slotmap`-iga; kaitsekihi enda kulu ja konkurentide põlvkondeturvalisuse hind on eraldi näha.
- `queue`: ühe lõimituse ringikulu, tuumadevahelised ühe tootja ühe tarbijaga ja nelja tootja nelja tarbijaga väljalaske. Maht 1024 `SpscRing`, `MpmcRing`, `OneSpsc` võrreldes `crossbeam-queue` `ArrayQueue`-ga; SPSC ring lisaks `rtrb`-ga; piiramata segmenteeritud `SpscSeg`, `MpmcSeg` võrreldes `SegQueue`-ga. Tuumadevahelistes stsenaariumites on igas partis 65536 sõnumit, fikseeritud partidega ajastamine; tabelis üksikkulu ja saba latentsus ongi selle partie kulu, läbitulemus on teisendatud sõnumiteks sekundis. Tuumadevahelised partiad suunavad ülesandeid ainult püsivasse töötiiki, ei taasta lõimituse.
- `spawn`: tühi ülesande loomine ja kokkusaamine, tahaandmise ringikulu, 64 ülesande parti loomine, tuumadevahelise võrgu kaugärkamine, üksik ja 64 paralleelne blokeeriva ülekand. `hio_exec` võrreldes `tokio` (ühe- ja mitmelõimitus), `smol`, `compio`, Linuxil lisaks `monoio`; `spawn/remote_wake` suunab `hio_mesh::Sharded` nelja püsiva tükina vahel ringi; `spawn/blocking_round` ja `spawn/blocking_batch64` võrdlevad `hio_exec::spawn_blocking` `tokio::task::spawn_blocking`-ga, mõlemad säilitavad runtime'i vaikimisi blokeeriva tiigi laiuse (hio vaikimisi piir 16, tokio vaikimisi 512). Mitmelõimituse `tokio` rida suunab parti ülesandeid tegelikult work-stealing töö lõimitustele `tokio::spawn` kaudu, mitte `LocalSet`-is tühjalt pöörlema.
- `timer`: uneks seadistamise tühistamine, tuhandete paralleelse une parti aegumine, valmisoleku otsuse timeout kiirrada. Virtsuaalkella stsenaariumid (`timer/fire_batch_virtual`, hio ja ajapausiga tokio) ja reaalse seinakella stsenaariumid (`timer/fire_batch`, muud runtime'id) kasutavad erinevaid stsenaariumi ID-d; raport ei sega kahte kella samasse võrdlusse. Iga stsenaariumi `Work::Op` parti lugemine (parti × paralleelsus) on kõikidel runtime'idel ühtne.
- `sync`: konfliktita eraldatud lukk, kirje/lugemise lukk jagatud lugemine ja eraldatud kirjutus, signaal, oneshot, piiratud mpsc, teavitus pingpong. `hio_sync` ja `tokio::sync` võrreldakse igas oma runtime'i samas stackis.
- `signal`: iga vooru saadetakse iseendale üks signaal ja oodatakse kohale jõudmist; mõõdetakse tuumi edastamine ja runtime'i äratus tee. `hio_signal` kasutab `SIGUSR1`-t, `tokio::signal` kasutab `SIGUSR2`-t; kaks signaali käsitlejat võivad samas protsessis koos eksisteerida; stsenaarium registreeritakse ainult Unixi platvormidel.
- `chan`: blokeeruv täismatriks ja sama stacki asünkroonne matriks.
  - Blokeeruv matriks: maht 1, piiratud 100, piiramatu; katteb `spsc`, `mpsc` (1/2/4/8/16 tootjat) ja `mpmc` (2/4/8/16 sümmeetriline väljalaske), lisaks `select` (pollimine/juhuslik/kaaluv), kaaluga mitmesuunaline mürdmine (`multiplex`), oote rühm ja asünkroonne `oneshot`.
  - Konkurendid: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; `hio_chan` on täielikult ühendatud. Blokeerivate parteide tootjad/tarbijad püsivad protsessitasandi töötiigi sees, partiis suunatakse ainult ülesandeid.
  - Asünkroonne matriks `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, ning mahtu 1 peatumisridad `rt_spsc_park`, `rt_mpsc4_park` ja sundasümmeetrilised kontrollridad `rt_spsc_park_asym`, `rt_mpsc4_park_asym` (teostuse nimi `hio-chan-asym`), läbitulemus ridade sunnitud SC kontrollridad `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc` (teostuse nimi `hio-chan-sc`).
  - Ühiku valiku reeglid: kui mahtuvus on `<= 256`, kasutab `bounded_async` vaikimisi sümmeetrilist SC-d; seisvate ridade `_asym` võrdlus sunnib vastaspoolt; `./tool/benchGuard.js` kasutab kahe rühma mediaani suhet regressiooni küüse seadmiseks. `rt_select4_typed_rr` ja `rt_select4_rr` kasutavad sama protokollit ja samu parameetreid, ainus muudatus on selektori asetus `TypedSelect`-ga (`Select` isomorfne tüübikere), et kinnitada, et tüübikere ei too kaasa lisakulu; `rt_*_local_b100` kasutab `!Send` lokaalseid lõpppunkte, mis on registreeritud ainult ühe lõngaga `HioCore`-le.
  - Konkurentide meetod: `hio_chan` asünkrooned lõpp-punktid töötavad `hio_exec`-is, `select` kasutab `SelectMode::Rr`, `multiplex` kasutab nelja sõltumatut ringi `Multiplex`-i, `oneshot` kasutab natiiivi teostust; `tokio` spsc/mpsc kasutab `tokio::sync::mpsc`-i, `rt_select4_rr` ja `rt_multiplex4` on mõlemad nelja sõltumatu kanaliga vahelduva alguspunktiga `tokio::select!` (tühistamisel ohutu, ei kaota sõnumeid), `rt_oneshot` kasutab `tokio::sync::oneshot`-i, `rt_mpmc4_b100` jäetakse vahele, sest mpsc vastuvõtjat ei saa kloonida; `async-channel`, `kanal` ja `crossfire` ei oma natiiivi neljaliitelist asünkroonset select/multiplex-i, nende ridad kasutavad tegelikult peatumist teostavat ausat `select`-i, `rt_oneshot` on sõltumatu saatjaülesandega, mis hoiab vastuvõtjat peatatuna, `async-channel`/`kanal` oneshot kasutab `bounded(1)`-i ühekorra üleandmise simuleerimiseks.
- `net`: loopback TCP, UDP ja Unix domeni stsenaariumid.
  - Stsenaariumid: 64B kaja, 64 ühenduse paralleelne kaja, 4KiB neljakihi proksi, 64KiB toruvool, ühenduse loomiskiirus, UDP pingpong, 64 paketi UDP partii, `net/udp_managed_64` (sama loopback serveril halduspooli poolitatud paketite vastuvõtt vs klassikaline kutseja puhverdatud vastuvõtt), Unix domeni kaja ja nelja tuuma kajavõrk.
  - Konkurendid: `std::net`, `tokio`, `smol`, `compio` (Linuxil ka `monoio`) ja `hio_tcp`/`hio_udp`/`hio_uds`.
  - Ühelõimituse mudel: ühe ühenduse kaja, neljakihi proksi, UDP pingpong, 64 paketi UDP partii, ühenduse loomiskiirus (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) ning kaks toruvoolu (`net/tcp_pipe_64k`, `net/uds_echo_64k`) — kliendi ja serveri ülesanded jagavad sama runtime'i lõimitust, kooskõlas `tokio`/`smol`/`compio` vastasmudelitega, et vältida lõimitustevahelise ärkamise programmeerimiskulu lisamist edastuse kulule. `net/udp_batch_64` hio rida kasutab ainult 1 lõimitust, mõlemad otsad kasutavad mitteblokeeruvat partiivastuvõttu koos tahaandmise edasijõudmiseks, ei lähe draiveri peatamisse.
  - Kahe tööjoone mudel: 64 ühendusega kajastus (`net/tcp_echo_multi_64`) ja `net/udp_managed_64` haldatud/klassikalise lahenduse puhul säilitavad eraldi serveritööjooned. hio puhul kasutab esimene 2 tööjoont (1 klient + 1 server), `std` versioon kasutab püsivat tööjoonte hulka: testi esimesel käivitusel luuakse tööjooned vastavalt paralleelsete ülesannete arvule ning järgmistes käivitustes kasutatakse neid uuesti. Mõõdetakse ainult ühetuumalist asünkroonset mudelit ning seda ei segata sama tuumade arvuga mudelitega.
  - Rakenduse struktuur: `bench/suite/src/case/net/scene.rs` kasutab `NetRt` sobitustraiti, et iga stsenaariumi keha kirjutada vaid üks kord; `tokio`, `smol`, `std` ja `compio` (Linuxi puhul lisaks `monoio`) peavad rakendama ainult tüübid ning saatmis- ja vastuvõtuadapterid. `hio` säilitab spetsiaalsete tööjoonte ja võrgustiku tõttu eraldi rakenduse, kasutades ümber ainult konstante ja registreid.
  - Elutsükkel: stabiilse stsenaariumi registreerimisel luuakse ainult tööaja käsitleja, sokette ega tööjooni ei luua. Pärast esimest `prep`-etappi, mil ahel luuakse, kasutatakse seda järgmistes käivitustes uuesti; hävitamisel suletakse ühendused ja tööjooned vabastatakse.
  - Protokolli üksikasjad: hio ühendused taaskasutatakse partiide vahel, kõigis TCP pesades on lubatud `TCP_NODELAY`, täielik `write_all`, EOF kontrollitakse `got == 0` kaudu ning puhastatakse ja sulgemine.
- `fs`: 64MiB järjestikune lugemine (1MiB blokid), 4KiB juhuslik lugemine (kuum lehekülgede puhver), 64MiB järjestikune kirjutamine (1MiB blokid), failide avamine/sulgemine, 4×4KiB partiivectorkirjutamine, lisaks hio poolt 4KiB Direct juhuslik lugemine, 4KiB Direct juhuslik kirjutamine ja QD=16 kõrge järjekulgasemega Direct lugemine.
  - Konkurendid: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` ja `hio_fs` võrreldud samal masinal.
  - Puhvrid ja koristamine: puhvrid on ajastamise tsükli väljast eelalotsetatud ja partide lõikes korduvkasutusel, kirjutamisihesed on eksplitsiitselt `truncate`-itud. Ajutised failid kustutatakse RAII kaitsme kaudu: kirjutamisihesed vabanevad testijuhtumi vabastamisel, jagatud andmefailid kustutatakse ühtlasi kogu käigu lõpus (ka paniku laiendamisega). Stsenaariuminimes `1m` ja `4k` tähendavad blokki pikkust; järjestikune lugemine ja järjestikune kirjutamine viivad igaüks 64MiB.
- `req`: HTTP/1.1 ja HTTPS pika ühenduse korduvkasutus, 16 paralleelset päringut ja 64KiB vastuskeha.
  - Kliendid: `hio::req`, kõrgetaseme asünkroonne `reqwest` (`resp.bytes().await`) ja alandtaseme `hyper 1.x`; server püsib ajastamispartide väljast, asünkroonne klient ei lange blokeeriva liideseni.
  - Õiglus: `hyper`-l on kaks rida – tokio ühe tööliini (`hyper-ct`) ja 4 tööliini (`hyper-mt`) – ning need kasutavad `hio`/`reqwest`-iga sama loopback-serverit, sama HTTP/1.1 ühenduse taaskasutust ja sama TLS-i pakkujat (rustls + Graviola); session ticket on keelatud. `reqwest` ja `hyper` on märgistatud eraldi ja neid ei ühendata. Aruanne sisaldab iga päringu seinakellaaega (`ns_med`) ja päringuid sekundis; suurte vastusekehade ridade puhul esitatakse läbilaskevõime baidlites.
- `tls`: TLS 1.3 täielik käsitlus (`tls/handshake_full`), sessiooni taastamise käsitlus (`tls/handshake_resume`), 4KiB kaja, 16MiB ühesuunaline vool. `hio_tls` töötab `hio_tcp`-il võrreldes `tokio-rustls`-iga; server kasutab sõltumatut lõimitust ja runtime'i, täieliku käsitluse rühmas on sessiooni piletid keelatud, taastamisrühmas väljastab server piletid ja klient korduvkasutab sama sessioonihoidust; kaja ja ühesuunaline vool korduvkasutavad kuuma ühendust esimese partie järgi, mõõdetakse ainult edastust, ei segata käsitlust iga proovi sisse. Kõik pesad on `TCP_NODELAY` lubatud.
- `dns`: staatiliste salvestiste osutus, loopback UDP täielikuauditi päring, 64 paralleelset sama nime päring ja puhas kodeerimis-dekodeerimise mikropõhimõõtmis. `hio_dns` võrreldes minimaalse `tokio` baasjoonega: osutuse stsenaariumis kasutatakse paljat hajutustabelit alumise piirina, päringu stsenaariumis lülitatakse puhver välja, mõõdetakse ainult kodeerimise, saatmise/vastuvõtu ja dekodeerimise tegelikku kulu; `dns/singleflight_64` kinnitab, et hio liidab 64 ootajat üheks käivaks päringuks, tokio baasjoon saadab 64 andmesidet. `dns/codec_encode_query` ja `dns/codec_decode_reply_a4` kasutavad sama nime ja sama nelja A salvestisega sõnumit, võrreldes `hio_dns` stacki kodeerimis-dekodeerimist `hickory-proto` 0.26-ga. `hickory-resolver` tooniks teise puhver/edastus/üksikkäituse vaikimistest täiesti erineva täieliku asünkroonse DNS stagi, seega ei ühendata endiselt.
- `mock`: `hio_mock` koguahelakuupäringu regressioon ja kaos kordi kordaja, konkurendid puuduvad.

## Hindamisse integreerimine

trait on ühenduspind: sünkroonsed stsenaariumid teostavad `SyncCase`, asünkroonsed stsenaariumid kirjutatakse `Drive` adaptoris üks kord ja instansitakse kõikidel runtime'idel, kanalikirjastukud teostavad topoloogia järgi `ChanLib` (blokeeruv), `MpmcLib` (mitu tarbijat) või ühise `RtLib` (asünkroonsed lõpp-punktid, blokeeruv ja `rt` matriks jagavad ühte varianti). Konkurendid kargatakse eraldi `bench-kirjastikunimi` omadusega, `bench` omadus sisaldab kõiki; `monoio` kompileeritakse ainult Linuxi `bench-monoio` omaduse all, ei kuulu Darwin/Windows sõltuvusdiagrammi.

Kohaliku masina kiire iteratsioon:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

Põhimõõtmise binari kasutab `bench` kompileerimise taset: Cargo sunnib bench sihi jaoks `panic = "unwind"`, kui `release` tase kasutab `panic = "abort"`.

`--filter` filtreerib stsenaariumi nime, `--imp` filtreerib implementatsiooni nime alustähtena; nad on kombineeritavad. Ühe implementatsiooni eraldi käsimine hõlbustab `sample` ja `perf` profiile. `--exact` muudab mõlemad täissõnade võrdluseks: mõned stsenaariumi nimed on kaasmaaliste eesliideteks (`chan/rt_spsc_b100` ja selle sümmeetrilise SC võrdlus `chan/rt_spsc_b100_sc`), alustähe filtreerimine valib kindlusti mõlemad read, protsessitasandi loendus ei saa jagada ridadeks, ainult täissõna sobitusega saab ühte rida eraldi valida. `--sec` määrab ühe mõõtmisproovi sihtmärgisekundid, aktsepteerib ainult väärtusi vahemikus 0.001–1; vahemikust väljas väärtuse puhul väljub kohe vea ja protsess lõpetab, vaikne lõikamine puudub; kui pärast filtreerimist ei ole ühtegi mõõdetavat juhtumit, lõpetatakse samuti mitte-null koodiga ja soovitatakse laiema `--filter`-iga uuesti proovida.

`--out` määratud raportifail kirjutatakse üle iga lõpetatud testijuhtumi järel; ühe testijuhtumi kleepumisel jäävad juba lõpetatud testijuhtumid faili säilu, neid saab ühendada kategooria järgi uuesti käituda tulemustega; ainult normaalne väljumine esindab kogu käigu täielikkust, koguja määrab tulemuse kasutuskõlblikkuse väljumiskoodi ja registri sõrmõjajälje põhjal.

Üheklahviga läbitulemustestamine ja dokumendi renderdamine (masinate loetelu on `~/.config/action/bench.js` eksporditud massiivis; ainult `--local` käitamisel pole seda seadistust vaja):

```sh
./bench/suite/bench/bench.js                        # Kõik hostid
./bench/suite/bench/bench.js --local                # Uuenda ainult kohalikku masinat (vaikimisi kasutatakse hostname'i)
./bench/suite/bench/bench.js --local c1             # Uuenda ainult kohaliku masina vahemälu, mille nimi on c1 (või --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # Käivita ainult määratud hostid uuesti ja ühenda ülejäänud hostide olemasolev vahemälu
./bench/suite/bench/bench.js --local c1 --offline   # --offline sobib mis tahes režiimiga; jätab S3 üleslaadimise vahele ja säilitab olemasolevad SVG-linkid
./bench/suite/bench/bench.js --render --offline     # Renderda diagrammid ja dokumendid uuesti ainult vahemälu põhjal
```

Iga masin töötab iseseisvalt: ühe masina ebaõnnestumine ei mõjuta ülejäänud masinaid, ebaõnnestunud masin ei kirjuta vanu tulemusid üle praeguse aruande; osaline uuendus (`--local` / `--host`) säilitab vaikimisi ülejäänud masinate olemasoleva vahemälu ja liidab kokkuvõtte pärast renderdamise lõppu. Linuxi masinad kasutavad vaikimisi natiivset `glibc`-i (`unknown-linux-gnu`) kompilamiseks ja läbitulemustestamise käitamiseks, vältimaks `musl` eraldaja mõju läbitulemusandmetele. Kui esineb ebaõnnestunud masinaid, loetleb skript renderdamise järel ebaõnnestumiste põhjused ja lõpetab mittenullise koodiga.

## Protsessitasandi tõendid

`./tool/perfAudit.js` kogub tõendeid, mida staatse mediaan ei suuda vastata; väljund on fikseeritud `target/perf/<run_id>/<host>/`-ks; väljumisel või signaali kättesaamisel ajutised kaussad puhastatakse:

```sh
./tool/perfAudit.js hyperfine   # kujul käivitamine: net/tcp_conn_rate ja fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` kasutab eelistuslisana `sync; echo 3 > /proc/sys/vm/drop_caches` käsu `--prepare`-ks; kui tuum keeldub, langetatakse pikemaks soojendusajaks; `asm` koostab `hio --bench audit_atomic` toote ja seejärel kasutab `objdump`-i, et välja toota määratud sümbole masinkood (sihti saab muuta lippudega `--package`/`--bench`/`--example`); `mca` edastab sama sümboli `llvm-mca`-le, mis väljastab pudeli kaela tabeli; `strace` loendab süsteemikutsude `epoll_wait`/`io_uring_enter`/`read`/`write` jm arvu. `--runs` valideeritakse positiivse täisarvuna, `--warmup` valideeritakse mittenegatiivse täisarvuna, `--symbol` pärast komaga filtreerimist peab jääma vähemalt üks sümbol; ainult tegelikult käivitatud alamkäsud loovad vastavad väljund-alamäed. Tööriist nõuab kohalikku natiivkoompileerimist; kaugmasinal pole hetkel ühtset marsruuti, saab ise käivitada selle skripti sihtmasinal natiivselt SSH kaudu (`tool/testRun.js` jms käivitussedele ei ole veel integreeritud `perfAudit.js`-sse, lisatakse hiljem).

## Koormusest sõltumatu ühik töö

`./tool/insBench.js` kasutab `perf stat`-i, et lugeda, kui palju tööd teeb üks stsenaarium, mitte kui palju aega see võttis: naaberprotsessid, turbo sagedus ja sageduse piir suudavad nihutada `ns_med` mitme protsendipunkti võrra, kuid käsurea arv jääb samaks. Seega seda kasutatakse, et otsustada, kas muudatus on tõepoolest säästlikum; `ns_med` kasutatakse vaid, et hinnata, kui kaua kasutaja ootab.

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` katteb kogu põhimõõtmise protsessi: eelsoojenemine, kalibreerimine ja ajastuse proovid käivad kõik sama rida, seega tööriist taastab `hio_bench` proovistruktuurist (`iter`, `lat_iter`, `retry_cnt`) protsessi tegelikult töödeldud üksuste arvu, seejärel teisendab sõnumi kohta (või baidi, operatsiooni kohta) instruktsioonide, tsüklite, harunemiste, harunemiste vigade ja L1 puudujääkude arvudeks. `--repeat` võtab mediaani ja annab korduste vahelise variatsioonikoeitsiendi; sama ehituse all on instruktsioonide korduvmõõtmine väikese variatsiooniga, sessioonide vahel on kalibratsiooniringi osakaude tõttu väike süsteemnehälve. `--base` vaheldab baasjoone ja praegust binari iga ringi jooksul, mis on vastupidavam driftile kui ühe ringi järjestikune käitamine.

`--check` käivitab sisseehitatud enesekontrolli. Oodatav suund: `TypedSelect` on `Select`-i tüüpikate, ka rida ühiku kohta käivide arvudeks peaksid olema tolerantsi piires identsed; valiija ärkateede optimeerimisel käivituste ja tsüklite arv peaksid langema ning muutuma samas suunas nagu `ns_med`.

Bensi filtreerimine on vaikimisi alamjärjestuse sobitamine ja loendamine hõlmab kogu protsessi, seega korraga saab mõõta vaid ühte rida: kui tabatakse mitut rida, lülitub vahendaja automaatselt ümber `--exact`-iga uuesti katseks ja esitab vea alles siis, kui valik endiselt ei õnnestu, mitte avaldada lahjendatud valearvu. Kui `perf_event_paranoid` on liiga kõrge, esitatakse samuti viga ja lõpetatakse – vaikselt 0-na ei naasta.

## Näitajad

Iga sissekannet kalibreeritakse esmalt iteratsioonide arvni, kuni üks partii täidab proovimise akna, seejääl mõõdetakse aega viieks prooviks; aruandes esitatakse mediaan, mediaanse absoluutne kõrvalekalle, P05, P95 ning eraldi 128 üksiktoimingu otsinguga saadud P50 / P99 / P999 saba-läbipääs. Kui üksiktoiming on lühem kui platvormi kella graanul, mõõdab otsing automaatselt aja mitme toiminguga partii peal ja teisendab selle, partii suuruse kandub kirja `lat_iter`-väljasse, vältimaks nanosekundiklassi toimingute kvantiseerimist nulliks. Fikseeritud partii stsenaariumis (nt terved faili skannimine) ei saa eraldada üksiktoiminguid, seega kasutatakse kogu partii proovide ülemist saba asendusena ja hoitakse väljad täielikuna (`lat_iter` on 0). Läbitulemust väljendatakse `Work` ühikutes: baiteridu annab andmiskaardi, sõnumeridu annab msg/s ja toimingurid ei luua võnduvat baidikiirust. Kui proovi absoluutne kõrvalekalle ületab mediaani 10% või P95 ületab mediaani 1,5 korda (juhuslikud peatused), mõõdetakse uuesti maksimaalselt kaks komplekti ja valitakse väiksema hajuvusega komplekt; uuesti mõõtmiste arv kandub rida kaupa kirja, et jagatud masina hetkeline koormus ei määriks kokkuvõtet. Kui sama stsenaariumis on registreeritud mitu hio implementatsiooni, võetakse kokkuvõttes nendest kiireim võrdlemiseks parima konkurendiga. Edasiminek käib standardvea kaudu, standardväljund jääb puhta JSON-ina andmekogujale lugemiseks.

Tuumadevahelises blokeerivas kanali stsenaariumis on lõikude ajastamise õigus operatsioonisüsteemi käes; sama ehitus võib stabiilselt langeda kahesse erinevasse ärkumismoodi, mille tõttu üksikvoorude mediaan muutub mitmekordselt. Alla 2 korda erinevust ei tohiks üksikvooriga lõplikult otsustada – korrata andmete kogumist või suurendada `--sec` väärtust ja alles siis võrrelda.

${ ./bench/detail.md }
