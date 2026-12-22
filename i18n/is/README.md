# hio

Þversjórnkerfa, ásynkron rúntíma með einum þráð á hvern kjarna og lítilum minnaskammti, hannað sérstaklega fyrir geymsluhvel og margleiðanetflutning.

Hver keyrskjarni keyrir sjálfstæðan eigin atburðahring og minnipóll. Á heitu slóðunum eru atómaaðgerðir og láskapphlaup fjarlægðar, og þegar háþýtt samstillingarþrep þægir er laus eðlisminni sjálfkrafa endurgreidd til stjórnkerfis.

## Framleiðslutest

Smíðað innfætt á 11 raunverulegum tækjum og borið saman við `tokio`, `smol`, `compio`, `monoio` og ýmsar rása-, biðröð- og bætabúferbiblíótök á sömu tækjum; nær yfir Linux (x86_64, aarch64), macOS og Windows, samtals 103 samanburðarsvið. Geometrískt meðaltal hraðvöxtar yfir öll sviðin er ×1.4 (stærri en 1 þýðir að hio er hraðvirkari):

| Vettvangur | Fjöldi hýsivéla | Geómetrískt meðalhraðamargfeldi |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Samstillingsprimitív (×6,6), uppgjör netheita (×4,4), tímamælir (×3,8), merki (×3) og stofnun verkefna (×2,6) liggja í fararbroddi; rásir, net og fyrirspurnarviðskiptavini hafa náð jafnvægi við viðmiðuna (×1), en aðeins slótaskrá (×0,7) er enn á eftir. Bætingavali er skráð í [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Samantekt eftir flokk, samanburður eftir notkunartilviki og ítarlegar upplýsingar eftir vélmálsbúnaði má finna í [matsskýrslunni](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Kerneiginleikar

- Skipulagning fyrir einn kjaran: 56-bygga skýrður teljandi verkefnahaus, 2 KB fastur klárhringur í samspili við invasíska yfirkoma rennulið, 4 KB bitamyndarþættar tímarúnur, fastur minni fyrir einn kjaran undir 64 KB, engar atómískar skipanir á heita ferlinu.
- Sveigjanleg endurheimt eðlisfræðilegra síðna: tvílagabítamótsskrá með 4 KB smásíðum og `PagedGenSlab` án aðgreiningarformúlu, í samspili við einra stefnu neðri mörk kynslóðar til að koma í veg fyrir rangar samsvörunir, með fimmstigs buferbásum fyrir síðujöfnun sem skila eðlisfræðilegu minni sjálfkrafa eftir rennandi vatnsstigi; í samspili við `idle`-eininguna í `hio_tcp` tekur hver ein af 20.000 óvirkum TCP-tengingum á Linux aðeins 15 bait af steypli (311,2 KiB af steyplisminni samtals, sjá nánar [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) og [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Innfæðir heilvökvulegir tæknibreytir: Linux notar `io_uring` sjálfgefið í nútímakjörnum (5.1+) og varðveitir kjarnaafhendingu, fellur sjálfkrafa til `epoll` í eldri kjörnum eða takmörkuðum ígildum; bakendann má tilgreina með `RuntimeBuilder::backend` / `Backend` eða `HIO_LINUX_BACKEND`, og raunverulegan bakenda má skoða með `Runtime::backend()`; macOS aðlagast þjónustustigum stóra- og litlirra kjarna og atvinnubita-forboðum; Windows sameinar núllbitalífsgreiningu og I/O hringi án þræða. Hver vökvur er aðskildur í eigin pakka og einangrað þýddur.
- Vökvaaðlagaðar stillingar: Við byggingu greinir kerfið lágorkukerfi, cgroup CPU-kvóta og NUMA staðbundna hnúta; skiptir sjálfkrafa um í rofavið, forðar kjarnapollingarþráða og úthlutar hringaöskur á staðbundnum hólmi; biðþræðir minnka stigu eftir vökva (macOS bakgrunnsþjónustustig, Windows EcoQoS, Linux takmarkað á orkuafköst kjarnasafn), má ofanna með `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- Rétt hornrétta sundurliðun hæfileika: netgrundvöllur, streyming, dátagram, staðbundin sokkettakví, skráarlestur og -skrift, uppgjör netheita, dulkóðuð sending, innihaldsþjöppun og ofurtextafyrirspurnir eru aðskildar hvor frá öðrum; eiginleikar virkjaðir að þörfum, óvirkaðar einingar valda engum þýðingarkostnaði.
- Hrein eignarútilega: Heildarstackur byggður á eignarútilegu og stjórnuðum glugga núllskrefsmódeli, dulkóðuð straumar nota dulkóðun/afkóðun án tvíbúferðunar á staðnum með kjarnaafhleðslu, beiðjakerfi notar innfelldir staðarklyflir og orðbreidda vektoraskana.

## Lagsett pakkalag

Vinnusvæðið er skipt í lög eftir háðssamböndum: samningur, undirstöður, POSIX-grunnur, bakendur, áætlanagerð, svið og samskiptareglur, forrit og yfirborð; auk þess er til matssafn sem nær yfir fleiri keyrsluumhverfi. Hvert lag treystir aðeins á lögin undir sér og meðlimir geta gefið sig út sjálfstætt.

1. Samningursslagið: `hio_trait` (búfaskiptingarsamningur, hagnýtarhönnun, milli-kjarna vekja og sjálfstæðir tæknibreytjueiginleikar).
2. Grunnlagslagið: `hio_slab` (innfeldar ketjur og smásíðuslóðatalburður), `hio_buf` (rauðslóðarskipting, atómlausar skurðarbúfar, fimm stanga minnisgarður og almennir straumsamsetningar), `hio_queue` (milli-vinna lókalaus sameiginlegur minningaringur, röðunarsperra slóðatalburður og slóðbiðsamsömunur).
3. POSIX-grunnlagið: `hio_posix` (POSIX-umbúðir sem Linux- og macOS-bakendarnir deila), `hio_linux_sys` (kerfisfrumeiningar sem tvær Linux-atburðalykkjur deila), `hio_fsblock` (blokkandi skráarvél sem býr til áframsendingar skráarekils með `fs_driver_impl!`), `hio_reactor` (tilbúnaðarvél sem tvær POSIX-atburðalykkjur deila og sem býr til áframsendingar sokkarekla með `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` og `uds_driver_impl!`).
4. Bakendalagið: `hio_uring` (tengist beint `io_uring`-hringnum án umbúðalaga og multi-shot-biðarar deila `multishot`-ástandsvél), `hio_linux` (aðlagar sig sjálfkrafa að `io_uring` og `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, `hio_mock` (bakendi fyrir ákvarðanlegar ringulreiðarprófanir eingöngu í minni) og `hio_bare` (bakendi fyrir beran vélbúnað). Sokka- og skráareklar `hio_epoll` og `hio_mac` eru búnir til með makróum grunnlagsins og einungis atburðalykkjur, opinber handföng og kerfisköll vettvangsins eru eftir.
5. Skiptslugið: `hio_exec` (einn-kjarna atvinnuhringur og seinni-vin klemmupollur), `hio_sync` (stack-innlægðir án hlaugsúthlutunar samstillingarprýmir), `hio_mesh` (seinni-vin úthlutun eftir þörf milli-kjarna rásanet), `hio_chan` (klemmandi og ósamstilltar lókalausar rásir).
6. Viðfangssvið og samskiptalög: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` og `hio_req`, auk `hio_http_base` sem er sameiginlegt fyrirspurnarviðskiptavinum og þjónum (málfræði reita sem HTTP/1.1, HTTP/2 og HTTP/3 deila, Huffman og forskeytaintegundir), `hio_compress` (samræmi um `Accept-Encoding` samkvæmt RFC 9110, samningur um kóðun og afkóðun án `dyn` og útfærslur fyrir Zstandard/Brotli/gzip), `hio_h2` (HPACK, rammaskipting og -kóðun samkvæmt RFC 9113 og einkjarna kynslóðarbreiðsluhlið) og `hio_http1` (SIMD-skönnun stýribita, token-skrá samkvæmt RFC 9110, sundurliðun reitaraðra, forlestrargluggi og chunked-afkóðun).
7. Forritunarlög: `hio_srv` (HTTP/1.1-, HTTP/2- og HTTP/3-þjónn), `hio_srv_mw` (almennir HTTP-millihluti: áreiðanleg IP viðskiptavina, CORS, takmörkun á stærð fyrirspurnarinnar og vinnslutími fyrirspurnar), `hio_restart` (truflunarlaus yfirfærsla hlustunar og eBPF-skipting), `hio_quic` (QUIC-sending), `hio_quic_dcid` (uppsetning marktengingarauðkennis QUIC, sameiginleg fyrir notendaháða stakka og eBPF-endurrásun), `hio_h3` (HTTP/3 og QPACK), `hio_cert` (einkjarnabúin, kvík vottorðaskrá) og `hio_cert_trait` (samningur um hleðslu vottorða).

8. Yfirborðslag: `hio_macro` (ferilsmakrór án ytri háðs – hreint staðalbókasafn) og yfirborðið `hio` fyrir kyrrstæða samsetningu á efsta lagi (bæði pakka- og bókmenanavnið er `hio`; innri stillingar og tengitákn eru faldar með `#[doc(hidden)]`).
9. Mælingaklúbbi: `hio_bench` (mælingar í gegnum keyrslutíma) og `hio_bench_mem` (skilts ferli laussambönds minnissönnun).

Kjarni RPC, Cookie-viðmót tækja og afkóðari staðfestingarkóða og frumkóðagerðari án makróa hafa verið sundurliðað í sjálfstætt vöruhús [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); keyrsluumhverfi vafrans er staðsett í `@i18n.site/icode`. Þegar bæði vöruhúsin eru smíðuð úr frumkóða þarf að skrá `hix` í sömu yfirstétt og þetta vöruhús (`../hix`); ef aðeins er notað gefið crate þá er keyrsluumhverfið bundið við útgáfu, án þess að ná í frumkóða.

## Notkun og tengimót

Verkefnaskipting og arkitektúrþróun má sjá í [issue](https://atomgit.com/anydb/hio/tree/main/issue). Pakkanafn framhliðarpakkans er `hio`, bókasafnsnafnið er `hio`.

Víglúkan virkjar sjálfgefið `macro`, `epoll` og `uring`; einkjarnadæmin hér fyrir neðan krefjast þess að `req`-eiginleikinn sé virkjaður (sem felur í sér `tcp`, `dns`, `tls`, `fs` og fulla þjöppun með `zstd`/`br`/`gzip`), en fjölkjarnadæmin krefjast þess að `tcp` sé virkjaður.

Þegar `srv` eða `req` er virkjað tengir víglúkan sjálfgefið saman þrjár þjöppunaraðferðir; til að halda aðeins einni aðferð má nota sneiðarnar `compress-zstd`, `compress-br` eða `compress-gzip`; ef aðeins þarf samræmi og samninga (án þess að tengja neina kóðunaraðferð) má nota `compress`.

Víglúkan birtir einnig almenna slótaskrána `hio::slab`, línulaga málfræði og kóðun/afkóðun í `hio::http`, samning um innihaldskóðun í `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` og stillingar fyrir hverja aðferð) og ákvarðanlega prófunarbakenda í `hio::mock`; útfærslur samskiptareglna og prófanir má endurnýta beint, án þess að tengjast beint neðri pökkum.

Múnímalegt dæmi um einra kjarna keyrslu:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Búa til viðmót og senda HTTPS-beiðni, lesa heildar svarið
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Hægindaviðmót

Í `hio::tcp` yfirborði eru bætt við þægindafalla sem byggjast á núverandi kjarna, þannig að ekki þarf að mynda `NetCore` handvirkt:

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

- `listen` / `listen_reused`: Bindur hlustunarnetfang á núverandi kjarna, sú síðari virkar uppreysingu netfanga.
- `connect`: Tengist tölulegu netfanga.
- `connect_host` (krefst eiginleikans `dns`): bein tenging við IP-tölur sem texta; fyrir netheiti er A/AAAA-svörun framkvæmd víxlvisi og hraðkeppni er haldið á hverju netfangi með tímasettri dreifingu; bilað eða dauð netfang tapar aðeins broti af einum RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: fáa þráðbundinn nafnlausnara núverandi kjarna.

Hægindaviðmót fyrir buffur og skrár:

- `hio::buf::ReadRentExt::append(buf)`: Les beint í lausan rúmmáta `Vec` og stækkar lengdina; skilar `Ok(0)` þegar lausur rúmmáti er núll, án miðlungsefni.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: Skilgreind skrif notu nú sameiginlegan móttakanda, bakendur skila með skýrri hliðrun, og skrif á mörg óskipt bil geta verið í gangi samstundis.

Margfjöldi kjarna samhverf hlýsdæmi (núll kjarna-ás raðkostnaður):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Fest og endurnýta hlustunarvist
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Taka við í hýddum glugga og skrifa upplýsingarnar síðan óbreyttar aftur (`write` aðlaga sig að stærð gagnabyrðarinnar og notar núllafritun)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
