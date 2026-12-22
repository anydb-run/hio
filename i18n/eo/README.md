# hio

Transplatforma, po-nukla, unufadena, malmemoria asinkrona rulmedio, specife desegnita por stocmotoroj kaj multvoja retaj transsendoj.

Ĉiu ekzeka nuklo memstare funkcias privatan eventan ciklon kaj memortablon; la varaj vojoj forigas atomajn operaciojn kaj ŝlosilajn konkursojn, kaj post la subiriĝo de la alta konkurenca flodo aŭtomate restarigas liberan fizikan memoron al la operacsistemo.

## Performancaj komparoj

11 realaj maŝinoj, nacie kompilitaj, kompare kun `tokio`, `smol`, `compio`, `monoio` kaj diversaj kanaloj, vicoj kaj bajtarboj sur la samaj maŝinoj; kovrante Linux (x86_64, aarch64), macOS kaj Windows, kun entute 103 kompareblaj scenaroj. La geaŭria mezana akcelerfaktoro por ĉiuj scenaroj estas ×1.4 (pli granda ol 1 indikas, ke hio estas pli rapida):

| Platformo | N-ro de maŝinoj | Geometria meza plirapigfaktoro |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

La sinkronigaj prajmitivoj (×6.6), domajna nomresolvo (×4.4), tempigiloj (×3.8), signaloj (×3) kaj taska derivado (×2.6) gvidas; kanaloj, reto kaj klientaj petoj jam egalis la normon (×1), kaj nur la fendo-tabulo (×0.7) ankoraŭ postrestas. La plibonigpunktoj estas registritaj en [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Por klasifikitaj resumo, sceno-post-scena komparo kaj detaloj po nodo, vidu [raporto de mezurado](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Kernaj trajtoj

- Ununura-nera planado: 56-bajta deviite-nombra taska kapo, 2 KB fiksa preta cirklo kun enpenstra superra ligo-listo, 4 KB bitmapa etaga temporoda, ununura-nera rezidanta memoro sub 64 KB, nul atomaj instrukcioj sur la varma vojo.
- Fleksibla reakiro de fizikaj paĝoj: du-nivela bitmapa fendo-tabulo por 4 KB mikro-paĝoj kaj la nula-distingila `PagedGenSlab` kun monotona malsupra limo de generacioj por eviti erarajn trafojn; kvin-nivela paĝ-alĝustigita buferujo aŭtomate redonas fizikan memoron laŭ glita akvonivelo. Kun la `idle`-modulo de `hio_tcp`, sur Linux 20 000 senaktivaj TCP-konektoj okupas nur 15 bajtoj po konekto en la stako (entute 311.2 KiB da staka memoro; vidu [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) kaj [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Naskaj ĉeplatformaj ŝofaroj: Linux defaŭlte uzas `io_uring` en modernaj kernoj (5.1+) kaj konservas la keron oflodaĵon; en malnovaj kernoj aŭ limigitaj konteneroj ĝi aŭtome rifalinĝas al `epoll`, speificebla per `RuntimeBuilder::backend` / `Backend` aŭ `HIO_LINUX_BACKEND`, kaj la realecan ŝofaron konsultu per `Runtime::backend()`; macOS adaptiĝas al grandaj/malgrandaj nukleaj servniveloj kaj eventaj bajtaj signaloj; Windows kunfuzas nulbajan vivecoprovon kaj senfadenajn enen-elfluajn ringojn. Ĉiu platformo sendepende pakigatas kaj izolite kompilatas.
- Platformo-adapta agordo: dum la kompilo detektas malaltan potencon, cgroup-CPU-kvoton kaj NUMA-ankan nodon, aŭtome ŝanĝas al interrompa atendo, evitas kerajn rondirajn fadenojn kaj dividas ringajn vicojn sur la loka nodo; blokaj fadenoj malaltigiĝas laŭ platformo (macOS-fona servnivelo, Windows EcoQoS, Linux limigita al energisefika nuklea kunveno), superigebla per `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- Ortogonalaj kapableca-tranĉaĵoj: la retbazo, fluiga transsendo, datagramoj, lokaj domajnaj soketoj, dosiera legado kaj skribo, domajna nomresolvo, ĉifrita transsendo, enhava kunpremado kaj hipertekstaj petoj estas intere malkuplitaj; funkcioj estas aktivigataj laŭbezone, kaj neaktivigitaj moduloj kaŭzas nulan kompilan koston.
- Pura posedeca luporo: tuta stako bazita sur posedeca luporo kaj administrata fenestra nul-kopia modelo; ĉifritaj fluoj uzas du-bufreman lokan ĉifradon kaj malĉifradon kun nukla deŝargada subteno; peto-motoro uzas enlinian retejan ŝlosilon kaj vort-largan vektoran skanon.

## Hierarhia pakstrukturo

La laborspaco estas stratigita laŭ la dependeco-direkto: kontrakto, bazo, POSIX-fundamento, backendo, programado, domajno kaj protokolo, aplikoj, fasado; plu troviĝas trans-rundiga taksa kitaro. Ĉiu nivelo dependas nur de la subaj niveloj; la membroj povas esti sendepende publikigitaj.

1. Kontrakta tavolo: `hio_trait` (bufera dekompona protokolo, ĉaspiececa topologio, inter-nuklea vekigo kaj perpendikulaj ŝofaraj trajtoj).
2. Funda tavolo: `hio_slab` (enpenetra ligita listo kaj mikropaĝa fosa tabelo), `hio_buf` (nura-ptraj dekomponoj, neatomaj tranĉaj buferoj, kvinrangaj memorpoŝoj kaj universalaj fluaj kombiniloj), `hio_queue` (inter-procesaj senŝpantaj komuna-memoriaj ringoj, sekvenc-ŝpa fosa tabelo kaj adresa atend-sinkronigo).
3. POSIX-baza nivelo: `hio_posix` (POSIX-ĉirkaŭaĵo komuna por la Linux- kaj macOS-fonoj), `hio_linux_sys` (sistemaj primitivoj komunalaj de la du Linux eventcirkloj), `hio_fsblock` (blokema dosi-motoro, kiu per `fs_driver_impl!` generas dosiajn transdonaĵojn), `hio_reactor` (preta motoro komuna por la du POSIX eventcirkloj, kiu per `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` kaj `uds_driver_impl!` generas soklajn transdonaĵojn).
4. Fona nivelo: `hio_uring` (nula ĉirkaŭaĵo, rekta konekto al la `io_uring` ringo; multaŝaj atendiloj komunalas la `multishot` ŝtato-maŝinon), `hio_linux` (aŭtomata adapto inter `io_uring` kaj `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, pura memora determinisma kaosa-testa fono `hio_mock` kaj nuda-maŝina fono `hio_bare`. La soklaj kaj dosiaj transdonaĵoj de `hio_epoll` kaj `hio_mac` estas generitaj per baznivelaj makroj, tenante nur eventcirklojn, publikajn pozojn kaj platformajn sistemajn alvokojn.
5. Ordena tavolo: `hio_exec` (ununuklea eventa buklajo kaj malfru-ekigata blokeca poŝo), `hio_sync` (staka enlinia sinkroniga primumo kun nula kruta dividado), `hio_mesh` (laŭ-bezono malfrue dividata inter-nuklea kanala reto), `hio_chan` (blokaj kaj asinkaj senŝpantaj kanaloj).
6. Domena kaj protokola tavolo: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` kaj `hio_req`, kune kun la komuna al klientoj kaj serviloj `hio_http_base` (kuna gramatiko de kampoj por HTTP/1.1, HTTP/2 kaj HTTP/3, Huffman-kodado kaj prefiksaj entjeroj), `hio_compress` (negociado de `Accept-Encoding` laŭ RFC 9110, nula-`dyn`-kodaĵa kontrakto kaj efektivigoj por Zstandard/Brotli/gzip), `hio_h2` (HPACK, kadra kodado kaj malkodado laŭ RFC 9113, kaj unukerna generacia dissenda pordo) kaj `hio_http1` (SIMD-skano de kontrolbajtoj, token-tabulo laŭ RFC 9110, disdivido de kampaj linioj, antaŭlegada fenestro kaj chunked-malkodado).
7. Aplika tavolo: `hio_srv` (serviloj por HTTP/1.1, HTTP/2 kaj HTTP/3), `hio_srv_mw` (ĝenerala HTTP-mezvarilo: fidinda IP de kliento, CORS, limigo de grandeco de petkorpo kaj daŭro de peto), `hio_restart` (seninterrumpa transdono de aŭskultado kaj eBPF-direktilo), `hio_quic` (QUIC-transsendo), `hio_quic_dcid` (aranĝo de QUIC-celaj konektaj identigiloj, kundividata inter uzantstakaĵoj kaj eBPF-restartigaj rutinoj), `hio_h3` (HTTP/3 kaj QPACK), `hio_cert` (unukerna dinamika atestila bufero) kaj `hio_cert_trait` (kontrakto por ŝarĝado de atestiloj).

8. Fasada nivelo: `hio_macro` (procesa makro nur kun la norma biblioteko, sen dependoj) kaj la supranivela statika kunmetita fasado `hio` (paka nomo kaj biblioteka nomo ambaŭ `hio`; internaj agordoj kaj konektaj simboloj estas kaŝitaj per `#[doc(hidden)]`).
9. Evala kunservico: `hio_bench` (trans-ekzekutmedia funkcikapaca bazo) kaj `hio_bench_mem` (izolita proceza senokupa-konekta memora pruvo).

La kerno de RPC, la eltiriloj por kukeroj de aparatoj kaj kontrolkodoj, kaj la nula-makro-kodgenerilo estas disigitaj en la apartan deponejon [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); la retumila rultempo troviĝas en `@i18n.site/icode`. Kiam ambaŭ deponejoj estas konstruataj el fontkodo, `hix` devas esti elprenita al la samnivela dosierujo de ĉi tiu deponejo (`../hix`); se oni nur uzas jam publikigitajn crate-ojn, oni dependu de ĉi tiu rultempo laŭ versio kaj ne bezonas elpreni la fontkodon.

## Uzado kaj interfacoj

Taska divido kaj arkitektura evoluo: vidu [issue](https://atomgit.com/anydb/hio/tree/main/issue). La paka nomo de la fasado-pako estas `hio`, la biblioteka nomo estas `hio`.

La fronto defaŭlte aktivigas `macro`, `epoll` kaj `uring`; la subaj unukernaj ekzemploj bezonas aktivigi la `req`-funkcion (kiu implicitante alportas `tcp`, `dns`, `tls`, `fs` kaj la kompletajn kunpremadojn `zstd`/`br`/`gzip`), dum la plurkernaj ekzemploj bezonas aktivigi `tcp`.

Kiam `srv` aŭ `req` estas aktivigita, la fronto defaŭlte serias tri kunpremajn algoritmojn; por konservi nur unu algoritmon, oni povas uzi la tranĉaĵojn `compress-zstd`, `compress-br` aŭ `compress-gzip`; se necesas nur negociado kaj kontrakto (sen ligi ajnan kodadilon aŭ malkodilon), oni uzu `compress`.

La fronto ankaŭ publikigas la ĝeneralan fendo-tabulon `hio::slab`, la liniforman gramatikon kaj kodadon/malkodadon de `hio::http`, la kontrakton pri enhava kodado de `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` kaj agordoj por ĉiu algoritmo), kaj la determinisman testan backendon `hio::mock`. Protokolefektivigoj kaj testoj povas rekte repreni ilin sen rekte ligi al la subaj pakoj.

Ekzemplo de unu-nukla minima funkcio:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Krei klienton kaj sendi HTTPS-petojn, legi la tutan respondkorpon
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Facilaj interfaĉoj

La fasaĵo `hio::tcp` aldonas konvenajn funkciojn bazitajn sur la nuna kerno, evitante manuelan kreadon de `NetCore`:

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

- `listen` / `listen_reused`: ligo de aŭskulta adreso sur la nuna ekzeka kerno; la duuma aktivigas adres-reuzon.
- `connect`: konekto al cifera adreso.
- `connect_host` (postulas la trajton `dns`): rekta konekto per IP-literalo; domajnoj estas rezolvataj en interkalkulo de A/AAAA, kaj la konkurado por ĉiu adreso estas tempodislokigita. Malbona familio aŭ morta adreso kostas nur frakcion de unu RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: akiras la enfaden rezolvilon de la nuna kerno.

Facilaj interfaĉoj por la bufera kaj dosiera flankoj:

- `hio::buf::ReadRentExt::append(buf)`: legis rekte en la restan kapaciton de `Vec` kaj etendas ĝian longecon; revenas `Ok(0)` kiam la libera kapacito estas nula, sen meza aloko.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: lokigitaj skriboj nun uzas komunan ricevanton; la malantaŭo transdonas per eksplicita deklivo, kaj skriboj al pluraj disaj intervaloŝo povas samtempe esti daŭre.

Ekzemplo de multnukla simetria aŭskultado (nula transnukla vica kosto):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Ligi kaj reuzi la aŭskultan adreson
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Akceptu per administrata fenestro, poste reskribu ĝin senŝanĝe (`write` adaptas al nulkopio laŭ la grandeco de la ŝarĝo)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
