# hio_bench

Viðmiðunarprófunarsafn hio-þáttarins yfir keyrsluumhverfi. Viðmiðunarhóparnir `buf`, `slab`, `queue`, `spawn` (þar á meðal kjarnayfirgripandi netvaktun og hindrunarlosun), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns` og `mock` hafa allir verið innleiddir í hio-útfærsluna og bornir saman við keppinauta á sama vélbúnaði.

Hver markvél keyrir á raunverulegu búnaði frægt, án ólíks flýtumáls: vélar með kompílunargetu kompíla og keyra á staðnum, hreint keyrslaútgöfnarbúnaður með `build: false` (t.d. `6t`) er x-kompílaður af kompílun vélinni sem `build.js` tilgreinir, og niðurstöðurnar eru birtar á raunvélinni og keyrðar frægt. Útkomur safnaðar eftir vél sem JSON, fingraförst ákvarðanlegrar er sannreidd við sameiningu, og í lok er teiknað sem frágangsgrein í skjalinu.

${ ./bench/overview.md }

## Sanngirni og frumgögn

Hver lína í niðurstöðunum bærir `meta`: útgáfu framkvæmdarbiblíótekins, kompílunarsnið, fjöldi þráða í runtíma, neðri atkvæmatjón (… `io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), hvort Direct I/O sé virkt, hvort SIMD sé virkt, ástæða sleppu, og samantekt á búnaðarstigi sem er í raun gildandi í `hio` runtíma: `meta.profile`.

Ef Linux kjarninn styður ekki `io_uring` á markvélinni (t.d. Linux 4.9 á `6t`), keyra allir `hio` atburðir með sjálfvirkri `epoll` afturhaldsgátt; `compio` og `monoio` eru sleppt á þeirri vél og hafa ekki áhrif á fingraförst Linux. Línur sem eru slepptar hulu ekki sem 0, upprunalega JSON-innihaldið bærir `meta.skip_reason`; nánagreiningartöflun sýnir aðeins raunverulega mældar línur, og slepptar línur taka ekki þátt í heildarsafni. Breytingar sem birtast í keyrslutíma hafa einnig aðeini áhrif á eina línu: þegar próf kastar villu í mæliþráð (t.d. kjarninn hafnar stólkvarfa) tekur spársetningargrindin við panik-kastinu, merkir heila línu sem sleppt og tilgreinir ástæðuna, en aðrar línur mæla til endar, og fleirkrossvél safn mun ekki hætta vegna umhverfisvillu á einum stað.

Direct I/O línur mæla á markmálm á skráningastigi: málmur sem `HIO_BENCH_DIRECT_DIR` tilgreinir er fyrsti og eindreginn, þegar ekki er settur eru rannsakaðir í röð: kerfislagur tilbragðsmálmur, `/var/tmp` og núverandi málmur; ef einhver af `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) mistekst er línan sleppt, aldrei stillt í haggóma til síðusafls með `direct = true` samfælt. `reactor` vörpunin í `compio` á Linux er skráð sem `io_uring`.

`meta.profile` skráir raunverulega gildi sem `Runtime::profile()` og `Runtime::cap()` tilkynna, en `preset` skráir óskað stig. Reiturar innihalda `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` og `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` og `poll_us`, `net_busy_poll_us`, `napi` og getustig `cap_sqpoll` / `cap_iopoll` / `cap_napi`. Kjarni sem hendir eða lægir `SqPoll` / `IoPoll` / NAPI birtist með afturvörpnum `interrupt` og `napi = false`, en óskað gildi eru ekki skráð sem staðreynd.

Á hverri vél er fyrst reiknað hraðaupphæfing innan hópa þar sem `direct`, fjöldi þráða, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, getu-vígur, `sq_cap` og `max_blocking` eru öll sömu; bannað er að blanda Direct I/O og síðusafl, eina þráð og mörgum þráðum, eða línur úr mismunandi búnaðarskrá í sama meðaltal.

Fleirkrossvél sameining sameinast aftur samkvæmt markvisu eiginleikum sem eru óháðir vélinni (atburður, `direct`, fjöldi þráða, `preset`, skoðunarskylda, NAPI og getu-vígur); `page_byte`, `sq_cap` og `max_blocking` eiga aðeini gildi sem jafnræðiseiginleikar á hverri vél fyrir sig; þess vegna geta mismunandi síðustærðir eða hringdýptir á mismunandi vélum samið einn ræð meðaltal án þess að brotna í ósamleit hóp. Keppendur línur án `profile` nýta hóp sama atburðar sjálfgefinn `hio` línu, til að tryggja að samanburðarhópur standi; sögu gögn án alls `meta` flokkast sérstaklega í eldri gögnahóp, ekki blandað við raunmældar skrár. `reqwest` og `hyper` standa hvert sérstak sem lína, ekki sameinað sem sama hárstiga/lágstiga viðmót. Upprunaleg nánagreining geymir allari línur og málupplýsingar, til auðveldrar endurskoðunar eftir skilyrðum.

### Vélbúnaðarstig og NAPI samanburður

Yfir sjálfstæða `hio` raðina í `net/tcp_echo_64b` eru tilgreind þrjú stig-samanburðar og ein NAPI-samanburður, allir með sérstökum frumheiti, þannig að sjálfstæð raða-ID og merking breytist ekki og þau komast ekki inn í sjálfstæðan meðaltal:

- `hio-latency`: `.preset(ProfilePreset::Latency)`, stytur tímahjól og þrengir í ferðum undirbúnað; forstillt stig leiðir ekki spurningsaðferð.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, djúpar hringdýp og eykur í ferðum undirbúnað.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, minnkar hringdýp og hámark kyrrsetningspotts.
- `hio-napi`: les búnaðarstig sem skynjari runtímainn finnur, setur `napi = true` og gefur stólkvarfa hreyfiskoðunar fjárhæfingu, og NAPI skráning gerist í raunverulegri uppsetningu af drifinu. Aðeins mælt á Linux þar sem kjarninn greiðir skráningu (`Runtime::profile().napi` sé satt); annars er ástæðan skráð í `meta.skip_reason` og línan kemur ekki fram í nánagreiningartöflunni.

Þessar samanburðar raðir eru birtar samhliða sjálfstæðri `hio` rað í yfirskra; rúmfræðilegt meðaltal í yfirliti telur aðeini sjálfstæðar raðir sem eru saman við keppendur, stig og NAPI raðir blandast ekki í sjálfstæðan meðaltal.

Yfirlitið gefur fyrst rúmfræðilegt meðaltal yfir hraðavöxtun allra samanburðanlegra atburða og flokka, síðan listar hraðasta hio-útfærslu, besta keppendur og miðgildis-tímar báðra aðila fyrir hverjum atburði. Niðurstöður frá einu vélinni eru beint tilgreindar sem mældar á þessari vélinni, ekki gerðar líkandi fleirra vélna samantekt.

NAPI er samkvæmt sjálfgefinu óvirkt, og berst sig bara á samanburðarlinnur; sjálfgefin `RuntimeBuilder::new()` keyrir samt `Balanced` stig. Nýjar samanburðarlinnur breyta skráningarfingraförsti, og við sameiningu niðurstaðna verður að endurtaka fulla keyrslu á öllum vélum með sömu kompílun.

## Atburðir

- `buf`: úthlutun og endurheimt (fjögur stærðir 64B–1MB), handfangsklónun, bilmyndir, skriftaútfylling. `hio_buf` er borinn saman við `Vec` og `bytes`. Úthlutun, pottupptaka, bilmyndir og handfangsklónun `bytes`/`hio_buf` flytja ekki bítar, einungis sýna aðgerðir á sekúndu; aðeins heildarklónun `Vec` og skriftaútfylling sýna bítahraða.
- `slab`: einingasráð og -afritasending og heitakostuleitinir. Þétt `Slab` í `hio_slab` er borinn saman við `slab` án kynslóðarstökunar; kynslóðbundin `GenSlab` og síðubundin `PagedSlab` eru bornar saman við `slotmap` með sömu kynslóðarstökun, þannig að kostnaður vörnarlags og kostnaður keppenda fyrir kynslóðavernd sjá um að eiga eigið.
- `queue`: Eina þráð fram og til baka, krosskjarna einn framleiðandi einn neytandi og fjórir framleiðendur fjórir neytendur útbreiðsla. `SpscRing`, `MpmcRing`, `OneSpsc` með þolun 1024 borðað við `ArrayQueue` í `crossbeam-queue`, einn framleiðandi einn neytandi hringur einnig borðaður við `rtrb`; endalaust sprettað `SpscSeg`, `MpmcSeg` borðað við `SegQueue`. Krosskjarna atburðir með 65536 skilaboð á hvern hluta, mælt eftir fastum hlaðum; í töflunni er samsærði kostur og endaherðleiki kosturins á þessum hluta, og streymi er umbreytt í skilaboð á sekúndu. Krosskjarna hlutir senda aðeini verkefni í fastan vinnuhóp, ekki endurbyggja þráða.
- `spawn`: Tóma verkefna framleiðslu og sameining, undanskot fram og til baka, 64 verkefni í hlaðum, krosskjarna fjarlæg kvöslun, ein og 64 samfelld kvefjaleysing. `hio_exec` borðað við `tokio` (einn og margir þráðir), `smol`, `compio`, og `monoio` á Linux; `spawn/remote_wake` dreift með `hio_mesh::Sharded` í fjögur fasta skurði; `spawn/blocking_round` og `spawn/blocking_batch64` með `hio_exec::spawn_blocking` borðað við `tokio::task::spawn_blocking`, hvor hlið varðveiti sjálfgefna kvefjuhópsbreidd (hio sjálfgefin efri mörk 16, tokio sjálfgefin 512). Margþráð `tokio` línur með `tokio::spawn` senda hlað verkefni í raun á work-stealing vinnuþráða, ekki snjóka á `LocalSet`.
- `timer`: Aflausun eftir svefjbúnað, þúsundastig samfelld svefnhlaða mætistíma, hraðganga tímaútruns á kláruðum beiðum. Ljóstíma atburðir (`timer/fire_batch_virtual`, hio og tokio með stöðvuðum tíma) og raunverulegur vegggæta atburðir (`timer/fire_batch`, hinir runtímarnir) nota mismunandi atburðarskilmerki, skýrslan setur ekki báðar tíma í sama samanburð; `Work::Op` hlaðatalning (hlutur × samfelldi) í hverjum atburði er samræmi í öllum runtímum.
- `sync`: ókeppis einkaleyfi, les/skrif láskur (samles og einungis), boðskil, oneshot, takmarkað mpsc, boð ping-pong. `hio_sync` og `tokio::sync` eru hvor í sínum keyrslutíma, samhliða staka samanburður.
- `signal`: hver hringur sendir einn boð til sjálfur og bíður móttöku, mælir kjarni sendingu og keyrslutíma vökur leið. `hio_signal` notar `SIGUSR1`, `tokio::signal` notar `SIGUSR2`, tvö hlynningar geta lifað í sama prógrammi; aðeini Unix skráir þennan atburð.
- `chan`: Fullt kvefju-fylki og óbeintgildandi fylki á sama stack.
  - Kvefjufylki: Þolun 1, takmarkað 100, ótakmarkað, með `spsc`, `mpsc` (1/2/4/8/16 framleiðendur) og `mpmc` (2/4/8/16 samhverf útbreiðsla), auk `select` (skrun/slembileg/skævarðaður), vægisvæddur margleiðumagn (`multiplex`), bíðuhópar og óbeint `oneshot`.
  - Keppendur: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; `hio_chan` allir tengdir. Framleiðandi/neytandi í kvefjuhlaðum eru fastir í ferilslíðandi vinnuhóp, aðeini verkefni sendast innan hlaðar.
  - Óbeintgildandi fylki `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, auk þolun 1 stöðunarlinnur `rt_spsc_park`, `rt_mpsc4_park` og ósamhverf sjálfstákvaðnar samanburðarlinnur `rt_spsc_park_asym`, `rt_mpsc4_park_asym` (framkvæmdarnafn `hio-chan-asym`), streymissamhliða SC samanburðarlinnur `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc` (framkvæmdarnafn `hio-chan-sc`).
  - Valreglur: þegar geta `<= 256` fer `bounded_async` sjálfgefin í samhverfa SC, og `_asym` á stöðvunarlínum þvingar hinn megin; `./tool/benchGuard.js` setur regressíþröskuld með miðgildishlutfalli tveggja hópa. `rt_select4_typed_rr` og `rt_select4_rr` eiga sömu sáttmála og sömu stillingar, en skipta aðeins úr veldunni í `TypedSelect` (sömu gerðarskel og `Select`) til að staðfesta að gerðarskelin leiði ekki til viðbótarafli; `rt_*_local_b100` notar `!Send` staðbundna endapunkta og er skráð einungis í eintræðis `HioCore`.
  - Keppendur staðall: `hio_chan` óbeint endapunktar keyra á `hio_exec`, `select` með `SelectMode::Rr`, `multiplex` með fjórum sjálfstæðum hringjum `Multiplex`, `oneshot` með upprunalegri framkvæmd; spsc/mpsc í `tokio` með `tokio::sync::mpsc`, `rt_select4_rr` og `rt_multiplex4` eru aðeini `tokio::select!` á fjórum sjálfstæðum gáttum með skiptan upphafspunkt (afhelgunaröryggi, engin skilaboð tapa), `rt_oneshot` með `tokio::sync::oneshot`, `rt_mpmc4_b100` sleppt vegna þess að mpsc móttökuaðilinn er ekki hægt að klóna; `async-channel`, `kanal` og `crossfire` hafa ekki upprunalegan fjórfallan óbeint select/multiplex, samsvarandi línur nota raunverulega áhaldandi jafnræðis `select`, `rt_oneshot` aðferð með sjálfstæðu sendiverkefni sem skynjar móttökuaðilann að bíða, `async-channel`/`kanal` oneshot með `bounded(1)` til að hlyða eittskiptis handtökun.
- `net`: Loopback TCP, UDP og Unix svæði atburðir.
  - Atburðir: 64B spegling, 64 tengingar samfelld spegling, 4KiB fjórða stigs forritun, 64KiB leiðstreymi, tengjasettunarhraði, UDP pongspeil, 64 pakka UDP heildsölur, `net/udp_managed_64` (stýrð safnmóttöka og klassísk móttaka með kallandabúferi á sama loopback þjónustunni), Unix svæði spegling og fjögurra kjarna speglingsnet.
  - Keppendur: `std::net`, `tokio`, `smol`, `compio` (Linux með `monoio` auk) og `hio_tcp`/`hio_udp`/`hio_uds`.
  - Eina þráð líkan: Ein tengja spegling, fjórða stigs forritun, UDP pongspeil, 64 pakka UDP heildsölur, tengjasettunarhraði (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) og tveir leiðstreymi (`net/tcp_pipe_64k`, `net/uds_echo_64k`) láta viðmót og þjónusta verkefni deila sama runtíma þráð, samræmt við mótpólslíkan `tokio`/`smol`/`compio`, til að forðast að telja krossþráð kvöslunar bifurð í flutningskost. `net/udp_batch_64` hio lína notar aðeini 1 þráð, báðir endar með ókvefjandi hlaðmóttöku og undanskot til að halda áfram, kemur ekki inn í drifstök.
  - Tvíþræðalíkan: 64-tengja endurkast (`net/tcp_echo_multi_64`) og `net/udp_managed_64` halda sérstökum þjónuþræðum fyrir stýrðar og hefðbundnar línum; í fyrra tilvikinu notar hio tvö þræði (einn fyrir viðskiptavin og einn fyrir þjón), en `std`-línan notar fastan vinnuþræðahólm. Við fyrstu prófunina eru þræðir búnir til eftir fjölda samhliða verkefna og endurnýttir yfir fleiri umferðir; mælingin varðar aðeins einkjarnaósamhverfu líkan og er ekki blönduð við líkön með sama kjarna fjölda.
  - Útfærsluuppbygging: `bench/suite/src/case/net/scene.rs` notar `NetRt`-aðlögunareiginleikann til að skrifa hvert sviðsvæði aðeins einu sinni; `tokio`, `smol`, `std` og `compio` (á Linux einnig `monoio`) þurfa aðeins að útfæra gerðir og inntaks- og úttaksaðlögunareiningar; `hio` hefur óháða útfærslu vegna sérstakra þræða og nets og endurnýtir aðeins fastana og skráningarskrána.
  - Æviskeið: Við skráningu stöðugleikasviða er aðeins búið til keyrsluhandföng; engin tengilsokk eða þræðir eru stofnaðir. Eftir að fyrsta `prep` hefur stofnað tenginguna eru þær endurnýttar yfir fleiri umferðir; við eyðingu eru tengingar lokaðar og vinnuþræðir teknir aftur upp.
  - Samskiptanágrið: hio tengingar eru endurnýttar milli bakka, allir TCP sokkulir virkja `TCP_NODELAY`, `write_all` að fullu, EOF staðfest með `got == 0` og lokað.
- `fs`: 64MiB röðarsókn (1MiB blokk), 4KiB slembileg sókn (heitt síðusafl), 64MiB röðarskrif (1MiB blokk), skrár ræsa/slökka, 4×4KiB hlaðvektor skrif, auk hio hliðar 4KiB Direct slembileg sókn, 4KiB Direct slembileg skrif og QD=16 háa röðdýpt Direct sókn.
  - Keppendur: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` og `hio_fs` borðaðir saman á sama vélinni.
  - Buffert og hreinsun: Bufferar er áframsettir utan tímamælingarslaufsins og endurnýtaðir milli hlaða, skriftarmarkmið með skýrum `truncate`. Tilbragðarskrár afmánaðar með RAII vörðum: skriftarmarkmið losað með prófi, samþjónusta gögnaskráir afmánaðar sameiginlega við enda fullrar keyrslu (með panik útbreiðslu). `1m` og `4k` í atburðarnöfnum vísa í blokkstærð; röðarsókn og röðarskrif flytja hver 64MiB.
- `req`: HTTP/1.1 og HTTPS langtengja endurnýting, 16 samfelldar beiður og 64KiB svarhlutur.
  - Viðmót: `hio::req`, hárstiga óbeint `reqwest` (`resp.bytes().await`) og lágstiga `hyper 1.x`; þjónustur eru fastar utan mælhluta, óbeint viðmót falla ekki aftur í kvefjuviðmót.
  - Réttvísi: `hyper` kemur í tveimur röðum, einþráðri tokio-útgáfu (`hyper-ct`) og fjórar-verkamanna margþráðri (`hyper-mt`), og notar sömu endurkomuþjónu, sömu endurnýjanlegu HTTP/1.1-tengingu, sama TLS-veitanda (rustls + Graviola) og hleypur session ticket út; `reqwest` og `hyper` eru merkt hver fyrir sig, ekki sameinað. Skýrslan gefur upp veggklukkutíma per fyrirspurn (`ns_med`) og fjölda fyrirspurna á sekúndu; raðir með stórum svörunarbreytum eru taldar eftir byltflæði.
- `tls`: TLS 1.3 fullkomin handfesta (`tls/handshake_full`), samþjónusta handfesta endurherjun (`tls/handshake_resume`), 4KiB spegling, 16MiB einn leið streymi. `hio_tls` keyrir á `hio_tcp` og borðað við `tokio-rustls`; þjónustur nota sjálfstæðan þráð og runtíma, fullkomin handfesta hópur án samþjónustutónns, endurherjunshópur með þjónustuborðaðu tíma og viðmót endurnýtir sömu samþjónustugeymslu; spegling og einn leið streymi endurnýta heitta tengingu yfir hlaða eftir fyrsta hlutinn, mæla aðeini flutning, ekki blanda handfestu í hverja sýni. Allar stólkvarfar með virkum `TCP_NODELAY`.
- `dns`: Staðbundnar skráar treff, loopback UDP allra leiðir spurning, 64 samfelldar sömu nafns spurningar og hreint kóðunar/afkóðunar spjaldmælir. `hio_dns` borðað við eðlilega `tokio` línusafn: treff atburðir með harri hashtöflu sem neðri mörk, spurninga atburðir án geymslu, aðeini mælt raunverulegur kostur kóðunar, senda/móttaka og afkóðunar; `dns/singleflight_64` sýnir að hio sameinar 64 bifjuna í eitt í-gangspurna, tokio línusafn sendir 64 gagna. `dns/codec_encode_query` og `dns/codec_decode_reply_a4` með sama nafni og fjögurra A skráa pakka, borðað `hio_dns` stack kóðun/afkóðun við `hickory-proto` 0.26. `hickory-resolver` mætti bæta við önnur geymslu/flutning/samsögn sjálfgefin sem eru allir fullkomlega ólíkir fullt óbeintgildandi DNS stack, því er samt ekki tengd.
- `mock`: `hio_mock` fullleiðar endurhorn afturvitrun og óreiðu kost fjöldi, engir keppendur.

## Tengt greiningu

`trait` er tengjandi: Samhliða atburðir framkvæma `SyncCase`, óbeintgildandi atburðir skrifa einu sinni á `Drive` aðlöðun og staðsetja í öllum runtímum, gátubókasafn framkvæmar eftir uppsetningu `ChanLib` (kvefja), `MpmcLib` (margir neytendur) eða sameiginlega `RtLib` (óbeintgildandi endapunktar, kvefja og `rt` fylki deila samsæmi). Keppendur klippaðir eftir `bench-bókanafn` eiginleikum, `bench` eiginleiki inniheldur alla; `monoio` kompíluð aðeini undir Linux `bench-monoio` eiginleika, kemur ekki inn í Darwin/Windows aðgerðaskrá.

Skýrum ítrun á staðvél:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

Spársetningarforrit notar `bench` kompílun: Cargo leggur `panic = "unwind"` fyrir bench markmið, en `release` notar `panic = "abort"`.

`--filter` filtrar atburðarnöfn, `--imp` filtrar frumheiti sem hlutabrag, hægt að leggja saman. Að keyra einn frumreifa er hentugt með `sample` og `perf` greiningu. `--exact` breytir báðum í heildarstrengur jafnað: sumir atburðarnöfn eru undanfóstrunir félaga atburða (`chan/rt_spsc_b100` og ósamhverfs SC samanburður `chan/rt_spsc_b100_sc`), hlutabrag filtrun verður að velja báðar raðir, en prógrammstig fjölda getur ekki skipt niður í raðir, eingöngu heildarstrengur samrun getur valið eina rað. `--sec` stillir mark sekúndur fyrir mælingar sýni, tekur aðeini gildi 0.001 til 1, út fyrir þetta er bein villuskil og útferð, engin sjálfvirk skurð; ef engir mælanlegir atburðir eftir filtrun er jafnframt ekki null skil, og bendir að nota víðari `--filter` til að reyna aftur.

Skýrsluskrá sem `--out` tilgreinir er endurrituð eftir hvert lokið próf; ef eitt próf frekar er lokið próf í skránni, og hægt að sameina með áflokkum endurkeyrslu; aðeini venjuleg úttaka sýnir að allur hluti var kláruð, safnari metur hliðstæði með úttökakóða og skráningarfingraförst.

Einklikkað eiginleikaprófun og skjalbirting (vélalistinn finnst í útgreindri fylgju í `~/.config/action/bench.js`; þegar keyrt er `--local` eitt sinn þarf ekki þessa skráningu):

```sh
./bench/suite/bench/bench.js                        # Allir vertar
./bench/suite/bench/bench.js --local                # Aðeins uppfæra staðvél (hostname sem sjálfgefið)
./bench/suite/bench/bench.js --local c1             # Aðeins uppfæra staðbundinn skiljagrunn fyrir c1 (eða --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # Aðeins endurkeyra tiltekna verta og sameina við skiljagrunna annarra verta
./bench/suite/bench/bench.js --local c1 --offline   # --offline má nota með öllum hamum, sleppir S3-öflun og varðveitir núverandi SVG-tengla
./bench/suite/bench/bench.js --render --offline     # Aðeins endurgera töflur og skjöl út frá skiljagrunni
```

Hver véll keyrir sjálfstætt: ef ein mistekist hefur það engin áhrif á hinna véla, og vélin sem mistekist skrapar ekki núverandi skýrslu með gömlum niðurstöðum; staðbundnar uppfærslur (`--local` / `--host`) geyma sjálfgefin möppur annarra véla og sameina talsamtal eftir að birting er lokið. Linux vélar nota sjálfgefin upprunalega `glibc` (`unknown-linux-gnu`) til að koma í framkvæmd og keyra mælingar, til að forðast að `musl` höfuðsniðill hafi áhrif á dreifslunúmer. Ef einhver véll mistekist, listar skriptið ástæðurnar eftir birtingu og hættir með ójafnræðisgildi.

## Prógrammstigs sögn

`./tool/perfAudit.js` safnar sögn sem stöðug miðgildi svara ekki, útskiptar fastar í `target/perf/<run_id>/<host>/`, ef útferð eða boð mótteknið er bráðaskráarskjali eytt:

```sh
./tool/perfAudit.js hyperfine   # Kalt ræsing: net/tcp_conn_rate og fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` notar fyrst `sync; echo 3 > /proc/sys/vm/drop_caches` sem `--prepare`, og ef kjarninn hafnar fellur niður í lengri upphituðum; `asm` setur saman `hio --bench audit_atomic` niðurstöður og notuð síðan `objdump` til að taka fram vélkóða fyrir tilgreint tákn (má nota `--package`/`--bench`/`--example` til að breyta markmiði); `mca` sendir sömu táknið til `llvm-mca` til að birta þrengistaðartöflu; `strace` telur kerfskalla eins og `epoll_wait`/`io_uring_enter`/`read`/`write`. `--runs` skal staðfesta sem jákvæða heiltölu, `--warmup` skal staðfesta sem óneikvæða heiltölu, `--symbol` skal eftir kommasíun hafa að minnsta kosti eitt tákn eftir; aðeins undirboðir sem raunverulega framkvæmdar búa viðeigandi úttaksundirmappa. Tólið krefst upprunalegrar samsetningar á vélinni sjálfri; fjarvél hafa enn enga samræmda leiðsögn, má sjálfstæð framkvæma þetta skrift á markmiðsvélinni með SSH (`tool/testRun.js` o.fl. vinnsluhaus eru enn ekki tengdir við `perfAudit.js`, verður að tengja síðar).

## Álagsóháð einingavinnu

`./tool/insBench.js` notar `perf stat` til að telja hversu mikið vinnu einn atburður gerir, en ekki hversu mikið tíma hann tekur: nágranna prósessorar, turbo hraði og hámarkshraðamörk hliða `ns_med` um nokkrar tugur prósenta, en skipunafjöldi breytist ekki. Þannig er þetta notað til að dæma „hvort breyting er í raun sparlegri", en `ns_med` notað til að dæma „hvað notandi bíður".

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` tekur til alls spársetningsferils: Undirbúning, kvarðun og tímamæling sýnis keyra sömu línuna, því tólið endurbyggt raunveruleg einingarferli ferilsins eftir `hio_bench` sýnisgerð (`iter`, `lat_iter`, `retry_cnt`), og umbreyti í tölugreiningu (eða per bylt, per aðgerð) í tölugreiningar, tímaramma, forgreiningu, forgrein villur og L1 sigrun. `--repeat` tekur miðju og gefur breytileikastuðul milli endurtekninga; undir sömu kompílun er endurtekning breytileiki lítill í tölugreiningu, en milli funda getur mismunandi kvarðunarhlutfall gefið væga kerfislegu skekkju. `--base` gerir línusafn og núverandi forrit að skiptum um hring til að mæla, sem er meira viðnám ídrætti en ein hringur í röð.

`--check` keyr innbyggða sjálfsskoðun. Átt: `TypedSelect` er típu-skel af `Select`, stikar á einingu fyrir tvær línur verða innan tilmuna; eftir að vöknunarleið útskiljarar er endurbuð, stikar og hringar verða að lækka samkvæmt og í sömu átt og breyting á `ns_med`.

Stefnan notast sjálfgefið við undirstigasíun og telning er heilaferli – þess vegna er einu línnu mælt í senn. Ef fjölmörg línu passa, breytir verkfærið sjálfvirkt í `--exact` og reynir aftur; villist aðeins ef engin lína finnst, heldur en veit ekki útþunntaða villutölubraut. Þegar `perf_event_paranoid` er of hátt, villist og hætta – ekki stillt skilað 0.

## Mælikvarðar

Hverur lið stillir fyrst endurtekningafjölda þar til umfjöllun fyllir sýnisglugga, mælir síðan 15 sýni og skilað er miðgildi, algildum frávikum, P05, P95, ásamt loki P50 / P99 / P999 úr sjálfstæðri 128 sinna einingargreiningu; þegar einingargreining er styttri en klukkuskref kerfisins, mælir greiningin sjálfvirkt á nokkrum endurtekningum og breytist í samsvarandi gildi, skráð í `lat_iter`, til að forðast að nanósekundagreiningar skilgreinist sem 0. Fastar-umfjöllunar atvik (s.s. heildarscan skrár) geta ekki skilið einingar, þá notast við efstu loki heildarsýnis og halda reitum heildstæðum (`lat_iter` er 0). Frægi útgefin í `Work` einingum: skrár með bætum gefa bandbreidd, skrár með skilaboðum gefa msg/s, skrár með aðgerðum ekki óverulagða bætahraða. Ef algildi frávik sýna er yfir 10% miðgildis, eða P95 er yfir 1,5× miðgildi (tilviljunarstöðvun), mælast mest tvö atvik aftur og valið er það með minni dreifingu, fjöldi endurtekna skráður að línufalli, til að forðast að augnabliksbúningur samnýtdra véla sniði samanlögðum. Þegar fleiri en ein hio-úrskurðun skráð er fyrir sömu atvik, velur samanlagða hraðvirkustu og ber saman við besta keppingsvöru. Faraldur fer í staðlað villu, staðlað útgangur helst hreint JSON fyrir safnara.

Í atvikum takmarkandi kanals á milli kjarna er þráðasátturð í höndum stýrikerfis; sömu bygging getur stöðugt fallið í tvo ólíka vöknunarmyntur og miðgildi einrar umferðar breytist mörgfalt. Munur undir 2× ætti ekki ákveðinn af einri umferð; endurtaka safn eða hækka `--sec` áður en samanburður fer fram.

${ ./bench/detail.md }
