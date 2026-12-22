# hio

Platforma, katrā kodolā vienvītols, ar zemu atmiņas lietojumu asinhronā izpildes vidē, izstrādāta tieši uzglabāšanas dzinējiem un daudzceļa tīkla pārsūtīšanai.

Katrs izpildes kodols neatkarīgi darbojas ar sava notikumu cikla un atmiņas krātuves, karajos ceļos novēršot atomāras darbības un bloķēšanas konkurensi, un pēc lielas paralēlības plūsmas mazināšanās automātiski atgriež brīvo fizisko atmiņu operētājsistēmā.

## Veiktspējas novērtējums

Natīvi kompilēts 11 reālās ierīcēs, salīdzinot ar `tokio`, `smol`, `compio`, `monoio` un dažādu kanālu, rindu un bajtu bufera bibliotēku uz tā paša ierīces, aptverot Linux (x86_64, aarch64), macOS un Windows, kopā 103 salīdzināmajos scenārijos. Ģeometriskais vidējais paātrinājums visos scenārijos ir ×1.4 (lielāks par 1 nozīmē, ka hio ir ātrāks):

| Platforma | Mašīnu skaits | Ģeometriskais vidējais paātrinājums |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Sinhronizācijas primitīvi (×6.6), domēna vārdu rezolvēšana (×4.4), taimeri (×3.8), signāli (×3) un uzdevumu atvasināšana (×2.6) ir vadībā; kanāli, tīkls un pieprasījumu klients ir sasnieguši etalona līmeni (×1), tikai slota tabula (×0.7) joprojām atpaliek. Uzlabojumu ieraksti atrodami [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Klasifikācijas kopsavilkums, salīdzinājums pēc scenārijiem un detalizācija pēc mehānisma — skatiet [vērtēšanas atskaiti](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Galvenās īpašības

- Vienkodola vadīšana: 56 baitu nobīdes skaitītāja uzdevumu virsraksts, 2 KB fiksētais gatavības aploks ar invasīvo pārpildes sietu sarakstu, 4 KB bitu kartes hierarhiskais laika riņķis, vienkodola pastāvīgā atmiņa mazāka par 64 KB, karajā ceļā nulle atomāru instrukciju.
- Fizisko lapu elastīga atgūšana: 4 KB mikrolapu divslāņu bitu vektoru slota tabula un nulles diskriminanta `PagedGenSlab` kopā ar monoto paaudžu apakšējo robežu, kas novērš kļūdainus trāpījumus, un piecu līmeņu lapu izlīdzinājuma buferu baseins, kas automātiski atgriež fizisko atmiņu atbilstoši slīdošajam ūdens līmenim. Kopā ar `hio_tcp` moduli `idle` 20 000 neaktivitātes TCP savienojumu gadījumā Linux katram savienojumam kaudzē tiek patērēti tikai 15 baiti (kopā 311.2 KiB kaudzes atmiņas; sīkāk skatiet [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) un [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Natīvi visplatformu vadītāji: Linux modernā kodolā (5.1+) noklusējuma režīmā izmanto `io_uring` un saglabā kodola offloadingu, vecākā kodolā vai ierobežotā konteinerā automātiski pāriet uz `epoll`; var norādīt ar `RuntimeBuilder::backend` / `Backend` vai `HIO_LINUX_BACKEND` un izmeklēt faktisko aizmuguri ar `Runtime::backend()`; macOS pielāgo lielo/mazo kodolu servisa līmeņiem un notikumu bajtu norādēm; Windows apvieno nulles bajtu dzīvības pārbaudi un bezteadu ievadizvades gredzenus. Katra platforma ir neatkarīgi iepakota un izolēti kompilēta.
- Platformas adaptīva optimizācija: būvēšanas laikā detektē zemas jaudas režīmu, cgroup CPU kvotu un NUMA lokālos mezglus, automātiski pāriet uz pārtraukumu gaidīšanu, izvairās no kodola pollēšanas teadiem un piešķir gredzenveida rindas lokālajā mezglā; bloķējošās teadi tiek samazinātas atbilstoši platformai (macOS fona servisa līmenis, Windows EcoQoS, Linux ierobežots līdz enerģijas efektivitātes kodolu kopai), var pārrakstīt ar `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- Spēju ortogonāli šķēlumi: tīkla pamats, straumēšanas pārraide, datagrammas, lokālo domēnu ligzdas, failu lasīšana un rakstīšana, domēna vārdu rezolvēšana, šifrēta pārraide, satura saspiešana un hiperteksta pieprasījumi ir savstarpēji atsaistīti; funkcijas iespēlo pēc vajadzības, un neaktivizētiem moduļiem nav kompilācijas izmaksu.
- Tīra īpašuma nomāta: visa steka balstīta uz īpašuma nomātas un pārvaldīta loga nulles kopijas modeli, šifrētās straumes izmanto bez dubultbufera vietas šifrēšanu-dekodēšanu ar kodola novietošanas atbalstu, pieprasījumu dzinējs izmanto iebūvētas vietas atslēgas un vārda platumu vektoru skenēšanu.

## Hierarhiskā pakas struktūra

Darbvirzkne ir sadalīta slāņos pēc atkarību virziena: līgumi, pamatne, POSIX pamata, backendi, izpildes plānošana, domēni un protokoli, lietojumprogrammas, fasāde, kā arī starp-izpildes režīmu izvērtēšanas suite. Katrs slānis atkarīgs tikai no apakšējiem; biedri var publicēt neatkarīgi.

1. Līguma slānis: `hio_trait` (bufera sadalīšanas protokols, aparatūras topoloģija, starpkodolu pamodināšana un ortogonāli vadītāja atribūti).
2. Pamatnes slānis: `hio_slab` (invazīvi saistītie saraksti un mikro lapas slotu tabulas), `hio_buf` (raw pointeru sadalīšana, neatomāru slice buferi, piecu līmeņu atmiņas bāzes un vispārīgu plūsmu kombinatori), `hio_queue` (starpprocesu bezslēžu kopīgo atmiņu gredzeni, sekvences slēdzu slotu tabulas un adrešu gaidīšanas sinhronizācija).
3. POSIX pamatnes līmenis: `hio_posix` (POSIX enkapsulācija, ko kopīgi izmanto Linux un macOS aizmugures), `hio_linux_sys` (sistēmas primitīvas, ko kopīgi izmanto divi Linux notikumu cikli), `hio_fsblock` (blokojošs failu dzinējs, kas ģenerē failu vadītāja pārsūtīšanu ar `fs_driver_impl!`), `hio_reactor` (gatavības dzinējs, ko kopīgi izmanto divi POSIX notikumu cikli, ģenerējot ligzdu vadītāja pārsūtīšanu ar `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` un `uds_driver_impl!`).
4. Aizmugures līmenis: `hio_uring` (bez enkapsulācijas tiešs savienojums ar `io_uring` apli, daudzkāršā gaidītāja kopīgs `multishot` stāvokļu automāts), `hio_linux` (`io_uring` un `epoll` automātiska pielāgošana), `hio_epoll`, `hio_mac`, `hio_win`, tīri atmiņā deterministiska haosa testēšanas aizmugure `hio_mock` un bez OS aizmugure `hio_bare`. `hio_epoll` un `hio_mac` ligzdu un failu vadītāji ģenerēti pamatnes līmeņa makros, saglabājot tikai notikumu ciklu, publiskas rokas un platformas sistēmas izsaukumus.
5. Shēdulas slānis: `hio_exec` (vienkodola notikumu cikls un slāgas starta bloķējošā bāze), `hio_sync` (steka inline nulles kaudzes piešķīruma sinhronizācijas primīvi), `hio_mesh` (pēc pieprasījuma slāgas piešķirts starpkodolu kanālu režģis), `hio_chan` (bloķējoši un asinhroni bezslēžu kanāli).
6. Domēnu un protokolu slāņi: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` un `hio_req`, kā arī klientam un serverim kopīgais `hio_http_base` (HTTP/1.1, HTTP/2 un HTTP/3 kopīgā lauku gramatika, Hūfmana un prefiksa veselo skaitļu kodējums), `hio_compress` (RFC 9110 `Accept-Encoding` saskaņošana, nulles `dyn` kodēšanas un dekodēšanas līgums un Zstandard/Brotli/gzip realizācijas), `hio_h2` (HPACK, RFC 9113 kadru kodēšana un dekodēšana, kā arī viena kodola paaudžu apraides vārsts) un `hio_http1` (SIMD kontrolbaitu skenēšana, RFC 9110 tokenu tabula, lauku un rindu sadalīšana, priekšlasīšanas logs un chunked dekodēšana).
7. Lietojumslānis: `hio_srv` (HTTP/1.1, HTTP/2 un HTTP/3 serveris), `hio_srv_mw` (universāls HTTP starpviela: uzticamu klientu IP, CORS, pieprasījuma ķermeņa lieluma ierobežojums un pieprasījuma izpildes ilgums), `hio_restart` (pārraudzības nodošana bez pārtraukumiem un eBPF plūsmas sadale), `hio_quic` (QUIC pārraide), `hio_quic_dcid` (QUIC mērķa savienojuma ID izkārtojums, ko kopīgi izmanto lietotāja režīma steks un eBPF restartēšanas maršrutēšana), `hio_h3` (HTTP/3 un QPACK), `hio_cert` (viena kodola dinamiska sertifikātu kešatmiņa) un `hio_cert_trait` (sertifikātu ielādes līgums).

8. Fasādes slānis: `hio_macro` (procesa makros, kas izmanto tikai standarta bibliotēku, bez atkarībām) un augšējā statiskā sapūšanas fasāde `hio` (pakas nosaukums un bibliotēkas nosaukums ir `hio`; iekšējie optimizācijas un pieslēguma simboli slēgti ar `#[doc(hidden)]`).
9. Izvērtēšanas komplekts: `hio_bench` (krātpalaikmeta veiktspējas kritēriji) un `hio_bench_mem` (izolēta procesa brīvo savienojumu atmiņas pierādījums).

RPC kodols, ierīču sīkdatņu un verifikācijas kodu ekstraktors, kā arī nulles makro koda ģenerators ir pārcelti uz neatkarīgo repozitoriju [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); pārlūkprogrammas izpildlaiks atrodas `@i18n.site/icode`. Vienlaikus kompilējot abus repozitorijus no pirmkoda, `hix` jāizvelk šī repozitorija kaimiņa direktorijā (`../hix`); ja tiek izmantots tikai publiskots crate, šo izpildlaiku norāda kā versijas atkarību, un pirmkoda izzināšana nav nepieciešama.

## Lietošana un saskarne

Informāciju par uzdevumu sadalīšanu un arhitektūras attīstību skatiet [issue](https://atomgit.com/anydb/hio/tree/main/issue). Fasādes pakotnes nosaukums ir `hio`, bet bibliotēkas nosaukums ir `hio`.

Vārti pēc noklusējuma iespējo `macro`, `epoll` un `uring`; zemāk esošajiem viena kodola piemēriem jāiespējo funkcija `req` (tā netieši iekļauj `tcp`, `dns`, `tls`, `fs` un pilnu `zstd`/`br`/`gzip` saspiešanu), bet daudzkodolu piemēriem jāiespējo `tcp`.

Iespējojot `srv` vai `req`, vārti pēc noklusējuma secīgi izmanto trīs saspiešanas algoritmus; ja jāatstāj tikai viens algoritms, var izmantot šķēlumu `compress-zstd`, `compress-br` vai `compress-gzip`. Ja vajadzīga tikai saskaņošana un līgums (nepievienojot nevienu kodēšanas/dekodēšanas moduli), izmantojiet `compress`.

Vārti papildus atklāj `hio::slab` universālo slota tabulu, `hio::http` lineāro formātu gramatiku un kodēšanu/dekodēšanu, `hio::compress` satura kodēšanas līgumu (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` un katra algoritma konfigurāciju), kā arī `hio::mock` deterministisko testēšanas aizmuguri. Protokolu realizācijas un testus var tieši lietot, neveidojot tiešu saiti ar apakšējiem pakotnēm.

Minimāla vienkodola izpildes piemērs:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Izveidot klientu un uzsākt HTTPS pieprasījumu, lasīt pilnu atbildes korpusu
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Ērtie interfeisi

`hio::tcp` fasādē pievienoti ērti funkciju, kas balstās uz pašlaik aktīvo kodolu, izvairoties no manuāla `NetCore` izveidošanas:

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

- `listen` / `listen_reused`: saista klausīšanās adresi pašlaik aktīvajā izpildes kodolā, otra ļauj atkārtoti izmantot adresi.
- `connect`: izveido savienojumu ar skaitlisko adresi.
- `connect_host` (vajag `dns` funkcionalitāti): IP literālu tiešsavienojums; domēnu nosaukumi rezolē A/AAAA pārmaiņā, un katram adresei atšķirīgā laika posmā notiek sacensība — slikta ģimene vai mirusi adrese zaudē tikai daļu no viena RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: iegūst aktuālā durvja vītnes lokālo rezolētāju.

Bufera un faila puses ērtie interfeisi:

- `hio::buf::ReadRentExt::append(buf)`: tieši lasa `Vec` atlikušajā kapacitātē un paplašina garumu, atgriež `Ok(0)`, ja brīvā kapacitāte ir nulle, bez starpnešu piešķiršanas.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: rakstīšana ar norādītu pozīciju mainīta uz kopīgo saņēmēju, backend nodod ar eksplicītu nobīdi, vairāku nepārklājošos intervālu rakstīšana var notikt vienlaikus.

Daudzkodolu simetriskās klausīšanās piemērs (nulle starpkodolu rindas izmaksu):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Saistīt un atkārtoti izmantot klausīšanās adresi
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Pārtopu loga saņemšana, tad atgriešana kā ir (`write` pielāgojas nulles kopējam pēc ielādes izmēra)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
