# hio

Platvormideülene, iga tuuma kohta ühe lõimega ja väikese mälukasutusega asünkroonne käituskeskkond, mis on loodud spetsiaalselt salvestusmootorite ja mitmeteelise võrguandmeedastuse jaoks

Iga teostustuma töötab iseseisvalt oma sündmustsükli ja mälupulgiga; kuumadel teedel puuduvad aatomoperaatsioonid ja lukkude konkurents ning pärast kõrge paralleelkuse tipu möödaminekut tagastatakse vaba füüsiline mälu automaatselt operatsioonisüsteemile.

## Jõudluse hindamine

11 füüsilist seadet, natiivne kompileerimine; võrdlus samal masinal `tokio`, `smol`, `compio`, `monoio` ja erinevate kanalite, järjekordade ning baasbufferi teekondadega. Katte ulatus hõlmab Linuxit (x86_64, aarch64), macOS-i ja Windowsit, kokku 103 võrreldavat stsenaariumi. Kõigi stsenaariumite geomeetriline keskmine kiirendustegur on ×1.4 (suurem kui 1 tähendab, et hio on kiirem):

| Platvorm | Masinate arv | Geomeetriline keskmine kiirenemustegur |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Sünkroniseerimisprimitiivid (×6.6), domeeninime lahendamine (×4.4), taimerid (×3.8), signaalid (×3) ja ülesannete harustamine (×2.6) on eesotsas; kanalid, võrk ja päringukliendid on baasjoonele järele jõudnud (×1); ainult pesade tabel (×0.7) jääb endiselt maha. Paranduste kirjed on [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Klassifitseeritud kokkuvõte, stseenipõhine võrdlus ja üksikasjalikud tulemused iga komponendi kohta on toodud [hindamisaruanne](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Peaomadused

- Ühekärine ajastus: 56 baidi nihkeväärtusega loenduri ülesandepea, 2 KB fikseeritud valmisolekurõngas invasiivse ülevooluliistiga, 4 KB bitimaagiga hierarhiline ajaratas; ühekärine püsiv mälukasutus alla 64 KB, kuumal teel nulli atomiinstruktsiooni.
- Füüsiliste lehekülgede paindlik tagastamine: 4 KB mikrolehekülgede kahe taseme bitikaardiga pesade tabel koos null-diskriminaatoriga `PagedGenSlab` ja monotoonse põlvkonna alampiiriga vältimaks valeosutusi; viie tasemega leheküljejoonduse puhverpott tagastab füüsilist mälu automaatselt liikuva veetaseme järgi. Koos `hio_tcp` mooduliga `idle` hõivab igaüks 20 000 seisuolevast TCP-ühendusest Linuxis vaid 15 baiti heapis (kokku 311,2 KiB heapi mälu; vt [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) ja [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Natiivne kõigi platvormide draiver: Linux kasutab kaasaegsetes tuumades (5.1+) vaikimisi `io_uring`-i ning säilitab tuuma offloadi; vanades tuumades või piiratud konteinerites lülitub automaatselt `epoll`-ile. Tagust saab määrata `RuntimeBuilder::backend` / `Backend` või `HIO_LINUX_BACKEND` abil ning tegelikku tagust pärida `Runtime::backend()` kaudu; macOS kohandab jõudlus- ja energiatõhusustuumade teenuseastmed ning sündmuste baitihinde; Windows ühendab nullbaitide elukontrolli ja niideta sisend-väljundirõngad. Iga platvorm on eraldatud pakku ja kompileeritakse eraldi.
- Platvormile kohanduv optimeerimine: kompileerimisel tuvastatakse madala energiatarbega režiim, cgroupi CPU kvoot ja NUMA kohalik sõlm; lülitatakse automaatselt katkeootusele, vältitakse tuuma polling niidud ning jagatakse tsüklilisi jadasid kohalikus sõlmes; blokeerivad niidud langetatakse platvormi järgi (macOS taustteenuse aste, Windows EcoQoS, Linux piiratud energiatõhusate tuumade hulka), katmist võimaldavad `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA` ja `HIO_NO_NUMA_LOCAL`.
- Võimete ortogonaalne lõhestamine: võrgualus, voogedastus, andmepaketid, kohalikud domeenisoketid, failide lugemine ja kirjutamine, domeeninime lahendamine, krüpteeritud edastus, sisu tihendamine ja hüperteksti päringud on omavahel lahti sidutud; funktsioone saab vajaduse järgi aktiveerida ning kasutamata moodulid ei tekita kompilatsioonikulu.
- Puhas omanduslaenutus: terve stack toetub omanduslaenutamisele ja haldatud akna nullkopeerimise mudelile; krüpteeritud voogud kasutavad kahe puhvrita kohapealset krüpteerimist-dekrüpteerimist ja toetavad tuumalaaditust; päringumootor kasutab sisestatud saidivõtmeid ja sõnapikkuse vektoriskannet.

## Kihtiline pakkide struktuur

Tööruum on sõltuvussuuna järgi kihistatud: leping, alus, POSIX-i põhi, tagaosa, planeerimine, domeen ja protokollid, rakendus ning veebileht; lisaks on olemas kaarendiülene testimiskomplekt. Iga kiht sõltub ainult alumisest kihist ning liikmed saavad iseseisvalt avaldada.

1. Lepingukiht: `hio_trait` (puhvride dekompositsiooniprotokoll, riistvaratopoloogia, tuumadevaheline ärkamine ja ortogonaalsed draiveritraidud).
2. Baaskiht: `hio_slab` (sissetungiline ühendnimekiri ja mikrolehe kohatabel), `hio_buf` (paljase näidaja dekompositsioon, mitteatomaarne lõikepuhver, viieastmeline mälupool ja üldised voolukomponendid), `hio_queue` (protsessidevaheline lukuta jagatud mäluring, järjestusluku kohatabel ja aadressootmise sünkronisatsioon).
3. POSIX aluskiht: `hio_posix` (POSIX käitlus, mida jagavad Linuxi ja macOSi tagamised), `hio_linux_sys` (süsteemiprimitiivid, mida jagavad kaks Linuxi sündmuslööki), `hio_fsblock` (blokeeriv failimootor; failijuhiste suunamine tekib `fs_driver_impl!` kaudu), `hio_reactor` (valmisolekumootor, mida jagavad kaks POSIX sündmuslööki; pistikujuhiste suunamine tekib `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` ja `uds_driver_impl!` kaudu).
4. Tagamiskihid: `hio_uring` (null käitlus, otse ühendus `io_uring`tsükliga; mitme laskude ooteaja jagamiseks kasutatakse ühist `multishot` staatmasinat), `hio_linux` (automaatne kohandamine `io_uring`i ja `epoll`i vahel), `hio_epoll`, `hio_mac`, `hio_win`, puhtalt mälus toimiv deterministlik kaosekatsetamine `hio_mock` ja paljastatud tagamine `hio_bare`. `hio_epoll`i ja `hio_mac`i pistikud ja failijuhid on aluskihi makrosüsteemiga genereeritud, allesjäänud on ainult sündmuslöögi, avalikud käepidemed ja platvormisüsteemikõned.
5. Kuulutuskii: `hio_exec` (ühetuumaline sündmustsükl ja laisalt käivituv blokeerivate niitude pool), `hio_sync` (stackis sisseehitatud nullheapi sünkronisatsiooniprimitiivid), `hio_mesh` (vajadusel laisalt eraldatav tuumadevaheliste kanalite võrk), `hio_chan` (blokeerivad ja asünkroonsed lukutud kanalid).
6. Domeeni- ja protokollikihid: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` ja `hio_req`, samuti kliendi- ja serveripoolseks kasutamiseks ühine `hio_http_base` (HTTP/1.1, HTTP/2 ja HTTP/3 ühised väljagrammatikad, Huffman ja eesliitega täisarvud), `hio_compress` (RFC 9110 `Accept-Encoding` läbirääkimised, null `dyn`-i kodeerimis- ja dekodeerimisleping ning Zstandard/Brotli/gzip-i rakendused), `hio_h2` (HPACK, RFC 9113 kadrade kodeerimine ja dekodeerimine ning ühetuumaline põlvkondadevaheline levitamisvärav) ja `hio_http1` (SIMD-põhine juhtbittide skaneerimine, RFC 9110 tokenite tabel, väljade ridade lõhestamine, eelloakupiirkond ja chunked-dekodeerimine).
7. Rakenduskihid: `hio_srv` (HTTP/1.1, HTTP/2 ja HTTP/3 server), `hio_srv_mw` (üldine HTTP vahetarkvara: usaldusväärsete klientide IP, CORS, päringusisendi suuruse piirang ja päringu kestus), `hio_restart` (katkestusteta jälgimise üleandmine ja eBPF-põhine suunamine), `hio_quic` (QUIC transport), `hio_quic_dcid` (QUIC sihtühenduse ID paigutus, mida jagavad kasutajaruumi stekid ja eBPF taaskäivitussuunamine), `hio_h3` (HTTP/3 ja QPACK), `hio_cert` (ühetuumaline dünaamiline sertifikaatide vahemälu) ja `hio_cert_trait` (sertifikaatide laadimisleping).

8. Veebilehekiht: `hio_macro` (puhtalt standardraamatukogust sõltumatu protseduuriline makro) ning ülemise taseme staatiline kokkupanekuvärav `hio` (paketi- ja raamatukogunimeks on mõlemad `hio`; sisemised täpsustused ja ühendussümbolid on varjatud `#[doc(hidden)]` abil).
9. Hinnangukomplekt: `hio_bench` (runtime'i läbiv jõudluspõhine) ja `hio_bench_mem` (isoleeritud protsessi vaba ühenduste mälu tõend).

RPC-tuumik, seadme küpsiste ja kontrollkoodide ekstraheerija ning null-makro koodigeneraator on eraldatud eraldi reposse [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); brauseri käituskeskkond asub aadressil `@i18n.site/icode`. Kahe repositooriumi lähtekoodist ühisel koostamisel tuleb `hix` kloonida selle repositooriumi samale tasemele (`../hix`); kui kasutatakse ainult juba avaldatud crate'i, lisage käituskeskkond versioonisõltuvusena, lähtekoodi kloonimist ei ole vaja.

## Kasutamine ja liidesed

Ülesannete jaotus ja arhitektuuri areng – vaata [issue](https://atomgit.com/anydb/hio/tree/main/issue). Facaadi paketi nimi on `hio`, teeku nimi on `hio`.

Fassaadil on vaikimisi aktiveeritud `macro`, `epoll` ja `uring`; allolev ühetuumaline näide nõuab `req` funktsiooni aktiveerimist (see toob kaasa `tcp`, `dns`, `tls`, `fs` ning täieliku `zstd`/`br`/`gzip` tihendamise), mitmetuumaline näide aga `tcp` aktiveerimist.

`srv` või `req` aktiveerimisel kasutab fassaad vaikimisi järjestikku kolme tihendusmeetodit; üheainus meetod säilitamiseks saab kasutada `compress-zstd`, `compress-br` või `compress-gzip` lõike; kui on vaja ainult läbirääkimisi ja lepingut (ilma ühegi kodeerimis- või dekodeerimisraamatukoguta), kasuta `compress`.

Fassaad pakub lisaks avalikult `hio::slab` üldise pesade tabeli, `hio::http` jooneformaadi grammatikat ja kodeerimist, `hio::compress` sisukodeerimislepingut (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` ning iga algoritmi konfiguratsioonid) ja `hio::mock` deterministlikku testimisbackendi. Protokolli rakendused ja testid on otse taaskasutatavad, ilma alumistesse pakettidesse otse ühendust loomata.

Ühetumaline minimaalne ajurakenduse näide:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Loon klient ja alusta HTTPS päringut, loe täielik vastuse keha
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Mugavad liidesed

`hio::tcp` faasadis lisati mugavad funktsioonid, mis põhinevad kehtival runtime tuumal, ilma et peaks käsitsi looma `NetCore`-i:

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

- `listen` / `listen_reused`: seob kuulamisadressi kehtiva runtime tuuma; teine lubab aadressi taaskasutamise.
- `connect`: ühendus numbrilise aadressiga.
- `connect_host` (vajab `dns` funktsiooni): otseühendus IP-kirjandiga; domeeninimi lahendatakse A/AAAA järgi vaheldumisi ning iga aadressiga võisteldakse ajaliselt hajutatult, nii et kehv perekond või surnud aadress kaotab vaid ühe RTT väikese osa.
- `hio::current_resolver` / `hio::try_current_resolver`: saadakse praeguse tuuma lõimesisene lahendaja.

Puhvri- ja failipoolsed mugavad liidesed:

- `hio::buf::ReadRentExt::append(buf)`: loeb otse `Vec`-i jäänud mahtuvusse ja laiendab pikkust; kui vaba mahtuvus on null, tagastab `Ok(0)`, ilma vahealuse loomata.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: asukohastatud kirjutamine muudetud jagatud vastuvõtjaks, tagakülg kinnitab selgest nihkega; mitme mittesummuarse vahemiku kirjutised võivad olla samaaegselt käigus.

Sümmeetriline mitmekerne kuulamisnäide (null tuumadevaheliste järjekordade kulu):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Seota ja taanda kasuta kuulamisaadressi
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Majutatud akna vastuvõtt, seejärel algupärase kujuga tagasikirjutamine (`write` kohandab nullkopeerimist koormuse suuruse järgi)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
