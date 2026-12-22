# hio_bench

Benchmarka testaro por hio-komponentoj trans rultempo. Ĉiuj benchmarkaj grupoj `buf`, `slab`, `queue`, `spawn` (inkluzive de interkerna grida vekiĝo kaj blokiga malŝargo), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns`, `mock` jam estas kunligitaj al la hio-realiĝo por sam-maŝina komparo kun konkurantoj.

Ĉiu cela gastiganto native ruliĝas sur reala aparataro, sen heterogenaj simuliloj: gastigantoj kun kompila kapablo mem kompilas kaj plenumas; nur-plenumaj aparatoj kun `build: false` (ekz. `6t`) estas kruckompilitaj de la konstrua maŝino specifita en `build.js`, kaj la produktaĵoj disdoniĝas al la reala maŝino por native plenumi. Rezultoj kolektiĝas laŭ gastiganto kiel JSON, dum kunfando oni kontrolas la determinisman fingrospuron, kaj finfine ili bildiĝas en la rendimentan ĉapitron de la dokumento.

${ ./bench/overview.md }

## Justeco kaj metadatumoj

Ĉiu rezulta linio havas `meta`: la version de la efektiviga biblioteko, kompilajn trajtojn, nombron de runtiumaj fadenoj, suban event-reaktoron (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), ĉu Direct I/O, ĉu SIMD, kialon de preterlaso, kaj resumon de la efektive aplikata aparatara profilo de la `hio`-runtimo `meta.profile`.

Se la Linux-gastiganto ne subtenas `io_uring` en la kerno (ekz. Linux 4.9 de `6t`), ĉiuj `hio`-scenaroj aŭtomate retrofalas al `epoll`; `compio` kaj `monoio` estas preterlasitaj ĉe tiu gastiganto, kio ne influas la Linux-fingrospuron. Preterlasitaj linioj ne ŝajnigos esti 0; la kruda JSON enhavas `meta.skip_reason`; la detala tabelo nur listigas efektive mezuritajn liniojn, kaj preterlasitaj linioj ne partoprenas en la resumo. Faŭltoj malkaŝiĝantaj nur dum plenumado ankaŭ perdas nur unu linion: kiam kazo ĵetas eraron en la meza fadeno (ekz. la kerno rifuzas ingon), la etalona kadro kaptas tiun panikon, markas la tutan linion kiel preterlasitan kaj skribas la kialon, dum la ceteraj linioj daŭre mezuriĝas ĝis fino; kolektado de pluraj gastigantoj ne malvalidiĝas pro unu media problemo.

Direct I/O-linioj dum registriĝo efektive testas la celan dosierujon: la dosierujo specifita de `HIO_BENCH_DIRECT_DIR` havas prioritaton kaj estas ekskluziva; se ĝi ne agordiĝis, oni sinsekve sondas la sistemtemp dosierujon, `/var/tmp` kaj la aktualan dosierujon; se iu ajn el `O_DIRECT` (Linux) / `F_NOCACHE` (macOS) / `FILE_FLAG_NO_BUFFERING` (Windows) malsukcesas, la linio preterlasiĝas, kaj oni neniam silente retrofalas al paĝkaŝmemoro kaj tamen markas `direct = true`. `compio` ĉe Linux registras la kampon `reactor` kiel `io_uring`.

`meta.profile` registras la efektive ekzecaĵajn valorojn raportitajn de `Runtime::profile()` kaj `Runtime::cap()`; `preset` aparte registras la petitan rankon. Kampoj enhavas `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` kaj `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` kaj `poll_us`, `net_busy_poll_us`, `napi`, kaj kapablo-biton `cap_sqpoll` / `cap_iopoll` / `cap_napi`. De la kernelo rifuzita aŭ malaltigita `SqPoll` / `IoPoll` / NAPI aperos kiel la rezerva `interrupt` kaj `napi = false`, ne skribante la petitan valoron kiel fakton.

Unue, ene de la sama maŝino, oni kalkulas la akcelan rilatumon nur en grupoj, kie ĉiuj el `direct`, fadennombro, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, kapablbitoj, `sq_cap` kaj `max_blocking` estas identaj; estas malpermesate mezume kunigi Direct I/O kun paĝkaŝmemoro, unufadenajn kun plurfadenaj, aŭ liniojn de malsamaj aparataraj profiloj en unu solan meznombron.

Trans-gastiganta resumado denove kunfandiĝas laŭ gastiganto-sendependaj intencaj ŝlosiloj (scenaro, `direct`, fadennombro, `preset`, balotada strategio, NAPI kaj kapablbitoj); `page_byte`, `sq_cap`, `max_blocking` validas nur en la loka justecŝlosilo, do malsamaj gastigantoj kun malsamaj paĝgrandoj aŭ ringaj profundoj tamen povas resumiĝi en unu geometrian meznombron anstataŭ esti disigitaj en plurajn grupojn, kiuj ne adiciiĝas unu al la alia. Konkurencaj linioj sen `profile` sekvas la grupigon de la defaŭltaj `hio`-linioj en la sama scenaro, certigante ke la kompara grupo restas valida; historiaj kaŝmemoroj tute sen `meta` estas aparte lokigitaj en la malnov-datenan grupon kaj ne miksiĝas en kalkulado kun iu ajn efektive mezurita profilo. `reqwest` kaj `hyper` memstariĝas kiel propraj linioj kaj ne kunfandiĝas al la sama altnivela/malaltnivela kliento. La krudaj detaloj konservas ĉiujn liniojn kaj metadatenojn, por facila revizio laŭ kondiĉoj.

### Hardware-rankoj kaj NAPI komparado

Krom la defaŭlta `hio`-linio, `net/tcp_echo_64b` aldonas tri eksplicitajn rango-komparojn kaj unu NAPI-komparon, ĉiuj uzantaj sendependajn implantaĵ-sufiksojn; do la ekzistantaj defaŭltaj liniaj ID kaj liniaj semantiko ne ŝanĝiĝas, kaj ili ne eniras la defaŭltan mezumon:

- `hio-latency`: `.preset(ProfilePreset::Latency)`, mallongigas la horloĝ-radaŭton kaj malpliĝas la en-volo buĝeton; la prezeto ne derivas polling-reĝimon.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, profundigas la ring-profundojn kaj grandigas la en-volo buĝeton.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, malkonstruas la ring-profundojn kaj blokeja poĉela plafono.
- `hio-napi`: legas la profilon de la sondada runtimo, agordas `napi = true` kaj donas buĝeton por inga busy-poll; la pelilo registras NAPI dum la efektiva konstruo. Oni mezuras nur sur Linux kaj kiam la kerno akceptas la registradon (`Runtime::profile().napi` estas vera); alie la linio registras la kialon per `meta.skip_reason` kaj ne eniras la detalan tabelon.

La supra mencitaj kompar-linioj kaj la defaŭlta `hio`-linio aperas paralele en la detaltablo; la geometria mezumo de la superrigardo nur nombras la defaŭltajn liniojn de la sama grupo kiel la konkurencoj; rango- kaj NAPI-linioj ne miksiĝas en la defaŭltan mezumon.

La superrigardo unue donas la geometrian mezuman plirapidig-racion por ĉiuj kompareblaj scenaroj kaj kategorioj, poste po scenaro listigas la plej rapidan hio-implantaĵon, la plej bonan konkurencon kaj la median daŭro de ambaŭ. Rezultoj de nur unu maŝino estas rekte markitaj kun la testita maŝino, ne maskigante sin kiel multmaŝinan fuzion.

NAPI estas defaŭlte malŝaltita, kaj eĉ eksplicita profilo efikas nur al la komparaj linioj; la defaŭlta `RuntimeBuilder::new()` ankoraŭ uzas la `Balanced`-profilon. Aldono de novaj komparaj linioj ŝanĝas la registran fingrospuron; por kunfandi rezultojn oni devas plene relanĉi ĉiujn gastigantojn per la sama konstruaĵo.

## Scenaroj

- `buf`: alokado/elsendo (dek kvar rangoj de 64B ĝis 1MB), poŝa klono, intervala rigardo, skrib-plenigo. `hio_buf` kompare al `Vec` kaj `bytes`. Alokado, poŝ-ekstrado, intervalaj rigardoj kaj poŝaj klonoj de `bytes`/`hio_buf` ne movas bytojn, nur raportas operojn po sekundo; nur la tuta bloko-kopio kaj skrib-plenigo de `Vec` raportas bytan rapidon.
- `slab`: ŝlosil-registro/deregistro kaj varma ŝlosila serĉo. La densa `Slab` de `hio_slab` kompare al `slab` sen generacia kontrolo; la generacia `GenSlab` kaj paĝa `PagedSlab` aldoni komparon kun `slotmap` kiu ankaŭ kontrolas generaciojn; la kosto de la protekta tavolo mem kaj la pago de konkurencoj por generacia sekureco estas respektive videblaj。
- `queue`: unufadena iro-reveno, krukkerna unuproduktanto-unukonsumanto kaj kvarproduktanto-kvarkonsumanto disvastigo. `SpscRing`, `MpmcRing`, `OneSpsc` kapacitaj 1024 estas komparataj kun `ArrayQueue` de `crossbeam-queue`; la unuproduktanto-unukonsumanta ringo estas aldone komparata kun `rtrb`; la senglimaj segmentaj `SpscSeg`, `MpmcSeg` estas komparataj kun `SegQueue`. Krukkernaj scenaroj uzas po 65536 mesaĝojn por aro kaj mezuriĝas laŭ fiksaj aroj; la unuo-tempa kaŝtemo kaj vosta latento en la tabelo estas la aro-tempo, kaj la trafiko jam konvertiĝis al mesaĝoj po sekundo. Krukkernaj aroj nur sendas taskojn al la daŭra labora naĝejo kaj ne rekreas fadenojn.
- `spawn`: kreado kaj kunfandiĝo de malplenaj taskoj, ceda iro-reveno, ara kreado de 64 taskoj, krukkerna maŝa fora vekado, unufoja kaj 64-koncurrenta bloka malŝarĝo. `hio_exec` estas komparata kun `tokio` (unufadena kaj plurfadena), `smol`, `compio`, kaj sur Linux ankaŭ kun `monoio`; `spawn/remote_wake` estas cikle sendata de `hio_mesh::Sharded` inter kvar daŭraj pecetoj; `spawn/blocking_round` kaj `spawn/blocking_batch64` komparas `hio_exec::spawn_blocking` kun `tokio::task::spawn_blocking`, ambaŭ flankoj konservante la defaŭltan larĝecon de la bloka naĝejo de la runtimo (hio defaŭlte ĝis 16, tokio defaŭlte 512). La plurfadena `tokio`-linio vere sendas arajn taskojn al la work-stealing laborfadenoj per `tokio::spawn`, anstataŭ vane spini sur `LocalSet`.
- `timer`: nuligo post armado de dormo, amasa eksvalidiĝo de mil-nivelaj samtempaj dormoj, rapida timeout-vojo por jam pretaj petoj. La virtualhorloĝa scenaro (`timer/fire_batch_virtual`, hio kaj tokio kun paŭzita tempo) kaj la reala murhorloĝa scenaro (`timer/fire_batch`, la ceteraj runtimo) uzas malsamajn scenarajn ID-ojn, do la raporto ne metos la du horloĝojn en la saman komparon; la araj nombroj de `Work::Op` en ĉiu scenaro (aroj × koncurrento) restas identaj ĉe ĉiuj runtimo.
- `sync`: nekonkura mutua ŝlosilo, leg-skrib-ŝlosila komuna legado kaj ekskluziva skribo, signalo, oneshot, limita mpsc, sciiga ping-pongo. `hio_sync` kaj `tokio::sync` ĉiu kun sia propra ekzecaĵo, sam-ŝtelara komparo.
- `signal`: ĉiu rondo sendas unu signalon al si mem kaj atendas liveradon, mezuras la kernelan liveradon plus la ekzecaĵan wekigan vojon. `hio_signal` uzas `SIGUSR1`, `tokio::signal` uzas `SIGUSR2`; du trakt-funkciaj setoj povas koekzisti en la sama procezo; nur Unix registras tiun scenon.
- `chan`: la plena matrico de blokado kaj la samstaka nesinkrona matrico.
  - Bloka matrico: kapacito 1, barita je 100, senglima, kovrante `spsc`, `mpsc` (1/2/4/8/16 produktantoj) kaj `mpmc` (2/4/8/16 simetria disvastigo), aldone `select` (balotado/hazardo/deklino), pezita multopleksado (`multiplex`), atenda grupo kaj nesinkrona `oneshot`.
  - Konkurencaj produktoj: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; ĉiuj aliĝis al `hio_chan`. La produktantoj/konsumantoj de blokaj aroj daŭre restas en proceznivela labora naĝejo, kaj ene de aro nur sendiĝas taskoj.
  - Nesinkrona matrico `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, kaj la kapacito-1aj parkumaj linioj `rt_spsc_park`, `rt_mpsc4_park` kun devigitaj nesimetriaj komparlinioj `rt_spsc_park_asym`, `rt_mpsc4_park_asym` (efektiviga nomo `hio-chan-asym`), kaj la devigita SC-komparo por la trafikaj linioj `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc` (efektiviga nomo `hio-chan-sc`).
  - Reguloj por flanko-elektado: Ĉe kapacito `<= 256`, `bounded_async` defaŭte sekvas simetrian SC; la `_asym` de la haltaj linioj kiel komparo forcas la alian flankon; `./tool/benchGuard.js` uzas la mezaĵajn proporciojn de du grupoj por defini regresan sojlon. `rt_select4_typed_rr` kaj `rt_select4_rr` havas saman protokolon kaj samajn parametrojn, nur la selektanto estas anstataŭigita per `TypedSelect` (samforma tipa ŝelo de `Select`), por konfirmi ke la tipa ŝelo ne alportas aldonan koston; `rt_*_local_b100` uzas `!Send` lokajn finpunktojn, nur registritaj sur unufadena `HioCore`.
  - La kondiĉoj de la konkurencaj produktoj: la nesinkronaj finpunktoj de `hio_chan` ruliĝas sur `hio_exec`, `select` uzas `SelectMode::Rr`, `multiplex` uzas `Multiplex` el kvar sendependaj ringoj, `oneshot` uzas la nativan efektivigon; la spsc/mpsc de `tokio` uzas `tokio::sync::mpsc`, `rt_select4_rr` kaj `rt_multiplex4` estas `tokio::select!`, kiuj rotacias komencpunktojn sur kvar sendependaj kanaloj (nuligsekuraj, ne perdantaj mesaĝojn), `rt_oneshot` uzas `tokio::sync::oneshot`, kaj `rt_mpmc4_b100` estas preterlasita ĉar la ricevflanko de mpsc ne estas klonebla; `async-channel`, `kanal` kaj `crossfire` ne havas nativan kvarvojan nesinkronan select/multiplex, iliaj respondaj linioj uzas vere pendantan justan `select`, `rt_oneshot` estas stirita de sendependa senda tasko por pendigi la ricevflankon, kaj la oneshot de `async-channel`/`kanal` uzas `bounded(1)` por simuli unuopan transdonon.
- `net`: buklaj TCP, UDP kaj Unix-domajnaj scenaroj.
  - Scenaroj: 64B eĥo, 64-konekta samtempa eĥo, 4KiB kvarnivela prokuraĵo, 64KiB dukta fluo, konek-establa rapideco, UDP pingo-pongo, 64-paketa UDP aro, `net/udp_managed_64` (komparo inter administrita naĝeja pakaĵricevo kaj klasika alvokanta bufra pakaĵricevo sur la sama bukla servilo), Unix-domajna eĥo kaj kvarkerna eĥa maŝo.
  - Konkurencaj produktoj: `std::net`, `tokio`, `smol`, `compio` (sur Linux ankaŭ `monoio`) kaj `hio_tcp`/`hio_udp`/`hio_uds`.
  - Unufadena modelo: unu-konekta eĥo, kvarnivela prokuraĵo, UDP pingo-pongo, 64-paketa UDP aro, konek-establa rapideco (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) kaj du duktaj fluoj (`net/tcp_pipe_64k`, `net/uds_echo_64k`) igas la klientajn kaj servantajn taskojn kunhavigi la saman runtiman fadenon, kongrue kun la kontraŭflanka modelo de `tokio`/`smol`/`compio`, evitante kalkuli la planan latenton de trans-fadena vekado en la transdonan koston. La hio-linioj de `net/udp_batch_64` uzas nur 1 fadenon; ambaŭ finoj uzas neblokan aran pakaĵricevon kun ceda antaŭenigo kaj ne eniras pelilan ripozon.
  - Duflada modelo: la 64-konekta eĥo (`net/tcp_echo_multi_64`) kaj la gastigita/klasika `net/udp_managed_64` linioj konservas sendependajn servilajn fladojn; ĉe hio la unua funkcias per 2 fladoj (1 kliento + 1 servilo), dum la `std` linio uzas daŭran laborpulinon: dum la unua eniro al testo oni kreas fladojn laŭ la nombro de samtempaj taskoj, poste reuzas ilin inter provoj. Oni mezuras nur la unukeran asinkronan modelon kaj ne miksas ĝin kun modeloj havantaj la saman nombron da kernoj.
  - Realiga strukturo: `bench/suite/src/case/net/scene.rs` uzas `NetRt` kiel trajtan adaptilon, tiel ke ĉiu scenara korpo estas skribata nur unufoje; `tokio`, `smol`, `std`, `compio` (Linux ankaŭ havas `monoio`) ĉiu realigas nur siajn tipojn kaj send/ricev-adaptantojn; pro siaj dedikitaj fladoj kaj grido, `hio` konservas sendependan realigon kaj reuzas nur konstantojn kaj la registrilon.
  - Vivociklo: dum registriĝo de stabilaj scenaroj oni kreas nur rultempan tenilon, ne malfermas soklojn kaj ne kreas fladojn; post la unua `prep` la konekto estas konstruita kaj poste reuzata inter provoj; dum detruo la konektoj estas fermitaj kaj la laborfladoj reakiritaj.
  - Protokolaj detaloj: hio-konektoj reuziĝas inter partioj; ĉiuj TCP-ŝukoj aktivigas `TCP_NODELAY`; kompleta `write_all`; EOF kontrolas per `got == 0` kaj purigas la fermon.
- `fs`: 64MiB sinsekva legado (1MiB blokoj), 4KiB hazarda legado (varma paĝkaŝmemoro), 64MiB sinsekva skribado (1MiB blokoj), malfermi-fermi dosieron, ara vektora skribado de 4×4KiB, plus hio-flanke 4KiB Direct hazarda legado, 4KiB Direct hazarda skribado kaj Direct legado kun QD=16 alta atendvica profundo.
  - Konkurencaj produktoj: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` komparataj kun `hio_fs` sur la sama maŝino.
  - Bufrado kaj purigado: bufroj antaŭalokas ekster la tempomezura buklo kaj reuziĝas trans aroj; skribceloj eksplicite `truncate`. Provizoraj dosieroj foriĝas de RAII-gardistoj: skribceloj liberiĝas kun la kazo, kompartataj datenaj dosieroj unuece foriĝas kiam la tuta rondo finiĝas (inkluzive de panika malvolvaĵo). La `1m`, `4k` en scenaraj nomoj signifas bloklongon; sinsekva legado kaj sinsekva skribado ĉiu transdonas 64MiB.
- `req`: reuzo de persistentaj HTTP/1.1 kaj HTTPS konektoj, 16 samtempaj petoj kaj 64KiB respondkorpo.
  - Klientoj: `hio::req`, altnivela nesinkrona `reqwest` (`resp.bytes().await`) kaj malaltnivela `hyper 1.x`; la servilo daŭre restas ekster la tempomezuraj aroj, kaj la nesinkronaj klientoj ne retrofalas al blokaj interfacoj.
  - Justeco: `hyper` havas du liniojn — unuĝusan per tokio (`hyper-ct`) kaj plurĝusan per 4 laboristoj (`hyper-mt`) — kiuj, same kiel `hio`/`reqwest`, uzas la saman cirkulan servilon, la saman HTTP/1.1-konektorepovumon, la saman TLS-provizilon (rustls + Graviola) kaj malŝaltitajn sesiajn biletojn; `reqwest` kaj `hyper` estas markitaj aparte, ne kunigitaj. Raportu la realtempan daŭron por ĉiu peto (`ns_med`) kaj la nombron de petoj sekunde; por linioj kun grandaj respondkorpoj la statistikoj fariĝas laŭ bajta enflu-elflu.
- `tls`: TLS 1.3 plena manpremo (`tls/handshake_full`), sesio-rekomenca manpremo (`tls/handshake_resume`), 4KiB eĥo, 16MiB unudirekta fluo. `hio_tls` ruliĝas sur `hio_tcp` kaj kompariĝas kun `tokio-rustls`; la servilo uzas sendependan fadenon kaj runtimo; la plena manprema grupo malŝaltas sesiajn biletojn; en la rekomenca grupo la servilo eldonas biletojn kaj la kliento reuzas la saman sesian konservejon; eĥo kaj unudirekta fluo establas konekton dum la unua aro kaj reuzas varman konekton trans aroj, tempomezurante nur transdonon kaj ne miksante manpremon en ĉiun specimenon. Ĉiuj ingoj ebligas `TCP_NODELAY`.
- `dns`: trafo de senmovaj rikordoj, bukla UDP tutĉena pridemando, 64 samtempaj samnomaj pridemandoj kaj pura kodada/malkodada mikrobenchmarko. `hio_dns` kompariĝas kun minimuma `tokio`-bazo: la trafa scenaro uzas nudan hakettabelon kiel suban limon; la pridemanda scenaro malŝaltas kaŝmemoron kaj mezuras nur la realan koston de kodado, sendo-ricevado kaj malkodado; `dns/singleflight_64` pruvas ke hio kunfandas 64 atendantojn en unu flugantan pridemandadon, dum la tokio-bazo eldonas 64 datagramojn. `dns/codec_encode_query` kaj `dns/codec_decode_reply_a4` uzas la saman nomon kaj la saman mesaĝon kun kvar A-rikordoj, komparante la stakan kodadon/malkodadon de `hio_dns` kun `hickory-proto` 0.26. `hickory-resolver` enkondukus duan plenan nesinkronan DNS-stakon, kies defaŭltoj por kaŝmemoro/transporto/unuflugo tute malsamas, do ĝi daŭre ne aliĝas.
- `mock`: `hio_mock` plena-voja eĥa regreso kaj ĥosa kosta multipliko, sen konkurencoj.

## Konekto de bencmarkoj

La trajto estas la aliĝa surfaco: sinkronaj scenaroj efektivigas `SyncCase`; nesinkronaj scenaroj skribiĝas unufoje sur la `Drive`-adaptilo kaj instanciĝas por ĉiuj runtimo; kanalaj bibliotekoj efektivigas laŭ la topologio `ChanLib` (bloka), `MpmcLib` (plur-konsumanta) aŭ la komunan `RtLib` (nesinkrona finpunkto; blokado kaj `rt`-matrico kunhavigas unu komunan varianton). Konkurencaj produktoj estas aparte tajlitaj per la trajtoj `bench-库名`, kaj la trajto `bench` inkluzivas ĉiujn; `monoio` kompiliĝas nur sur Linux sub la trajto `bench-monoio` kaj ne eniras la dependecgrafon de Darwin/Windows.

Loka rapida iterado:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

La etalona binaraĵo uzas la kompilan profilon `bench`: Cargo devigas `panic = "unwind"` por la bench-celo, dum la profilo `release` uzas `panic = "abort"`.

`--filter` filtras laŭ scenara nomo, `--imp` laŭ implanta nomo per subŝnuro; ili estas kombinablaj. Ruli unu implantaĵon aparte estas utile por kombino kun `sample`, `perf` analizo. `--exact` ŝanĝas ambaŭ al tutaŝnura egaleco: kelkaj scenaraj nomoj estas prefiksoj de akompanaj scenaroj (`chan/rt_spsc_b100` kaj ĝia forta SC-komparoj `chan/rt_spsc_b100_sc`), subŝnura filtrado certe elektos ambaŭ liniojn samtempe, sed proceza nombro ne estas dividibile al linioj; nur tutaŝnura kongruo povas elekti unu linion aparte. `--sec` fiksas la celsekundojn por unuopa mezur-specimenon; akceptas nur valorojn inter 0.001 kaj 1; translimo kaŭzas rektan eraran eliradon, sen silenta tronko; se post filtrado ne estas iu ajn mezura uzo, ankaŭ eliras per nula kodon, kaj sekvas la instrukcion uzi pli larĝan `--filter` por reprovo.

La raporta dosiero specifita de `--out` reskribiĝas post ĉiu finita kazo; se unu kazo haltas, la jam finitaj kazoj restas en la dosiero kaj povas esti kunfanditaj kun rezultoj de relanĉo laŭ kategorioj; nur normala eliro signifas ke la tuta rondo estas kompleta, kaj la kolektanto ankoraŭ decidas la uzeblon de rezultoj per la elira kodo kaj la registra fingrospuro.

Per-klaka bend-testo kaj dokumenta renderado (la gastujo-listo estas en la eksportita masivo de `~/.config/action/bench.js`; ĉe sola `--local`-ekzekuto tiu agordo ne necesas):

```sh
./bench/suite/bench/bench.js                        # Ĉiuj gastiloj
./bench/suite/bench/bench.js --local                # Nur ĝisdatigu la lokan maŝinon (defaŭlte prenu la gastnomon)
./bench/suite/bench/bench.js --local c1             # Nur ĝisdatigu la lokan kaŝmemoron nomatan c1 (aŭ --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # Nur rerunu la specifitajn gastilojn kaj kunigu la ekzistantajn kaŝmemorojn de la aliaj gastiloj
./bench/suite/bench/bench.js --local c1 --offline   # --offline povas kombini kun iu ajn reĝimo; ĝi preterlasas la alŝuton al S3 kaj konservas la ekzistantajn SVG-ligojn
./bench/suite/bench/bench.js --render --offline     # Nur rerendu la diagramojn kaj dokumentojn surbaze de la kaŝmemoro
```

Ĉiu gastujo funkcias sendepende: fiasko de unu ne influas la aliajn gastujojn; malsukcesa gastujo ne kovras la aktualan raporton per malnovaj rezultoj; parta ĝisdatigo (`--local` / `--host`) defaŭte konservas la ekzistantajn kaĉojn de la aliaj gastujoj kaj post la renderado kombinas kaj rezumas. Linux-gastujoj defaŭte uzas la nativan `glibc` (`unknown-linux-gnu`) por kompili kaj ruli la bend-teston, evitante ke la `musl`-liganto influu la trafluajn datumojn. Se ekzistas malsukcesaj gastujoj, la skripto post la renderado listas la malsukces-kaŭzojn kaj eliras per ne-nula kodo.

## Procesa nivela pruvo

`./tool/perfAudit.js` kolektas pruvojn, kiujn la stabilmezuma mediano ne povas respondi; la eliro fiksas al `target/perf/<run_id>/<host>/`; ĉe eliro aŭ signal-recevo, purigas la provizoran direktoron:

```sh
./tool/perfAudit.js hyperfine   # malvarma ekigo: net/tcp_conn_rate kaj fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` preferas `sync; echo 3 > /proc/sys/vm/drop_caches` kiel `--prepare`; kiam la kerno rifuzas, malalti al pli longa varmigo; `asm` konstruas la artefakton de `hio --bench audit_atomic` kaj poste per `objdump` elprenas la maŝinkodon de la specifitaj simboloj (eblas uzi `--package`/`--bench`/`--example` por ŝanĝi la celon); `mca` donas la saman simbolon al `llvm-mca` por eldoni la ŝtoplekan tabelon; `strace` nombras sistemvokojn kiel `epoll_wait`/`io_uring_enter`/`read`/`write` kaj aliajn. `--runs` validas kiel pozitiva entjero, `--warmup` validas kiel nenegativa entjero, `--symbol` post koma filtrado devas restigi almenaŭ unu simbolon; nur efektive ekzistantaj subkomandoj kreas la respondajn elsubdirectoriojn. La ilio postulas indigenean lokan kompilon; foraj gastoj nuntempe ne havas unuecan vojon, oni mem povas per SSH en la celta maŝino indigene ekigi ĉiun skripton (`tool/testRun.js` kaj aliaj ekzekutaj enkapsuloj ankoraŭ ne integritaj en `perfAudit.js`, poste integritos）。

## Ŝarĝ-neŭtra pe-unuo laboro

`./tool/insBench.js` uzas `perf stat` por nombi kiom da laboro faras unu scenaro, ne por mezuri kiom da tempo ĝi prenis: najbaraj procezaj, turbo- kaj frekvencaj plafonoj povas ŝovi `ns_med` per dekdaŭ procenteojn, sed la instrukcia nombro ne ŝanĝiĝas. Do ĝin uzu por juĝi "ĉu la ŝanĝo vere pli ŝparas"; nur por juĝi "kiom daŭre la uzanto atendas" uzu `ns_med`.

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` kovras la tutan etalonan procezon: antaŭvarmigo, kalibrado kaj tempomezuraj specimenoj ĉiuj ruliĝas sur la sama linio, do la ilo rekonstruas la nombron de unuoj efektive prilaboritaj de la procezo laŭ la specimeniga strukturo de `hio_bench` (`iter`, `lat_iter`, `retry_cnt`) kaj poste konvertas al nombroj de instrukcioj, cikloj, branĉoj, branĉaj misprognozoj kaj L1-maltoj po mesaĝo (aŭ po bajto, po operacio). `--repeat` prenas la medianon kaj donas la variacian koeficienton inter ripetoj; sub la sama konstruaĵo, la ripeta mezurado de instrukcia nombro malmulte varias, sed inter sesioj ekzistas iom da sistema devio pro malsamaj proporcioj de la kalibraj ŝtupoj. `--base` igas la bazan linion kaj la aktualan binaraĵon mezuriĝi ronde alterne, kio pli rezistas al drivo ol unu-ronda sinsekva plenumo.

`--check` faras enkonstruitan memkontrolon. Direkto: `TypedSelect` estas tipa ŝelo de `Select`; la instrukcioj por unuo en ambaŭ linioj devas esti kongruaj ene de toleranco; post optigo de la vekiĝ-vojo de la elektilo, instrukcioj kaj cikloj devus malpliiĝi kaj konordi kun la ŝanĝo de `ns_med`.

La filtrado de la normtesto defaŭlte faras subŝnurajn konordojn, kaj la nombrado estas tra la tuta procezo, do unu foje eblas testi nur unu linion: kiam multaj linioj kongruas, la ilo aŭtomate provos denove per `--exact`, kaj nur eraras se ankoraŭ ne eblas elekti, anstataŭ doni mezuritan maljustan nombron. Se `perf_event_paranoid` estas tro alta, oni ankaŭ eraras eliri, ne silente redonante 0.

## Metrikoj

Ĉiu enskrribo unue kalibras la iteracian nombron ĝis kiam partio plenigas la ekzemplen fenestron, poste mezuras dekkvin ekzemplon, raportas mezon, mezajn absolutajn devion, P05, P95, kaj P50 / P99 / P999 vostalatecon el 128 unuopa operaciaj esploroj; kiam unuopa operaco estas pli mallonga ol la platforma horloĝgranuleco, la esploro aŭtomate mezuras super partio de kelkaj operacioj kaj rekalkulas, la partion notitan en `lat_iter`, por eviti ke nanosekundaj operacioj kvantigiĝu al 0. Fiks-partiaj scenaroj (ekz. tuta dosiera skanado) ne eblas dividi je unuopaj operacioj, do la supra vosto de la tuta partia ekzemplaro anstataŭas kaj la kampoj restas kompletaj (`lat_iter` estas 0). Travo eldoniĝas laŭ `Work`-unuoj: bajtaroj donas larĝbandon, mesaĝaroj donas msg/s, operaciaroj ne forfasas bajtan rapidecon. Se la absoluta devio de la ekzemplaroj superas la mezon je 10%, aŭ P95 superas la mezon je 1.5-oble (okaza alhaltiĝo), maksimume du grupoj re-mezuriĝas kaj la malpli disa grupo preniĝas; la remezura nombro notita laŭ la linio, por eviti ke momenta okupado de dividita maŝino polu la resumon. Se la sama scenaro registris plurajn hio-implimentojn, la resumo prenas la plej rapidan unuon kaj komparas kun la plej bona konkurento. Progreso iras tra la norma erara eldonado, la norma eldonado restas pura JSON por kolektoro legi.

Interne de la nukla blokita kanala scenaro, la fadeta planado-povo estas en la manoj de la operacsistemo, kaj la sama konstruo povas stabile fali en du malsamajn vekomodojn, la unu-ronda mezo do sekve ŝanĝiĝas multoble. Sub 2-oble diferenco ne devus decidiĝi per unu rondo; ripetota kolektado aŭ plialtigo de `--sec` antaŭ komparado.

${ ./bench/detail.md }
