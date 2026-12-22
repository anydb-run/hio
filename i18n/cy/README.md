# hio

Rhedfa amhos ardduol sy'n un ffaith ar y craidd, amres isel, wedi'i dylunio ar gyfer rhwyddi storio a thransmisiwn rhwydwaith llwybr aml.

Mae pob craidd gweithredu yn rhedeg cylch digwyddiadau a phwmp amres preifat yn annibynnol, mae'r llwybr poeth yn dileu gweithrediadau atomig a gwrthdaro clwydau, ac yn awtomatig yn dychwelyd amres ffisigol wag i'r system weithredol ar ôl i donnau cydamserol uchel foddi.

## Adnabod Perfformiad

11 dyfais go wedi'u codi'n brodorol, wedi'u cymhariaf ar yr un ddynais gyda `tokio`, `smol`, `compio`, `monoio` a llyfrgelloedd sianelau, cerddedion a bwyfferi bythyn amrywiol, gan gynnwys Linux (x86_64, aarch64), macOS a Windows, gydag 103 senario gymharadwy i gyd. Mae cyfartaledd geofedrig cyflymiad ar draws yr holl senarios yn ×1.4 (mae gwerth uwch na 1 yn golygu bod hio yn gyflymach):

| Platfform | Nifer y peiriannau | Cymedr geometrig y gymhareb cyflymu |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Mae prifimiau cydamseru (×6.6), dadansoddi enwau parth (×4.4), timeriau (×3.8), signalau (×3) a deilliad tasgau (×2.6) ar y blaen; mae sianeli, rhwydweithiau a chleientiaid gofynion wedi cyfartal â'r meincnod (×1), ac dim ond y tabl slotiau (×0.7) sydd ar ôl ar y cefn. Mae'r elfennau gwella wedi'u cofnodi yn [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Gweler [adroddiad gwerthuso](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md) am grynhoi categorïau, cymariaethau senario-wrth-senario a manylion peiriant-wrth-beiriant.

## Nodweddion craidd

- Uned-dalchadu sengl: pen tasg gyda chyfrif golygiad 56 beit, cylch parod sefydlog 2 KB gyda rhestr gollwng ymddisgynol, olwyn amser haenog 4 KB â map bitiau, atgof presennol uned-dalchadu is na 64 KB, llwybr poeth heb unrhyw gorchymyn atomig.
- Ailddosbarthu hyblyg tudalennau ffisegol: mae tabl slotiau bitmap dwy haen ar gyfer micro-dudalennau 4 KB a `PagedGenSlab` heb ddim cambrwydd yn gweithredu gyda ffin isaf genedlaethol ddyfnmon i atal camgysylltiadau, ac mae pool byffer cysoni tudalennau pum lefel yn dychwelyd cof ffisegol yn awtomatig yn ôl lefel dŵr llithriad. Gyda modiwl `idle` `hio_tcp`, mae 20,000 o gysylltiadau TCP gwag ar Linux yn defnyddio dim ond 15 bait o heap fesul cysylltiad (311.2 KiB o gof heap cyfan; gweler [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) a [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem) am fanylion).
- Gyrrwr brodorol ar bob platfform: mae Linux, ar gnewyllyn modern (5.1+), yn defnyddio `io_uring` yn ddiofyn ac yn cadw dadlwytho cnewyllyn; ar gnewyllyn hŷn neu mewn cynwysyddion cyfyngedig mae'n cwympo'n ôl yn awtomatig i `epoll`, gellir ei nodi gyda `RuntimeBuilder::backend` / `Backend` neu `HIO_LINUX_BACKEND`, ac ymholir am y gwir gefnyn trwy `Runtime::backend()`; mae macOS yn addasu lefelau gwasanaeth craidd mawr/bach ac awgrymiadau beit digwyddiad; mae Windows yn cyfuno profi byw beit-sero â chylchfa mewnbwn/allbwn heb edafau. Mae pob platfform yn cael ei becynnu ar wahân ac yn ei gwblhau ar wahân.
- Tiwneiddio ymaddasol i'r platfform: yn ystod y gwaith adeiladu, canfyddir pŵer isel, cwota CPU cgroup a nodau lleol NUMA, a newidir yn awtomatig i aros am dorcyr, osgoi edafau arolygu cnewyllyn, a dosrannu ciwiau cylch ar nodau lleol; mae edafau blocio yn diraddio yn ôl platfform (lefel gwasanaeth cefndir macOS, EcoQoS Windows, cyfyngu Linux i set o gnewyll effeithlonrwydd ynni), gellir eu golysgu gyda `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- Slicio orthogonall galluoedd: mae'r sylfaen rhwydwaith, trosglwyddo llifo, datagramau, socedau parth lleol, darllen/ysgrifennu ffeiliau, dadansoddi enwau parth, trosglwyddo amgryptiedig, cywasgu cynnwys a gofynion hypertext wedi'u datgysylltu oddi wrth ei gilydd; gellir galluogi nodweddion yn ôl angen, ac nid oes cost cyfieithu ar gyfer modiwlau heb eu galluogi.
- Gwrandal perthynas pur: yr haen cyfan yn seiliedig ar fodel gwrandal perthynas a phwmp bfffrud gweithredol sero, mae strffnau amgueddig yn defnyddio amgueddu/dad-amgueddu mewn lle heb bfffrud dwbl ac yn cefnogi gollwng craidd, mae peiriant cais yn defnyddio allweddion safle mewn-llinell a sganio fector lled-geir.

## Cynllun pecynnau haenog

Rhannir y gweithle yn haenau yn ôl cyfeiriad y dibyniaeth: contract, sylfaen, sylfeini POSIX, cefndir, amserlennu, parthau a phrotocolau, cymhwysiadau a ffasâd; mae hefyd set gwerthuso ar draws amserleni. Mae pob haen yn dibynnu ar yr haen islaw yn unig, a gall aelodau gael eu rhyddhau'n annibynnol.

1. Haen cytundeb: `hio_trait` (protocol dadansoddi byffer, topoleg caledwedd, deffroad traws-graidd a nodweddion gyrrwr orthogonal).
2. Haen sylfaen: `hio_slab` (rhestr gysylltiedig ymwthiol a thabl slot microdudalen), `hio_buf` (dadansoddi pwyntydd noeth, byffer toriad annatomaidd, pŵl cof pum lefel a chyfuniadau ffrwd cyffredinol), `hio_queue` (cylch cof a rannir heb glo traws-broses, tabl slot clo dilyniant a chysoni aros ar gyfeiriad).
3. Haen seilwaith POSIX: `hio_posix` (amlen POSIX a rennir gan gefnfeydd Linux a macOS), `hio_linux_sys` (primitifau system a rennir gan y ddwy ddolen ddigwyddiadau Linux), `hio_fsblock` (peiriant ffeiliau sy'n blocio, sy'n defnyddio `fs_driver_impl!` i gynhyrchu anfon ymlaen ar gyfer gyrrwyr ffeiliau), `hio_reactor` (peiriant parodrwydd a rennir gan y ddwy ddolen ddigwyddiadau POSIX, sy'n defnyddio `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` ac `uds_driver_impl!` i gynhyrchu anfon ymlaen ar gyfer gyrrwyr socedi).
4. Haen y cefnfeydd: `hio_uring` (cysylltiad uniongyrchol â'r cylch `io_uring` heb unrhyw amlen, gydag aroswyr aml-shot yn rhannu peiriant cyflwr `multishot`), `hio_linux` (addasu awtomatig rhwng `io_uring` ac `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, cefn pen profi anrhefn pendant yn y cof yn unig `hio_mock` a chefn pen metel noeth `hio_bare`. Cynhyrchir gyrrwyr socedi a ffeiliau `hio_epoll` a `hio_mac` gan facros yr haen sylfaen, ac ni chadwir ond y dolenni digwyddiadau, y handlenni cyhoeddus a galwadau system y platfform.
5. Haen amserlennu: `hio_exec` (dolen ddigwyddiad un-graidd a phŵl blocio sy'n cychwyn yn ddiog), `hio_sync` (cynsailfoned cysoni â chofnod mewnlin ar y pentwr heb ddynamu ar y pentwr), `hio_mesh` (grid sianeli traws-graidd a ddyrennir yn ddiog yn ôl y galw), `hio_chan` (sianeli blocio ac async heb glo).
6. Haen barth a phrotocol: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` a `hio_req`, ynghyd â `hio_http_base` a ddefnyddir gan gleient a gweinydd (gramadeg ffeiddiau a ddefnyddir ar y cyd gan HTTP/1.1, HTTP/2 a HTTP/3, Huffman a rhifau cynffon), `hio_compress` (cydymffurfiant `Accept-Encoding` RFC 9110, contract codi/dadcodi dim `dyn` a gweithrediadau Zstandard/Brotli/gzip), `hio_h2` (HPACK, codi/dadcodi fframiau RFC 9113 a gât darllediad genedlaethol un craidd) a `hio_http1` (sganiadu bythodau rheolydd SIMD, tabl tokeniau RFC 9110, rhannu llinellau ffeiddiau, ffenestr darllen ymlaen llaw a dadcodi segmentau).
7. Haen gymhwysiad: `hio_srv` (gweinydd HTTP/1.1, HTTP/2 a HTTP/3), `hio_srv_mw` (middleware HTTP cyffredinol: IP cleient ymddiriedol, CORS, terfyn maint corff gofyniad a amser gofyniad), `hio_restart` (trosglwyddo gwrando heb ataliadau a rhannu eBPF), `hio_quic` (trosglwyddo QUIC), `hio_quic_dcid` (lluniad ID cysylltiad targed QUIC, i'w rannu rhwng stac modd defnyddiwr a llywiant ailgychwyn eBPF), `hio_h3` (HTTP/3 a QPACK), `hio_cert` (cach tystysgrifau dynaidd un craidd) a `hio_cert_trait` (contract llwytho tystysgrifau).

8. Haen ffasâd: `hio_macro` (macrôs brosesol heb ddibyniaethau, yn defnyddio'r llyfrgell safonol yn unig) a'r ffasâd gosod statig haen uchaf `hio` (mae enw'r pecyn ac enw'r llyfrgell ill dau yn `hio`; defnyddir `#[doc(hidden)]` i guddio symbolau optimeiddio mewnol a chysylltu).
9. Set adolygu: `hio_bench` (sylfaen gweithredu cross-runtime) a `hio_bench_mem` (tystiolaeth cynhes cysylltiadau gwag mewn broses ynysedig).

Mae craidd RPC, casglwr Cookie dyfeisiau a chynlluniad codau cadarnhaeth, ac ymgynhyrchydd cod dim macron wedi'u gwahanu i'r storfa annibynnol [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); mae'r amgylchedd rhedeg porwr yn `@i18n.site/icode`. Wrth adeiladu'r ddwy storfa o'r cod ffynhonnell ar yr un pryd, rhaid clonio `hix` i'r cyfeiriadur ar yr un lefel â'r storfa hon (`../hix`); pan fo dim ond y cratiau a gyhoeddwyd yn cael eu defnyddio, defnyddiwch ddirwediad fersiwn i'r amgylchedd rhedeg hwn heb orfod clonio'r cod ffynhonnell.

## Defnydd a rhyngwyneb

Rhannu tasgau a esblygiad y golyddfa: gweler [issue](https://atomgit.com/anydb/hio/tree/main/issue). Mae enw pecyn Menmianbao yn `hio`, ac mae enw'r llyfrgell yn `hio`.

Mae'r fasad yn galluogi `macro`, `epoll` a `uring` yn ddiofyn; mae angen i'r enghreifftiau un craidd isod alluogi'r nodwedd `req` (sy'n tynnu `tcp`, `dns`, `tls`, `fs` a'r cywasgiadau llawn `zstd`/`br`/`gzip` yn ymddengys), tra bod yr enghreifftiau amlgraffig angen alluogi `tcp`.

Pan fydd `srv` neu `req` wedi'i alluogi, mae'r fasad yn cysylltu tair algorithm cywasgu yn ddiofyn; i gadw un algorithm yn unig, gellir defnyddio'r sliciau `compress-zstd`, `compress-br` neu `compress-gzip`. Os dim ond cydymffurfiant a contract sydd eu hangen (heb gysylltu unrhyw godydd/dadgodydd), defnyddiwch `compress`.

Mae'r fasad hefyd yn datgelu `hio::slab` (tabl slotiau cyffredinol), `hio::http` (gramadeg a chodi/dadcodi fformat llinell), `hio::compress` (contract codi cynnwys: `Encoding`, `Codec`, `CodecChain`, `DecodeLimit` a pherthynasau pob algorithm) a `hio::mock` (cynffrdd profi pendant); gellir ailddefnyddio gweithrediadau protocol a phrofiadau'n uniongyrchol heb gysylltu'n union â phacynnau islaw.

Enghraiftr rhedeg eithaf syml craidd sengl:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Creu cleient ac anfon cais HTTPS, darllen y corff ateb cyflawn
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Rhyngwynebau cyfleus

Mae ffasad `hio::tcp` bellach yn cynnwys swyddogaethau hwylus sy'n defnyddio'r craidd cyfredol, gan osgoi'r angen i greu `NetCore` â llaw:

```rust
#[hio::main]
async fn main() -> std::io::Result<()> {
    let listener = hio::tcp::listen("127.0.0.1:8080")?;
    let stream = hio::tcp::connect_host("example.com", 443).await?;
    // ...
    drop((listener, stream));
    Ok(())
}
```

- `listen` / `listen_reused`: yn rhwymo cyfeiriad gwrando ar graidd yr amser rhedeg cyfredol; mae'r olaf yn galluogi ailddefnyddio cyfeiriadau.
- `connect`: yn cysylltu â chyfeiriad rhifol.
- `connect_host` (angen y nodwedd `dns`): cysylltu'n uniongyrchol â llythrennau IP; dadansoddi enwau parth yn gyfartal rhwng A/AAAA a rhedeg cystadleuaeth amserol ar bob cyfeiriad, fel nad yw cyfeiriad gwael neu farw'n colli ond ychydig o ddeilliad RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: cael y dadansoddwr mewn gwlith ar y craidd cyfredol.

Rhyngwynebau cyfleus ar gyfer byfferi a ffeiliau:

- `hio::buf::ReadRentExt::append(buf)`: yn darllen yn uniongyrchol i gapasiti gweddilliol y `Vec` ac yn ymestyn ei hyd; pan fo'r capasiti sbâr yn sero, mae'n dychwelyd `Ok(0)`, heb unrhyw ddyraniadau canolradd.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: mae ysgrifennu safleol bellach yn defnyddio derbynnydd a rennir; mae'r ôl-ben yn cyflwyno gydag offset penodol, a gall ysgrifenniadau i sawl ystod anorgyffwrdd fod ar y gweill ar yr un pryd.

Enghraiftr strwyngwyliad cymesur craidd lluosog (dim cost dorym craidd am dorym):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Rhwymo ac ailddefnyddio cyfeiriad gwrando
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Derbyn mewn ffenestr rheoledig, yna ysgrifennu'n ôl yn wreiddiol (mae `write` yn addasu i gopi sero yn ôl maint y llwyth)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
