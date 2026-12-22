# hio

Alustariippumaton, ydintä kohti yksisäikeinen ja vähän muistia käyttävä asynkroninen ajonaikainen ympäristö, joka on suunniteltu tallennusmoottoreita ja monireittistä verkkosiirtoa varten.

Jokainen suoritusydin ajaa itsenäisesti omaa tapahtumasilmukkaansa ja käyttää omaa muistivarantoaan; kuumilta poluilta on poistettu atomiset operaatiot ja lukkokilpailu, ja suuren rinnakkaisuuden ruuhkan laannuttua käyttämätön fyysinen muisti palautetaan automaattisesti käyttöjärjestelmälle.

## Suorituskyvyn arviointi

11 todellisella laitteella tehty natiivikompilointi, vertailtu samalla laitteella `tokio`:n, `smol`:n, `compio`:n, `monoio`:n sekä erilaisten kanavakirjastojen, jonokirjastojen ja tavukuskenttakirjastojen kanssa, kattava Linuxin (x86_64, aarch64), macOSin ja Windowsin, yhteensä 103 vertailtavaa skenaariota. Kaikkien skenaarioiden geometrinen keskiarvo on ×1.4 (yli 1 tarkoittaa, että hio on nopeampi):

| Alusta | Laitteiden määrä | Geometrinen keskimääräinen kiihtyvyys |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Synkronisointiprimitiivit (×6.6), domainin ratkaisu (×4.4), ajastimet (×3.8), signaalit (×3) ja tehtävien generointi (×2.6) johtavat; kanavat, verkko ja pyyntöasiakasohjelmat ovat saavuttaneet perustason (×1), ainoana jäljellä olevana jäi slot-taulukko (×0.7). Parannuskohteet on dokumentoitu [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Luokittu yhteenveto, skenaarioittainen vertailu ja konekohtainen erittely löytyvät [vertailuraportista](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Keskeiset ominaisuudet

- Yksiydinvuorottelu: 56 tavun siirretty laskuri-tehtävän otsake, 2 KB:n kiinteä valmiusrengas invasiivisen ylivuoto-linkitetyn listan kera, 4 KB:n bittikartan tasoitettu aikaratas. Yksiydinen pysyvästi varattu muisti on alle 64 KB, ja kuumapolussa ei atomisia komentoja.
- Fyysisten sivujen elastinen takaisinotto: 4 KB mikrosivujen kaksikerroksinen bittikartta-slot-taulukko yhdessä nolladiskriminaatiopohjaisen `PagedGenSlab`in kanssa ehkäisee vääriä osumia monotonisesti nousevalla sukupolvaleikkauksella; viiden tason sivuvälinen bufferipooli palauttaa fyysistä muistia automaattisesti liukuvien vesikohtien mukaan; yhdessä `hio_tcp`:n `idle`-moduulin kanssa Linux-ajojärjestelmässä 20 000 käyttämätöntä TCP-yhteyttä kohdalla kunkin yhteyden pino-ottama on vain 15 bytesia (311,2 KiB kokonaispino, ks. [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) ja [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Natiivit kaikkien alustojen backendit: Linux käyttää modernissa ydinohjelmassa (5.1+) oletuksena `io_uring`-backendiä ydinoffloadilla ja palautuu automaattisesti `epoll`-backendiin vanhemmilla ydinohjelmilla tai rajoitetuissa konteissa. Backendia voi määrittää kohtalla `RuntimeBuilder::backend` / `Backend` tai ympäristömuuttujalla `HIO_LINUX_BACKEND`, ja käytössä olevan backendin voi tarkistaa komennolla `Runtime::backend()`. macOS:lle mukautetaan big/little-ydinten palvelutasot ja tapahtumien byteviitteet; Windowsissa yhdistetään nollabytinen elvytystarkistus ja lankattomat I/O-renkaat. Jokainen alusta paketoituu ja käännetään erikseen eristettynä.
- Alustan mukautuva optimointi: Käännöksen aikana tunnistetaan alhainen teho, cgroup-CPU-kvootat ja NUMA-paikkaiset solmut; ohjelma siirtyy automaattisesti keskeytysodotukseen, välttää ydinohjelman pyöräytyslankat ja allokoi renkaajonoja paikalliselle solmulle. Blokaavat lankat alennetaan alustakohtaisesti (macOS: taustapalvelutaso, Windows: EcoQoS, Linux: rajoitus energiatehokkaiden ydinten joukkoon), ja niitä voi ohittaa muuttujilla `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA` ja `HIO_NO_NUMA_LOCAL`.
- Kykyjen ortogonaalijako: verkkoperusta, virtaussiirto, datagrammat, paikalliset domain-pistorasiat, tiedostojen luku ja kirjoitus, domainin ratkaisu, salattu siirto, sisällön pakkaaminen ja hypertext-pyyntöt on eristetty toisistaan; ominaisuudet käynnistettävissä tarpeen mukaan, käyttämättömät moduulit eivät lisää käännyskuormaa.
- Puhdas omistusoikeuksien lainaus: koko pino perustuu omistusoikeuksien lainaukseen ja hallittujen ikkunoiden nollakopiointimalliin; salatut virrat käyttävät ilman kaksoispuskurointia paikallaan tapahtuvaa salausta ja salauksen purkua sekä tukevat ytimen offloadia, ja pyyntömoottori käyttää upotettuja sivustoavaimia ja sanan levyistä vektoriskannausta.

## Kerroksittainen pakettirakenne

Työtila on tasoteltu riippuvuuksien suunnan mukaisesti: sopimukset, alusta, POSIX-perusteet, taustapalvelut, ajoitus, toimialueet ja protokollat, sovellukset sekä rajapinnat. Lisäksi on ajonaikojen yli kulkeneva arviointipaketti. Jokainen taso riippuu vain sitä alemmista tasoista, ja jäsenet voidaan julkaista itsenäisesti.

1. Sopimuskerros: `hio_trait` (puskurin hajottamisprotokolla, laitetopologia, ydinten välinen herättäminen ja ortogonaaliset backend-ominaisuudet).
2. Peruskerros: `hio_slab` (invasiiviset linkitetyt listat ja mikrosivujen slotitaulukot), `hio_buf` (raakojen osoittimien hajottaminen, ei-atomiset leikkauspuskurit, viisitasoiset muistipoolit ja yleiset virtauskombinaattorit), `hio_queue` (prosessien välisten lukuvapaat jaetut muistirenkaat, sekvenssiliten slotitaulukot ja osoitteen odotussynkronointi).
3. POSIX-pohjakerros: `hio_posix` (POSIX-käyttöliittymä, jota Linux- ja macOS-takaajat jakavat), `hio_linux_sys` (järjestelmäprimitiivit, joita molemmat Linux-tapahtelukierrokset jakavat), `hio_fsblock` (lokaava tiedostomoottori, tiedostokuljettimen siirto generoidaan `fs_driver_impl!`:llä), `hio_reactor` (valmiusmoottori, jota molemmat POSIX-tapahtelukierrokset jakavat; sokitkuljettimen siirto generoidaan `tcp_driver_impl!`:llä, `udp_driver_impl!`:llä, `net_driver_impl!`:llä ja `uds_driver_impl!`:llä).
4. Takakerros: `hio_uring` (nollakäyttöliittymä suoraan `io_uring`-renkoon, monikuula odottimet jakavat `multishot`-tilakoneen), `hio_linux` (`io_uring` ja `epoll` automaattinen sopeutuminen), `hio_epoll`, `hio_mac`, `hio_win`, puhtaasti muistinen deterministinen kaostestaus-takana `hio_mock` ja paljaslaite-takana `hio_bare`. `hio_epoll`:n ja `hio_mac`:n sokit- ja tiedostokuljetin generoidaan pohjakerroksen makroilla; vain tapahtelukierros, julkiset kädensijat ja alustan järjestelmäkuulutetut säilytetään.
5. Ajastuskerros: `hio_exec` (ydinkohtainen tapahtuskierros ja hitaasti käynnistyvä blokaava pooli), `hio_sync` (pinossa inloitut nollajako-synkronointialkeet), `hio_mesh` (tarvittaessa hitaasti allokoitu ydinten välinen kanavaverkko), `hio_chan` (blokaavat ja asynkroniset lukuvapaat kanavat).
6. Alue- ja protokollakerros: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` ja `hio_req` sekä asiakas- ja palvelinmoduuleille yhteinen `hio_http_base` (HTTP/1.1-, HTTP/2- ja HTTP/3-yhteinen kenttien kielioppi, Huffman ja etupituusluku), `hio_compress` (RFC 9110 `Accept-Encoding`-neuvottelu, nolladyn-koodaus-dekoodaussopimus ja Zstandard/Brotli/gzip-toteutukset), `hio_h2` (HPACK, RFC 9113 -kehyksen koodaus-dekoodaus ja yksiydin sukupolvi-broadcast-ovi) ja `hio_http1` (SIMD-kontrollibytin skannaus, RFC 9110 token-taulukko, kenttirivin pilkkominen, esilukuviljasy ja chunked-dekoodaus).
7. Sovelluskerros: `hio_srv` (HTTP/1.1-, HTTP/2- ja HTTP/3-palvelimet), `hio_srv_mw` (yleiset HTTP-välilisäosat: luotettava asiakas-IP, CORS, pyynnön datan koon rajaaminen ja pyyntöajan mittaus), `hio_restart` (keskeytystön kuuntelualoitusluovutus ja eBPF-liikennejako), `hio_quic` (QUIC-siirto), `hio_quic_dcid` (QUIC-kohdeyhteydenttunnisteen asettelu, jaettu käyttötason pinojen ja eBPF-uudelleenkäynnistyksen reitityksen välillä), `hio_h3` (HTTP/3 ja QPACK), `hio_cert` (yksiydin dynaaminen varmentevälimuisti) ja `hio_cert_trait` (varmentekuormitussopimus).

8. Rajapintataso: `hio_macro` (puhtaasti standardikirjastoon perustuvat riippumattomat proseduraaliset makrot) sekä ylimmän tason staattisesti koottu rajapinta `hio` (sekä paketin että kirjaston nimi on `hio`; sisäiset optimoinnit ja kytkentäsymbolit on piilotettu merkinnällä `#[doc(hidden)]`).
9. Arviointiarkku: `hio_bench` (runtimeen yli ulottuva suorituskykybenchmark) ja `hio_bench_mem` (eristetyssä prosessissa vapaana olevien yhteyksien muistinkäyttöä osoittava benchmark).

RPC-ydin, laitteen Cookie ja CAPTCHA-tunnisteiden tunnistin on siirretty erilliseen varastoon [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); selaimen suoritusympäristö sijaitsee osoitteessa `@i18n.site/icode`. Käännettäessä molempia varastoja lähdekoodista `hix` on haettava tämän varaston viereiseen hakemistoon (`../hix`); käytettäessä vain julkistettuja crate-paketteja, riippuvuus tämän suoritusympäristön versioon määritellään versioriippuvuutena ja lähdekoodin haku ei ole tarpeen.

## Käyttö ja rajapinnat

Tehtävien jakamisesta ja arkiitehtuurin kehityksestä voit lukea [issue](https://atomgit.com/anydb/hio/tree/main/issue). Fasadi-paketin pakettinimi on `hio` ja kirjaston nimi on `hio`.

Façadi ottaa oletuksena käyttöön `macro`, `epoll` ja `uring`; alla oleva yksiytinen esimerkki edellyttää `req`-ominaisuutta (mykistyy mukana `tcp`, `dns`, `tls`, `fs` ja täydellinen `zstd`/`br`/`gzip`-pakkaaminen), moniytinen esimerkki edellyttää `tcp`-ominaisuutta.

Kun `srv` tai `req` on käytössä, façade käyttää oletuksena kolmen algoritmin pakkauksen sarjaketjua; pelkästään yhden algoritmin käyttäminen onnistuu valitsemalla `compress-zstd`, `compress-br` tai `compress-gzip`-leikkaus, ja jos vain neuvottelu ja sopimus vaaditaan (mikään koodaus/dekoodausmoduuli ei linkity), valitaan `compress`.

Façadi julkaisee lisäksi yleisen `hio::slab`-slot-taulukon, `hio::http`-linjamuodon kieliopin ja koodauksen, `hio::compress`-sisällön koodaussopimuksen (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` ja kunkin algoritmin asetukset) sekä `hio::mock`-deterministisen testitaustan; protokollatoteutukset ja testit on suoraan hyödynnettävissä ilman alhaisempien pakettien suoraa riippuvuutta.

Minimaalinen yksiytiminen suoritusesimerkki:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Luo asiakas ja lähetä HTTPS-pyyntö, lue koko vastausruuma
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Kätevät rajapinnat

`hio::tcp`-fasadiin on lisätty nykyistä ydintä hyödyntäviä apufunktioita, joten `NetCore`-instanssia ei tarvitse luoda manuaalisesti:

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

- `listen` / `listen_reused`: sitovat kuunteluosoitteen nykyisen suoritusympäristön ytimeen; jälkimmäinen ottaa käyttöön osoitteen uudelleenkäytön.
- `connect`: yhdistää numeeriseen osoitteeseen.
- `connect_host` (edellyttää `dns`-ominaisuuden): muodostaa yhteyden suoraan IP-osoitteesta kirjallisena merkkijonona. Verkkotunnuksesta haetaan vuorottelevasti A- ja AAAA-tietueita, ja kaikille osoitteille käynnistetään ajoitetut kilpailuyhteydet. Epäonnistuneet tai toimimattomat osoitteet aiheuttavat vain pienen osan yhdestä RTT:stä.
- `hio::current_resolver` / `hio::try_current_resolver`: palauttaa nykyisen ytimen säiekohtaisen nimitulkitsijan.

Kätevät rajapinnat puskureille ja tiedostoille:

- `hio::buf::ReadRentExt::append(buf)`: lukee suoraan `Vec`:n jäljellä olevaan kapasiteettiin ja kasvattaa sen pituutta. Jos vapaata kapasiteettia ei ole, palauttaa `Ok(0)` tekemättä väliaikaisia muistivarauksia.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: sijaintiin kohdistuva kirjoitus on muutettu käyttämään jaettua vastaanotinta, taustajärjestelmä lähettää sen eksplisiittisen siirtymän mukaisesti, ja useat toisistaan erillisille väleille kohdistuvat kirjoitukset voivat olla samanaikaisesti vireillä.

Esimerkki moniytimisestä symmetrisestä kuuntelusta (ei ydinten välisten jonojen aiheuttamaa lisäkuormaa):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Sidota ja uudelleenkäytä kuunteluosoitetta
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Isännöity ikkuna vastaanottaa tiedot ja kirjoittaa ne alkuperäisessä muodossa takaisin (`write` mukautuu automaattisesti nollakopiointiin kuorman koon mukaan)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
