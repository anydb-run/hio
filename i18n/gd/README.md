# hio

Ruith asincronach eadar-phlatafaraim, aon theaglais gach niùclais le cuimhne ìosal, air a dhealbhadh gu sònraichte airson ean stòrachais is cur seachad lìonra ioma-shlighe.

Bidh gach niùclais chur-ruith a' cur lùb-tachartain is puil cuimhne prìobhaideach an gnìomh gu neo-eisimeileach, bidh slighean teth a' cur às do thrùpa atamach is farpais ghearrainn, agus nuair a bhriseas an smàl àrd-chomharrachd a-mach, bidh cuimhne fhisigeach saor air a chur air ais don t-siostam obrachaidh gu fèin-ghluasadach.

## Mion-sgrùdadh leasachaidh

Compàdadh tùsail air 11 inneal fìor, a' dèanamh coimeas air an aon inneal ri `tokio`, `smol`, `compio`, `monoio` agus canalan, cuairtearan, agus leabharlannan bhuinn-bhityo de gach seòrsa; a' còmhdach Linux (x86_64, aarch64), macOS agus Windows, le 103 sgeulachd coimeas. Is e ×1.4 am meadhan gheo-matamataigeach air an astar-àrdachadh airson gach sgeulachd (nas àirde na 1 a' ciallachadh gu bheil hio nas luaithe):

| Plataform | Àireamh òsan | Luathachadh mheadhanach geoimeatrach |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Tha prìomh-oibrichean sioncronachaidh (×6.6), tar-sgrùdadh ainmean-suirbhair (×4.4), tiomair (×3.8), comharran (×3) agus cruthachadh ghnìomhan (×2.6) air thoiseach; tha seanailean, lìonraidhean agus luchd-ceannach iarrtais air an ìre bhunaiteach a ruighinn (×1), agus chan eil ach an clàr slotan (×0.7) fhathast air dheireadh. Tha na nithean leasachaidh air an clàradh ann an [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Faic [aithisg mheasaidh](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md) airson cruinneachaidhean a rèir roinnean, coimeasan a rèir suidheachaidhean agus mion-fhiosrachadh gach inneil.

## Prìomh fheartan

- Sgiobadh aon-chridhe: ceann tasgaidh àireamhaireachd chlach 56 bhiot, feansa deiseil stèidhichte 2 KB a' cur an àrd sèine sùbailte tuiteamach, roth-ùine roinneil le mìnap 4 KB, cuimhne cunbhalach aon-chridhe nas lugha na 64 KB, gun stairn àtomach air an t-slighe teth.
- Ath-chuairteachadh sùbailte duilleagan corporra: cleachdaidh clàr slotan dà-shreathach bitmap le mic-dhuilleagan 4 KB agus `PagedGenSlab` gun chumha-sgrùdaidh crìoch ìre-sreatha monotonach gus buillean ceàrr a chasg; thèid am pasgan buafar còig ìrean de cho-thaobhadh duilleag a lorg air cuimhne corporra gu fèin-obrachail a rèir ìre uisge sleamhnachaidh. Còmhla ri modail `idle` de `hio_tcp`, chan eil gach fear de 20,000 ceangal TCP falamh air Linux a' gabhail ach 15 bait (311.2 KiB de chuimhne heap iomlan; faic [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) agus [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem) airson mion-fhiosrachadh).
- Dràibhear saoraidh air gach seata: Tha Linux a' cleachdadh `io_uring` gu dearfadh ann an kernelan ùr-nodha (5.1+) le toirt-kernel air a chumail; air kernelan còrr no ann an cothroman cuingichte, thilleas e gu `epoll` gu fèin-ghluasadach. Faodar a sònrachadh le `RuntimeBuilder::backend` / `Backend` no `HIO_LINUX_BACKEND`, is faodar an cùl fìor a lorg le `Runtime::backend()`; tha macOS a' cur an sàs ìrean-seirbheis nan còraichean mòra is bheaga le comharrachadh bayt-tachartais; tha Windows a' cur a-steach sgrùdadh-beatha null-bhaidh is cearcall-innput/ais-thoirt gun snàithlean. Tha gach seata air a roinn ann am pàigean sònraichte is air an iomairt faobrach.
- Fèin-cheangail seata: aig àm togail, sgrùdadh cùis-ìosal, cunntas CPU cgroup is nodal NUMA ionadail; gu fèin-ghluasadach, atharraich gu feitheamh-sgearran, seachain snàithleanan-criochnachadh-kernel is roinn cearcall-buifearan air an nodal ionadail; tha snàithleanan bacadh a' falbh a-rèir seata (ìre-seirbheis cùil macOS, EcoQoS Windows, cuingeachadh còraichean-innleachd Linux), is faodar `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL` a chur an sàs.
- Roinneadh comasan co-ortogonach: tha bunait an lìonraidh, sruthadh, daitheadan, sòicheadan raoin ionadail, leughadh-is-sgrìobhadh fhaidhle, tar-sgrùdadh ainmean-suirbhair, ceadachadh, teannachadh susbaint agus iarrtasan hypertext air an sgaradh bho chèile; thèid feartan a chur air adhart a rèir feumalachd, agus chan eil cosgais co-dhèanamh sam bith ann airson modailean nach eil air an comasachadh.
- Leasa dhreach glan: stac iomlan stèidhichte air leasa dhreach is modh gun-choipe uinneag stiùirichte, bidh sreathan crioptaichte a' cleachdadh crioptachadh/fosgladh anns an àite gun dà phuilleag-bhàffair le taic airson falamhachadh niùclas, bidh ean iarrtasan a' cleachdadh iuchraichean làraich a-staigh is scan bheactair leud-facail.

## Structar pacaid sèitheamhach

Tha an t-seòmra-obrach air a roinn ann an ìrean a-rèir stiùir nan eis: conractan, bon, bunas POSIX, cùl-bheula, suidheachadh, raon is pròtocal, aplacaidean, is facad, a bharr air suite measa eadar-runnadh. Cha bhi gach ìre ag eis ach an ìre gu h-ìosal, is faodar gach ball a leigeil ma sgaoil air a bheatha fhèin.

1. Ìre-chonainn: `hio_trait` (prothaid briseadh-buifearan, toposgaidh luing, cuairt-eadar-còraich is comasan dràibhraidh onarach).
2. Ìre-bunais: `hio_slab` (sreap-ionnsaigheach is clàr-slota micro-page), `hio_buf` (briseadh-phointear cruaidh, buifearan gearraidh neo-ath-mhaidhnic, còig ìre pòla cuimhne is combinadair sruth coitcheann), `hio_queue` (cearall cuimhne-roinnadh eadar-chnamhach gun chlaon, clàr-slota sreath-luach is co-ionannachd feitheamh-aidhir).
3. Seata bon-PXIX: `hio_posix` (cuairt-PXIX a tha còrr aig cùl-thaobh Linux is macOS), `hio_linux_sys` (prìomh-atharrachaidhean siostam a tha còrr aig dà chuairt-thachartais Linux), `hio_fsblock` (innleag fhaidhle blocaichte, a' gineadh stiùiriche faidhle-leasachaidh le `fs_driver_impl!`), `hio_reactor` (innleag deiseil a tha còrr aig dà chuairt-thachartais PXIX, a' gineadh stiùiriche suigheadh-leasachaidh le `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` is `uds_driver_impl!`).
4. Cùl-thaobh: `hio_uring` (ceangal dìreach gun chuingeachan gu cearcall `io_uring`, cuairt-thachartais ioma-shot a' cur `multishot` stàit-mheacainn ann an còrr), `hio_linux` (auto-aiste `io_uring` is `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, cùl-thaobh deuchainn chaos dearbhach cuimhne glan `hio_mock` is cùl-thaobh mionaid `hio_bare`. Tha stiùirichean suigheadh is faidhle aig `hio_epoll` is `hio_mac` air an gineadh le maoch seata bon, dìreach a' cumail na cuairt-thachartais, làimhsean fosgaichte is gairm siostam na platairime.
5. Ìre-sgrìobhaidh: `hio_exec` (cuairt-thachartais aon-choireach is bogsa bacadh lùb-dhealaichte), `hio_sync` (prìomh-chanan co-ionannachaidh stac-innleadach gun dhòigheachd stac), `hio_mesh` (lìonra cluich eadar-choireach ro-mheasgte a rèir feum), `hio_chan` (cluich bacadh is neo-shinkilte gun chlaon).
6. Sreathan raoin is phròtacail: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` agus `hio_req`, a bharrachd air `hio_http_base` a thathar a' roinn eadar luchd-ceannach agus frithealaichean (gramadaichean fheadhain, Huffman agus slàn-àireamhan ro-làimh a tha coitcheann do HTTP/1.1, HTTP/2 agus HTTP/3), `hio_compress` (co-chòrdadh `Accept-Encoding` a rèir RFC 9110, cùmhnantan co-dhèanamh-is-de-chòdachaidh gun `dyn` agus co-dhèanamhan Zstandard/Brotli/gzip), `hio_h2` (HPACK, co-dhèanamh-is-de-chòdachadh fhrèamaichean RFC 9113 agus geata craolaidh ginealaich aon-chridhe) agus `hio_http1` (sgrùdadh bhaitan-smachd le SIMD, clàr tokenan RFC 9110, roinneadh loidhnichean fheadhain, uinneag ro-leughaidh agus de-chòdachadh chunked).
7. Sreath aplacaidean: `hio_srv` (frithealaichean HTTP/1.1, HTTP/2 agus HTTP/3), `hio_srv_mw` (meadhan-bhathar HTTP coitcheann: IP luchd-ceannach earbsach, CORS, crìochan meud bodhaig iarrtais agus ùine-freagairt iarrtais), `hio_restart` (glacadh èisteachd gun bhriseadh agus roinneadh le eBPF), `hio_quic` (cuairteachadh QUIC), `hio_quic_dcid` (cruth ID ceangail targaid QUIC, airson stac làn-cleachdaiche agus ath-thòiseachadh-rathaid eBPF a cho-roinn), `hio_h3` (HTTP/3 agus QPACK), `hio_cert` (tasgadan teisteanais dinimigeach aon-chridhe) agus `hio_cert_trait` (cùmhnant luchdachaidh teisteanais).

8. Ìre an fhacaide: `hio_macro` (meacros-proiseas stàiteard gun eis) is facad staitig a' bhlàr as àirde `hio` (is e `hio` an t-ainm-pacaidh is an t-ainm-leabharlann, le comharran tiùnaich is ceangail a-staigh air an cùrrach le `#[doc(hidden)]`).
9. Seata mheacaidh: `hio_bench` (bun-lìon perfoirmans eadar-ruidim) is `hio_bench_mem` (deallachadh cuimhne ceangla fhalamh ann am pròiseas faoinnte).

Chaidh cridhe RPC, inneal tarraing Cookie inneil agus facal-faire, agus gineadair-còd gun mhacrao a sgaradh dha stòr fa-leth [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); tha an t-àrainneachd ruith brabhsair suidhichte aig `@i18n.site/icode`. Nuair a thèid an dà stòr a thogail bho thùs, feumar `hix` a sgrìobhadh a-steach don chatalog aig an aon ìre ris an stòr seo (`../hix`); ma thathar dìreach a' cleachdadh cratean air an cur air bhog, feumar an t-àrainneachd ruith seo a bhith an urra ris a rèir an tionndaidh, agus chan eil feum air tùs a sgrìobhadh a-steach.

## Cleachdadh is Eadar-aghaidh

Airson sgaradh nan tasgaidhean agus leasachadh an structair, faic [issue](https://atomgit.com/anydb/hio/tree/main/issue). Is e `hio` ainm a' phacaid fhacadh, agus is e `hio` ainm a' leabhair.

Tha `macro`, `epoll` agus `uring` air an comasachadh mar roghainn bhunaiteach aig an t-susbaint; feumar am feart `req` a chur air a' chomharradh aon-chridhe gu h-ìosal (a bheir `tcp`, `dns`, `tls`, `fs` agus an làn theannachadh `zstd`/`br`/`gzip` a-steach gu h-impliciteach), agus feumar `tcp` a chur air a' chomharradh airson an comharradh ioma-chridhe.

Nuair a thèid `srv` no `req` a chur air, bidh an t-susbaint mar roghainn bhunaiteach a' ceangal trì algairim teannachaidh; airson dìreach aon algairim a chumail, faodar na sliseagan `compress-zstd`, `compress-br` no `compress-gzip` a chleachdadh; mura h-eil feum ach air co-chòrdadh agus cùmhnantan (gun co-dhèanamh no de-chòdachadh sam bith a cheangal), cleachd `compress`.

Tha an t-susbaint cuideachd a' fosgladh clàr slotan coitcheann `hio::slab`, gramadaiche agus co-dhèanamh-is-de-chòdachadh foirmean-loidhne `hio::http`, cùmhnantan còdachaidh susbaint `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` agus rèiteachaidhean gach algairim), agus cùl-taic dheuchainn cinnteach `hio::mock`. Faodar na h-implementachaidhean pròtacail agus na deuchainnean ath-chleachdadh gu dìreach, gun fheum air pacaidean nas ìsle a cheangal gu dìreach.

Eisimpleir ruith aon-niùclais aon-èifeachd:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Cruthaich eòlaiche is dèan iarrtas HTTPS, leugh an corp freagairt gu lèir
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### EileamaidEAN goirid

Chaidh gnìomhan goireasach stèidhichte air a’ chridhe làithreach a chur ris an fhaçade `hio::tcp`, gun fheum tuilleadh air `NetCore` a chruthachadh le làimh:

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

- `listen` / `listen_reused`: ceanglaidh iad seòladh èisteachd ris a’ chridhe runtime làithreach; cuiridh am fear mu dheireadh ath-chleachdadh seòlaidh an comas.
- `connect`: dèan ceangal ri seòladh àireamhach.
- `connect_host` (feumaidh `dns`): ceangal dìreach aon-lìteral IP; fuasgladh ainm-dhùthais a-rèir A/AAAA mheasgaichte, a' farpais gach seòladh le farpais ghluasadach – chan eil dachaigh mharbha no seòladh marbh ach a' call beagan aon RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: a faighinn fuasglaiche a-steach an earrag an coir an dràsta.

EileamaidEAN goirid air taobh a' bhuabhaigh is a' chloinne-faidhle:

- `hio::buf::ReadRentExt::append(buf)`: leugh gu dìreach dhan chomas a tha air fhàgail ann an `Vec` agus leudaich an fhaid aige; till `Ok(0)` nuair a bhios an comas saor neoni, gun riarachaidhean eadar-mheadhanach sam bith.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: tha sgrìobhaidhean a-rèir suidheachaidh a-nis a’ cleachdadh glacadair co-roinnte; cuiridh am backend a-steach iad aig an offset a tha air a thoirt seachad gu soilleir, agus faodaidh grunn sgrìobhaidhean air raointean nach eil a’ dol thar a chèile a bhith air an rathad aig an aon àm.

Eisimpleir faighneachd chumharrach ioma-niùclais (gun chosgais sreabhaidh eadar-niùclais):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Ceangail is ath-chleachd seòladh a' nasgaidh
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Gabhail uinneag stiùirteach, an uair sin sgrìobh air ais mar bha e (`write` a' gabhail a-steach meud a' phàirt-luchd gu fèin-ghluasadach, gun chopa)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
