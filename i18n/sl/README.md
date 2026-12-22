# hio

Večplatformsko asinhrono izvajalno okolje z eno niti na jedro in nizko porabo pomnilnika, zasnovano posebej za shrambene mehanizme in večpotni omrežni prenos.

Vsako izvajalno jedro neodvisno poganja zasebno zanko dogodkov in pomnilniški bazen, na vroči poti odpravlja atomske operacije in teknovanje za ključavnice, ko pa se sunki visoke vzporednosti umirjijo, samodejno vrne neuporabljen fizični pomnilnik operacijskemu sistemu.

## Ocena zmogljivosti

Nativno prevedeno na 11 pravih strojih, s primerjavo na istih strojih z `tokio`, `smol`, `compio`, `monoio` ter različnimi knjižnicami kanalov, vrst in bajtnih odbojnikov. Obseg: Linux (x86_64, aarch64), macOS in Windows, skupaj 103 primerljivih scenarijev. Geometrijska povprečna pospešitev vseh scenarijev znaša ×1,4 (vrednost > 1 pomeni, da je hio hitrejša):

| Platforma | Število strojev | Geometrično povprečno pospeševanje |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Vodilne so sinhronizacijske primitive (×6,6), razreševanje domen (×4,4), časovniki (×3,8), signali (×3) in izpeljava nalog (×2,6); kanali, omrežje in odjemalec zahtev so dosegli referenčno raven (×1), zaostaja le tabela rež (×0,7). Izboljšave so zabeležene v [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Razvrščeni povzetek, primerjava po scenarijih in podrobnosti po strojih so v [poročilu o ocenjevanju](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Ključne značilnosti

- Urejanje enojnega jedra: 56-bajtna glava naloge s števcem z odmikom, fiksni prsteneš pripravljenih nalog velikosti 2 KB v kombinaciji z invazivnim prelivnim seznamom, hijerarhijsko časovno kolo s 4-KB bitovnim grafom; rezidentni spomin enojnega jedra pod 64 KB, nič atomarnih ukazov na vročem poteku.
- Prožna ponovna pridobitev fizičnih strani: dvonivojska bitovna slika za mikrostrani velikosti 4 KB in tabela rež s `PagedGenSlab` brez diskriminatorja skupaj z monotono spodnjo mejo generacij preprečujeta napačne zadetke; petstopenjski medpomnilnik, poravnan s stranmi, po drseči vodni gladini samodejno vrača fizični pomnilnik. V kombinaciji z modulom `idle` iz `hio_tcp` na Linuxu 20.000 neaktivnih povezav TCP zahteva na povezavo le 15 bajtov kupnega pomnilnika (skupaj 311,2 KiB kupnega pomnilnika; podrobnosti v [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) in [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Nativni celoplatformni gonilniki: Linux na sodobnih jedrih (5.1+) privzeto uporablja `io_uring` z jedrskim razbremenjevanjem, na starejših jedrih ali v omejenih kontejnerjih pa samodejno preklopi na `epoll`; gonilnik je mogoče določiti z `RuntimeBuilder::backend` / `Backend` ali `HIO_LINUX_BACKEND`, dejanski gonilnik pa poizvedeti prek `Runtime::backend()`; macOS je prilagojen za ravni storitve velikih in majhnih jedrov ter namige o številu bajtov v dogodkih; Windows združuje ničlo javo za preverjanje delovanja in krogli vhod/izhod brez nití. Vsaka platforma je ločeno pakirana in izolirano kompilirana.
- Platformno prilagodljivo strojnjanje: ob gradnji se zazna nizkomočni način, kvota CPU za cgroup in lokalni NUMA vozel, samodejno preklopi na čakanje na prekinitve, izogiba se nitim za vpenjanje jedra in dodeli krogovne vrste na lokalnem vozelu; blokirajoče niti se po platformi spustijo (macOS: ozadjska raven storitve, Windows: EcoQoS, Linux: omejitev na skupino jedrov za energijsko učinkovitost); prekrito se da z `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- Ortogonalno razčlenjevanje zmogljivosti: omrežna osnova, pretakanje, datagrami, lokalni domenski soketi, branje in pisanje datotek, razreševanje domen, šifriran prenos, stiskanje vsebin in zahtevki za hipertekst so med seboj ločeni; funkcionalnosti se vklopijo po potrebi, neuporabljeni moduli pa ne povzročajo nobenih stroškov kompilacije.
- Čisto lastniško izposojanje: celoten sklad temelji na modelu lastniške izposoje in ničelnega kopiranja z upravljanimi okni; šifrirani tokovi uporabljajo šifriranje in dešifriranje na mestu brez dvojnega medpomnjenja ter podpirajo preložitev na jedro, mehanizem zahtev pa uporablja vgrajene ključe spletnih mest in vektorsko pregledovanje v širini strojne besede.

## Plastnata struktura paketov

Delovni prostor je razdeljen v sloje glede na smer odvisnosti: pogodbe, temelji, POSIX-osnovni del, zaledni del, razporejanje, domene in protokoli, aplikacije ter vmesniški sloj; poleg tega je na voljo tudi medizvrstitveni ocenjevalni komplet. Vsak sloj je odvisen samo od sloja pod njim, njegove člane pa je mogoče objavljati neodvisno.

1. Pogodbeni sloj: `hio_trait` (protokol razcepitve pušob, strojna topologija, prebujenje med jedri in pravokotne lastnosti gonilnikov).
2. Osnovni sloj: `hio_slab` (invazivne povezane vrste in tabele slotov mikrostrani), `hio_buf` (razcepitev goli kazalcev, neatomarne rezinske puščobe, petstopenjski pomnilniški bazeni in splošni kombinatorji toka), `hio_queue` (medprocesna brez-zatika deljena pomnilniška krogla, tabela slotov s sekvenčno zatiko in sinhronizacija čakanja na naslov).
3. POSIX osnovna plast: `hio_posix` (POSIX ovoj, skupen za backend Linux in macOS), `hio_linux_sys` (sistemski primitivi, skupni za oba Linuxova dogodkovna zanka), `hio_fsblock` (blokirajoči datotečni pogon, z `fs_driver_impl!` generira posredovanje datotečnih gonilnikov), `hio_reactor` (pripravljenostni pogon, skupen za oba POSIX dogodkovna zanka, z `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` in `uds_driver_impl!` generira posredovanje soketovih gonilnikov).
4. Backend plast: `hio_uring` (neposredna povezava s `io_uring` zanko brez ovoja, večkratni čakalnik deli `multishot` samodelevec), `hio_linux` (samodejna prilagoditev `io_uring` in `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, backend za čisto pomnilniško deterministično kaotično testiranje `hio_mock` in backend za golo železje `hio_bare`. Soketovi in datotečni gonilniki v `hio_epoll` in `hio_mac` so generirani z makri osnovne plasti, ohranjeni so le dogodkovna zanka, javni ročaji in sistemske klice platforme.
5. Slog razporejanja: `hio_exec` (enosedrovna zanka dogodkov in blokirajoči bazen z zamaknjim zagonom), `hio_sync` (sinkronizacijski primitivi, vgrajeni v kopček brez dodeljevanja z bala), `hio_mesh` (mreža medjedrnih kanalov z zamaknjeno dodelitvijo po potrebi), `hio_chan` (blokirajoči in asinhroni brez-zatiki kanali).
6. Sloji domen in protokolov: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` in `hio_req`, pa tudi skupna `hio_http_base` za odjemalce in strežnike (skupna slovnična pravila za polja ter Huffmanova in predgonska celoštevilčna koda za HTTP/1.1, HTTP/2 in HTTP/3), `hio_compress` (usklajevanje `Accept-Encoding` iz RFC 9110, pogodba za kodiranje in dekodiranje brez `dyn` ter implementacije Zstandard/Brotli/gzip), `hio_h2` (HPACK, kodiranje in dekodiranje okvirjev iz RFC 9113 ter enojedrski generacijski prag za razširjanje) in `hio_http1` (preiskovanje kontrolnih bajtov z SIMD, tabela tokenov iz RFC 9110, razčlenjevanje vrstic polj, predpreno okno ter dekodiranje razdeljenih vsebin).
7. Aplikacijska plast: `hio_srv` (strežniki za HTTP/1.1, HTTP/2 in HTTP/3), `hio_srv_mw` (splošna HTTP-vmesna programska oprema: zaupanja vredni IP-ji odjemalcev, CORS, omejitve velikosti zahtevkovnega telesa in časa izvedbe zahtevka), `hio_restart` (brezprekinjen prevzem poslušanja in razvrščanje z eBPF), `hio_quic` (prenos QUIC), `hio_quic_dcid` (zasnova ciljnega ID-ja povezave QUIC, ki jo skupno uporabljata uporabniška programska zagonjalna plast in usmerjanje ob ponovnem zagonu z eBPF), `hio_h3` (HTTP/3 in QPACK), `hio_cert` (dinamični predpomnilnik certifikatov na enem jedru) in `hio_cert_trait` (pogodba za nalaganje certifikatov).

8. Vmesniški sloj: `hio_macro` (proceduralni makroji brez odvisnosti, ki uporabljajo samo standardno knjižnico) in zgornji statično sestavljeni vmesnik `hio` (imeni paketa in knjižnice sta obe `hio`, notranje nastavitve in povezovalne oznake pa so skrite z `#[doc(hidden)]`).
9. Ocenjevalni komplet: `hio_bench` (primerjalne meritve zmogljivosti med različnimi izvajalnimi okolji) in `hio_bench_mem` (dokaz porabe pomnilnika nedejavnih povezav v izoliranih procesih).

Jedro RPC, izvlečnik piškotkov naprav in preverjalnih kod ter generator kode brez makrov so ločeni v samostojnem repozitoriju [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); brskalniško delovno okolje je v `@i18n.site/icode`. Pri gradnji obeh repozitorijev iz izvorne kode je treba `hix` izvesti v sosednji imenik tega repozitorija (`../hix`); če se uporabljajo le objavljene crate, je odvisnost od tega delovnega okolja le po različici in izvorne kode ni treba izvajati.

## Uporaba in vmesniki

Razčlenitev nalog in razvoj arhitekture glejte v [issue](https://atomgit.com/anydb/hio/tree/main/issue). Ime paketa fasade je `hio`, ime knjižnice pa `hio`.

Vmesnik privzeto omogoči `macro`, `epoll` in `uring`; spodnji enojedrski primer zahteva vklop funkcionalnosti `req` (ki implicitno vključuje `tcp`, `dns`, `tls`, `fs` ter celotno stiskanje z `zstd`/`br`/`gzip`), večjedrski primer pa zahteva vklop `tcp`.

Ko sta omogočena `srv` ali `req`, vmesnik privzeto zaporedoma uporablja tri algoritme stiskanja; za ohranitev le enega algoritma so na voljo rezki `compress-zstd`, `compress-br` ali `compress-gzip`, za samo usklajevanje in pogodbo (brez povezovanja katerega koli kodeka) pa `compress`.

Vmesnik poleg tega javno ponuja splošno tabelo rež `hio::slab`, slovnična pravila in kodiranje/dekodiranje za linearno obliko `hio::http`, pogodbo za kodiranje vsebin `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` in nastavitve posameznih algoritmov) ter deterministično testno zaledje `hio::mock`. Implementacije protokolov in teste je mogoče neposredno ponovno uporabiti, ne da bi se neposredno povezovali z nižjimi paketi.

Primer minimalističnega izvajanja na enem jedru:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Ustvari odjemalca in sproži HTTPS-zahtevo, prebere celotno telo odgovora
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Priročni vmesniki

Fasada `hio::tcp` je pridobila nove priročne funkcije, ki temeljijo na trenutnem jedru in s tem odpravijo ročno ustvarjanje `NetCore`:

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

- `listen` / `listen_reused`: veže poslušalni naslov na trenutnem tekaškem jedru; drugi omogoča ponovno uporabo naslova.
- `connect`: vzpostavi povezavo na številski naslov.
- `connect_host` (zahteva funkcionalnost `dns`): neposredna povezava z IP-jem v obliki literalne vrednosti; domene se razrešujejo izmenično kot A/AAAA, za vsak naslov pa se izvede časovno razmaknjeno hitrostno testiranje. Neveljavni ali nedosegljivi naslovi povzročijo le droben del izgube enega RTT-ja.
- `hio::current_resolver` / `hio::try_current_resolver`: pridobitev razreševalnika, ki je trenutno vezan na jedro in tekočo nit.

Priročni vmesniki za medpomnilnike in datoteke:

- `hio::buf::ReadRentExt::append(buf)`: neposredno prebere v preostalo kapaciteto `Vec` in podaljša dolžino; kadar je preostala kapaciteta enaka nič, vrne `Ok(0)` brez vmesne alokacije.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: zapisovanje na določeno mesto zdaj upošteva skupnega prejemnika; ozadje odda na eksplicitni premik, tako da lahko več zapisov na neskladne intervale hkrati poteka.

Primer simetričnega poslušanja na več jedrih (brez stroškov medjedrnih čakalnih vrst):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Veži in ponovno uporabi naslov poslušanja
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Sprejemanje podatkov v upravljanem oknu in njihovo nato povratno zapisovanje (`write` samodejno prilagodi nič-kopiranje glede na velikost podatkovnega tovor)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
