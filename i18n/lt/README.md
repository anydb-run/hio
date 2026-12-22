# hio

Visapatformis, kiekvienai šerdžiui priskirtas vienšluostis, mažos atminties asinchroninis vykdomasis laikas, sukurtas specialiai saugyklų varikliams ir daugiamarščiui tinklo duomenų perdavimui.

Kiekviena vykdymo šerdis nepriklausomai paleidžia savo privačius įvykių ciklą ir atminties rezervą; karštuose takuose atominės operacijos ir užrakstų konfliktai pašalinti, o didelio konkurencijos pikui nusėdus laisva fizinė atmintis automatiškai grąžinama operacinei sistemai.

## Darbo charakteristikų vertinimas

Natyvus kompiliavimas 11 realių įrenginių, palyginti tomis pačiomis mašinomis su `tokio`, `smol`, `compio`, `monoio` bei įvairiomis kanalo, eilės ir baitų buferio bibliotekomis, apimant Linux (x86_64, aarch64), macOS ir Windows – iš viso 103 palyginami scenarėjai. Geometrinis vidutinis greitėjimo koeficientas visuose scenarijuose – ×1.4 (didesnė už 1 reiškia, kad hio yra greičiau):

| Platforma | Įrenginių sk. | Geometrinis vid. pagreitimas |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Sinchronizacijos primityvai (×6,6), domenų vardų skaidymas (×4,4), laikmačiai (×3,8), signalai (×3) ir užduočių atkūrimas (×2,6) lyderiauja; kanalai, tinklas ir užklausų klientas pasiekė bazinį lygį (×1), tik lizdų lentelė (×0,7) vis dar atsilieka. Tobulinimai užregistruoti [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Klasifikacijos apibendrinimą, palyginimą pagal kiekvieną scenarijų ir išsamias komponentų ataskaitas žr. [vertinimo ataskaitoje](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Pagrindinės savybės

- Vieno branduolio valdymas: 56 baitų poslinkio skaičiavimo užduočių antraštė, 2 KB fiksuotas paruoštų žiedas su invazine perkrovių sąryšiuota sąraša, 4 KB hierarchinis bitų žemėlapio laiko ratas; vieno branduolio nuolatinė atmintis – mažiau nei 64 KB, karštajame kelyje – nulis atominių instrukcijų.
- Fizinių puslapių lankšus grąžinimas: 4 KB mikropuslapių dviejų lygių bitvektoriaus lizdų lentelė ir nulinio diskriminanto `PagedGenSlab` kartu su monotoniška kartų apatine riba, užkertančia kelią klaidingiems sutapimams; penkių lygių puslapių išlyginimo buferių baseinas pagal slenkantį vandens lygį automatiškai grąžina fizines atminties talpas. Kartu su `hio_tcp` `idle` moduliu, Linux sistemoje 20 000 neaktyvių TCP ryšių kiekvienam ryšiui krūvoje užima vos 15 baitų (iš viso 311,2 KiB krūvos atminties; išsamiau žr. [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) ir [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Natyvūs tarpplatforminiai vairuotojai: Linux naujuosiuose brandiniuose (5.1+) numatytai naudoja `io_uring` ir išlaiko brandinio perimtimą, senesniuose brandiniuose arba apribotuose konteineriuose automatiškai pereina prie `epoll`; galinį tašką galima nurodyti per `RuntimeBuilder::backend` / `Backend` arba `HIO_LINUX_BACKEND`, o faktinį galinį tašką – per `Runtime::backend()` užklausinti; macOS pritaikomas didelių ir mažųjų branduolių aptarnavimo lygiams bei įvykių baitų nurodymams; Windows sujungia nulinių baitų gyvumo patikrinimą ir be gsių įvesties/išvesties žiedus. Kiekviena platforma atskirai paketuojama izoliuotam kompiliavimui.
- Platformos adaptavimas ir derinimas: sukūrimo metu aptinkamas žemo energijos sąnaudų režimas, cgroup CPU kvota ir NUMA vietinis mazgas; automatiškai pereinama į trikčių laukimą, vengiama brandinio apžiūros gsys, o žiedinės eilutės priskiriamos vietiniame mazge; blokuojančiųjų gsys prioritetas pagal platformą žemėjamas (macOS – fono aptarnavimo lygis, Windows – EcoQoS, Linux – ribojama efektyvumo branduolių rinkinyje); galima perrašyti per `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- Gebėjimų ortogonalus suskaidymas: tinklo pagrindas, srautinis perdavimas, duomenų gramai, vietinių sričių soketai, failų skaitymas ir rašymas, domenų vardų skaidymas, šifruotas perdavimas, turinio suspaudimas ir hipertekstinės užklausos yra tarpusavyje atjungti; funkcijos įjungiamos tik pagal poreikį, o neįjungti moduliai nesukuria jokio kompiliavimo sąnaudų.
- Gryna savininkystės nuoma: visa grandinė grindžiama savininkystės nuoma ir tvarkomo langelio nulio kopijavimo modeliu; šifruoti srautai – dvigubo buferio nereikščiame vietoje atliekamas šifravimas ir atšifravimas su brandinio nuėmimo palaikymu; užklausų variklis – tiesinės svetainės raktai ir žodžio pločio vektorinis skenuojimas.

## Dėmenų pakuotės struktūra

Darbalaužis sluoksniuojamas pagal priklausomybių kryptį: kontraktai, pamata, POSIX pagrindas, galinės sistemos, tvarkymas, sritys ir protokoliai, programos, fasadai, be to – tarpasmenų vertinimo suite. Kiekvienas sluoksnis priklauso tik nuo žemesnio, o nariai gali būti skelbiami nepriklausomai.

1. Sutarties sluoksnis: `hio_trait` (buferių skaidymo protokolas, hardverio topologija, tarpbranduolių pabudimas ir ortogonalūs vairuotojo bruožai).
2. Pamatinis sluoksnis: `hio_slab` (įterptiniai sąrašai ir mikro puslapių angų lentelė), `hio_buf` (bruto rodyklių skaidymas, ne atominių skiedžių buferiai, penkių lygmenų atminties baseinai ir bendri srauto kombinatoriai), `hio_queue` (tarp procesų be blokavimo bendra atminties žiedas, seklingo blokavimo angų lentelė ir adreso laukimo sinchronizavimas).
3. POSIX pagrindo sluoksnis: `hio_posix` (POSIX apvalkalis, bendras Linux ir macOS galinėms), `hio_linux_sys` (sisteminių pirmininkų rinkinys, bendras abiem Linux įvykių ciklams), `hio_fsblock` (blokuojantis failų variklis, failų variklio perdavimą generuoja `fs_driver_impl!`), `hio_reactor` (pasiruošimo variklis, bendras abiem POSIX įvykių ciklams, lizdų variklio perdavimą generuoja `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` ir `uds_driver_impl!`).
4. Galinio sluoksnis: `hio_uring` (nulinis apvalkalis, tiesioginis `io_uring` žiedas, daugiapakopis laukiklis bendrina `multishot` būsenos mašiną), `hio_linux` (`io_uring` ir `epoll` automatinis adaptavimas), `hio_epoll`, `hio_mac`, `hio_win`, grynos atminties deterministinis chaoso testavimo galinis `hio_mock` ir žali metalo galinis `hio_bare`. `hio_epoll` ir `hio_mac` lizdų bei failų varikliai generuojami pagrindo sluoksnio makromis, išlieka tik įvykių ciklas, viešieji rankenys ir platformos sisteminiai kvietimai.
5. Planavimo sluoksnis: `hio_exec` (vieno branduolio įvykių ratas ir vėluojamai paleidžiamas blokuojančiųjų gsys baseinis), `hio_sync` (stakle įterptos be krūto skirstymo sinchronizavimo pirmykštys), `hio_mesh` (poreikiui vėluojamai priskiriamas tarpbranduolių kanalo tinklas), `hio_chan` (blokuojantys ir asinchroniniai be blokavimo kanalai).
6. Srities ir protokolų sluoksniai: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` ir `hio_req`, taip pat klientui ir serveriui bendras `hio_http_base` (bendros HTTP/1.1, HTTP/2 ir HTTP/3 laukų gramatikos, Huffmanio ir prefiksinio sveikojo skaičiaus kodavimas), `hio_compress` (RFC 9110 `Accept-Encoding` suderinimas, nulinio `dyn` kodavimo ir dekodavimo sutartis bei Zstandard/Brotli/gzip implementacijos), `hio_h2` (HPACK, RFC 9113 kadrų kodavimas ir dekodavimas bei vieno branduolio kartų transliacijos vartai) ir `hio_http1` (SIMD kontrolės baitų nuskaitymas, RFC 9110 žetonų lentelė, laukų eilučių skaidymas, išankstinio skaitymo langas ir chunked dekodavimas).
7. Taikomųjų programų sluoksnis: `hio_srv` (HTTP/1.1, HTTP/2 ir HTTP/3 serveris), `hio_srv_mw` (bendroji HTTP tarpinė programinė įranga: patikimo kliento IP, CORS, užklausos kūno dydžio apribojimas ir užklausos vykdymo trukmė), `hio_restart` (perdavimas be pertraukos klausantis ir eBPF srautų skirstymas), `hio_quic` (QUIC perdavimas), `hio_quic_dcid` (QUIC tikslo ryšio ID išdėstymas, bendrinamas su vartotojo režimo krūva ir eBPF pakartotinio maršrutizavimo), `hio_h3` (HTTP/3 ir QPACK), `hio_cert` (vieno branduolio dinaminė sertifikatų talpykla) ir `hio_cert_trait` (sertifikatų įkėlimo sutartis).

8. Fasadų sluoksnis: `hio_macro` (procesiniai makrai, remiantys vien standartinę biblioteką ir neturintys jokių priklausomybių) ir viršutinio lygio statinis surinkimo fasadas `hio` (paketo ir bibliotekos pavadinimas – `hio`, vidiniai derinimo ir jungiklių simboliai su `#[doc(hidden)]`).
9. Vertinimo rinkiniai: `hio_bench` (tarpruntime našumo etalonas) ir `hio_bench_mem` (izoliuoto proceso laisvų ryšių atminties įrodymas).

RPC branduolys, įrenginių slapukų ir patikros kodų išgavimo priemonė bei nulinio makro kodo generatorius perkelti į atskirą saugyklą [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); naršyklės vykdomoji aplinka yra `@i18n.site/icode`. Kartu kompiliuojant abi saugyklas iš šaltinio kodo, `hix` reikia išsitraukti į to paties katalogo aukštesnįjį (`../hix`); naudojant tik jau paskelbtas crate, šią vykdomąją aplinką priklausyti pagal versiją, šaltinio kodo išsitraukimo nereikia.

## Naudojimas ir sąsajos

Informacijos apie užduočių skaidymą ir architektūros evoliuciją rasite [issue](https://atomgit.com/anydb/hio/tree/main/issue). Fasado paketo pavadinimas yra `hio`, bibliotekos pavadinimas – `hio`.

Vartai pagal numatymą įjungia `macro`, `epoll` ir `uring`; toliau pateiktuose vieno branduolio pavyzdžiuose reikia įjungti `req` funkciją (ji neapibrėžtai įtraukia `tcp`, `dns`, `tls`, `fs` ir visą `zstd`/`br`/`gzip` suspaudimą), daugiabranduoliuose pavyzdžiuose reikia įjungti `tcp`.

Įjungus `srv` arba `req`, vartai pagal numatymą nuosekliai taiko trijų algoritmų suspaudimą; norint palikti tik vieną algoritmą, galima naudoti `compress-zstd`, `compress-br` arba `compress-gzip` skiltis, o kai reikalingas tik suderinimas ir sutartis (nesiejant jokių kodavimo ar dekodavimo modulių), naudokite `compress`.

Vartai taip pat atskleidžia bendrosios paskirties `hio::slab` lizdų lentelę, `hio::http` eilutės formato gramatiką ir kodavimą, `hio::compress` turinio kodavimo sutartį (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` ir kiekvieno algoritmo konfigūracijas) bei `hio::mock` deterministinių testų galinę dalį. Protokolų implementacijos ir testai juos gali tiesiogiai perimti, todėl nereikia tiesiogiai jungtis prie žemesnių paketų.

Minimalus vienos šerdies paleidimo pavyzdys:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Sukurti klientą ir inicijuoti HTTPS užklausą, perskaityti visą atsakymo turinį
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Patogūs interfeisai

`hio::tcp` fasade pridėtos dabartiniu branduoliu paremtos patogios funkcijos, todėl `NetCore` kurti rankiniu būdu nebereikia:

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

- `listen` / `listen_reused`: dabartinės vykdymo aplinkos branduolyje susieja klausymosi adresą; pastaroji funkcija įjungia adreso pakartotinį naudojimą.
- `connect`: prisijungia prie skaitmeninio adreso.
- `connect_host` (reikalauja `dns` savybės): IP literalams – tiesioginis prisijungimas; domeno vardai skaidomi A/AAAA pakaitotinai, kiekvienam adresui taikomas laipsniškas startas lenktynėse – bloga šeima ar negyvas adresas praranda tik vieno RTT smulkmeną.
- `hio::current_resolver` / `hio::try_current_resolver`: gauna dabartinio branduolio grielės vidinį resolverį.

Patogios sąsajos buferio ir failo pusėms:

- `hio::buf::ReadRentExt::append(buf)`: tiesiogiai skaito į likusią `Vec` talpą ir padidina jo ilgį; kai laisvos talpos nėra, grąžina `Ok(0)` ir neatlieka jokių tarpinių atminties paskirstymų.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: rašymas nurodytoje pozicijoje pakeistas taip, kad naudotų bendrinamą imtuvą; galinė dalis pateikia operaciją su aiškiai nurodytu poslinkiu, todėl keli rašymai į nepersidengiančius intervalus gali būti vykdomi tuo pačiu metu.

Daugelio šerdžių simetriškos klausos pavyzdys (nulis tarpšerdžių eilės kaštų):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Susieti ir pakartotinai naudoti klausymosi adresą
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Valdomas langas priima, tada atgal rašo nepakeistą (`write` pagal naudingosios apkrovos dydį pritaiko nulinio kopijavimo režimą)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
