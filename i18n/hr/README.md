# hio

Krozplatformni asinkroni runtime s jednim nizom po jezgri i niskom potrošnjom memorije, namijenjen za sustave za skladištenje i višestruke mrežne kanale za prijenos.

Svaka izvršna jezgra samostalno pokreće privatni event loop i bazen memorije, u toplim stazama eliminira atomske operacije i konkurenciju za zaključavanje, a nakon povlačenja vrhunaca visoke konkurencije automatski vraća slobodnu fizičku memoriju operacijskom sustavu.

## Procjena performansi

Nativno kompilirano na 11 stvarnih uređaja; usporedba na istom stroju s `tokio`, `smol`, `compio`, `monoio` te raznim kanalima, redama i knjižnicama bajtnih bafera. Obuhvaća Linux (x86_64, aarch64), macOS i Windows, ukupno 103 usporediva scenarija. Geometrijska srednja brzina ubrzanja za sve scenarije iznosi ×1.4 (veće od 1 znači da je hio brži):

| Platforma | Broj domaćina | Geometrijska sredina omjera ubrzanja |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Sinkronizacijske primitive (×6.6), rješavanje domenskih imena (×4.4), tajmeri (×3.8), signali (×3) i izvođenje zadataka (×2.6) vode; kanali, mreža i klijenti za zahtjeve dostigli su referentnu razinu (×1), dok tablica utora (×0.7) i dalje zaostaje. Stavke o poboljšanjima zabilježene su u [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Kategorizirani sažeci, usporedbe po scenarijima i pojedinosti po komponenti potražite u [izvješću o testiranju](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Ključne značajke

- Zakazivanje jednog jezgra: zaglavlje posla s odmaknutim brojanjem od 56 B, fiksni spremni prsten od 2 KB u kombinaciji s invazivnim preplavnim popisom, hijerarhijski vremenski kotač s bitmapom od 4 KB, rezidentna memorija jednog jezgra ispod 64 KB, nula atomskih naredbi na vrućem putu.
- Elastično vraćanje fizičkih stranica: dvoslojna bitovna tablica utora za mikrostranice od 4 KB i `PagedGenSlab` bez diskriminatora, u kombinaciji s monotonom donjom granicom generacija za sprječavanje lažnih pogodaka, omogućuje pet stupnjeva poravnatih bufera za stranice koji automatski vraćaju fizičku memoriju prema klizaćoj razini vodostaja; uz modul `idle` iz `hio_tcp`, na Linuxu 20.000 neaktivnih TCP veza troši samo 15 bajtova po vezi na hrpi (ukupno 311,2 KiB hrpe, detalje vidite u [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) i [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Nativalni pogoni za sve platforme: Linux na modernim jezgrama (5.1+) po zadanom koristi `io_uring` uz očuvanje offloada na jezgru, a na starijim jezgrama ili u ograničenim kontejnerima automatski se vraća na `epoll`; pozadinu je moguće specificirati putem `RuntimeBuilder::backend` / `Backend` ili `HIO_LINUX_BACKEND`, a stvarnu pozadinu upituje `Runtime::backend()`; macOS prilagođava razinu usluge velikih i malih jezgri te byte-level event hints; Windows integrira zero-byte provere aktivnosti i beznitne I/O prstenove. Svaka platforma ima odvojeno pakovanje i izoliranu kompilaciju.
- Platformski adaptivno podešavanje: pri gradnji detektiraju se niska potrošnja, cgroup CPU kvota i NUMA lokalni čvorovi, automatski se prelazi na čekanje prekida, izbjegavaju se kernel polling nitovi te se prstenaste redove dodjeljuju na lokalnom čvoru; blokirajuće niti se po platformama degradiraju (macOS pozadinska razina usluge, Windows EcoQoS, Linux ograničenje na skup efikasnosnih jezgri), preglasava se putem `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- Ortogonalno presijecanje sposobnosti: mrežna podloga, strujni prijenos, datagrami, lokalni domenski soketi, čitanje i pisanje datoteka, rješavanje domenskih imena, šifrirani prijenos, kompresija sadržaja i hipertekstualni zahtjevi međusobno su odvojeni; značajke se uključuju prema potrebi, a neaktivni moduli nemaju troškova kompajliranja.
- Čisto posudbanje vlasništva: cijeli stack temeljen na posudbanju vlasništva i nultom kopiranjem u upravljanom prozoru, šifrirani tokovi koriste in-place šifriranje i dekodiranje bez dvostrukog bafera s podrškom za isključivanje u jezgri, motor zahtjeva koristi ugrađene ključeve stranice i vektorsko skeniranje širine riječi.

## Hierarhijska struktura paketa

Radni prostor podijeljen je u slojeve prema smjeru ovisnosti: ugovori, temeljna razina, POSIX osnovne funkcionalnosti, pozadinski sustav, raspoređivanje, domene i protokoli, aplikacije i sučelje; postoji i testni komplet za usporedbe između okruženja za izvršavanje. Svaki sloj ovisi isključivo o slojevima ispod njega, a njegovi članovi mogu se objavljivati neovisno.

1. Sloj ugovora: `hio_trait` (protokol dekompozicije buffera, hardverska topologija, međujezgrena buđenje i ortogonalni driverski traits).
2. Temeljni sloj: `hio_slab` (invazivni linked lists i slot tablice mikro-stranica), `hio_buf` (dekompozicija golih pokazivača, neatomski slice bufferi, petokorakni pool memorije i općeni stream kombinatori), `hio_queue` (međuprocesni bez-zaključnih shared memory prsten, sequence-lock tablice slotova i address-wait sinkronizacija).
3. POSIX osnova: `hio_posix` (POSIX omotač koji dijele Linux i macOS pozadinski sloj), `hio_linux_sys` (sistemske primitive koje dijele dva Linux ciklusa događaja), `hio_fsblock` (blokirajući datotečni pokretič, generira usmjeravanje datotečnih pogona pomoću `fs_driver_impl!`), `hio_reactor` (pokretič spremnosti koji dijele dva POSIX ciklusa događaja, generira usmjeravanje soketnih pogona pomoću `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` i `uds_driver_impl!`).
4. Pozadinski sloj: `hio_uring` (bez omotača, izravna poveznica s `io_uring` prstenom, multi-shot čekaoci dijele `multishot` automat), `hio_linux` (automatska adaptacija `io_uring` i `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, deterministički kaos-testni pozadinski sloj u čistoj memoriji `hio_mock` i bare-metal pozadinski sloj `hio_bare`. Soketni i datotečni pogoni za `hio_epoll` i `hio_mac` generirani su makrima iz osnovnog sloja; zadržavaju se samo ciklus događaja, javni handlevi i pozivi sustava platforme.
5. Scheduler sloj: `hio_exec` (single-core event loop i lazy-start blok pool), `hio_sync` (stack-inline zero-heap-alloc sync primitivi), `hio_mesh` (lazy-alloc on-demand međujezgrena kanal mreža), `hio_chan` (blokirajuće i asinkrone bez-zaključnih kanale).
6. Domene i sloj protokola: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` i `hio_req`, te zajednički za klijente i poslužitelje `hio_http_base` (gramatika polja, Huffmanovo i prefiksno cijelobrojno kodiranje zajednički za HTTP/1.1, HTTP/2 i HTTP/3), `hio_compress` (usuglašavanje `Accept-Encoding` iz RFC 9110, ugovor o kodiranju i dekodiranju bez `dyn` te implementacije Zstandarda, Brotlija i gzipa), `hio_h2` (HPACK, kodiranje i dekodiranje okvira iz RFC 9113 te jednodijelni generacijski broadcast) i `hio_http1` (SIMD skeniranje kontrolnih bajtova, tablica tokena iz RFC 9110, razdvajanje polja i redaka, prozor za pretpročitavanje i dekodiranje chunked sadržaja).
7. Aplikacijski sloj: `hio_srv` (poslužitelj za HTTP/1.1, HTTP/2 i HTTP/3), `hio_srv_mw` (univerzalni HTTP middleware: pouzdani IP klijenta, CORS, ograničenje veličine tijela zahtjeva i vremensko ograničenje zahtjeva), `hio_restart` (prijenos praćenja bez prekida i usmjeravanje putem eBPF-a), `hio_quic` (QUIC prijenos), `hio_quic_dcid` (raspored ID-ova ciljne veze za QUIC, zajednički za korisničke hrpice i eBPF ponovno pokretanje), `hio_h3` (HTTP/3 i QPACK), `hio_cert` (dinamična predmemorija certifikata na jednom jezgri) i `hio_cert_trait` (ugovor o učitavanju certifikata).

8. Sloj sučelja: `hio_macro` (proceduralne makronaredbe bez ovisnosti izvan standardne biblioteke) i vršno statički sastavljeno sučelje `hio` (naziv paketa i biblioteke oba su `hio`, dok su unutarnja podešavanja i simboli povezivanja skriveni uz `#[doc(hidden)]`).
9. Evaluacijski alat: `hio_bench` (benchmark performansi preko različitih runtimeova) i `hio_bench_mem` (dokaz slobodne memorije veza u izoliranom procesu).

Jedro RPC-a, izvlačivač uređajnih kolačića i CAPTCHA te generator koda bez makronaredbi izdvojeni su u zasebno spremište [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`), dok se vrijeme izvršavanja preglednika nalazi u `@i18n.site/icode`. Pri izgradnji oba spremišta iz izvornog koda potrebno je izdvojiti `hix` u direktorij iste razine kao ovo spremište (`../hix`); ako se koriste samo objavljene crate, ovisnost o ovom vremenu izvršavanja navodi se prema verziji i izvorni kod nije potrebno izdvajati.

## Upotreba i sučelja

Za podjelu zadataka i razvoj arhitekture vidite [issue](https://atomgit.com/anydb/hio/tree/main/issue). Naziv gateway paketa je `hio`, a naziv biblioteke je `hio`.

Ulazna točka zadano uključuje `macro`, `epoll` i `uring`; jednodijelni primjeri u nastavku zahtijevaju uključivanje značajke `req` (koja implicitno uključuje `tcp`, `dns`, `tls`, `fs` i potpune kompresijske implementacije `zstd`/`br`/`gzip`), dok višedijelni primjeri zahtijevaju uključivanje `tcp`.

Kada su uključeni `srv` ili `req`, ulazna točka zadano redom primjenjuje tri algoritma kompresije. Za zadržavanje samo jednog algoritma mogu se koristiti presjeci `compress-zstd`, `compress-br` ili `compress-gzip`; ako su potrebni samo usuglašavanje i ugovor (bez povezivanja bilo kojeg kodera ili dekodera), upotrijebite `compress`.

Ulazna točka također javno objavljuje univerzalnu tablicu utora `hio::slab`, gramatiku i kodiranje/dekodiranje linijskog formata `hio::http`, ugovor o kodiranju sadržaja `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` i konfiguracije pojedinačnih algoritama) te determinističko testno sučelje `hio::mock`. Implementacije protokola i testovi mogu se izravno ponovno upotrijebiti bez izravnog povezivanja s paketima nižeg sloja.

Primjer pokretanja na jednoj jezgri s minimalnim postavkama:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Stvori klijent i pokreni HTTPS zahtjev, pročitaj kompletan odgovor
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Praktična sučelja

`hio::tcp` fasada dodaje praktične funkcije zasnovane na trenutnoj jezgri, čime se izbjegava ručno stvaranje `NetCore`:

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

- `listen` / `listen_reused`: veže adresu za slušanje na trenutnoj runtime jezgri; drugo uključuje ponovnu upotrebu adrese.
- `connect`: povezivanje s numeričkom adresom.
- `connect_host` (zahtijeva značajku `dns`): izravno povezivanje s IP adresom zapisanom kao literal; za domenska imena provodi se naizmjenično rješavanje zapisa A/AAAA, a zatim se brzinsko testiranje provodi na svim adresama uz vremenski razmak, tako da neispravna ili mrtva adresa uzrokuje gubitak manji od jednog RTT-a.
- `hio::current_resolver` / `hio::try_current_resolver`: pristup resolveru unutar niti trenutačne jezgre.

Praktična sučelja za predmemoriju i datoteke:

- `hio::buf::ReadRentExt::append(buf)`: direktno čitanje u preostali kapacitet `Vec`-a s produženjem duljine; ako je preostali kapacitet nula, vraća `Ok(0)`, bez međudodjele.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: pisanje na poziciji mijenja se u zajednički primaoc; pozadinski sloj podnosi po eksplicitnom pomaku, pisanja u više neuklopljenih intervala mogu biti istovremeno u toku.

Primjer simetričnog slušanja na više jezgri (nulti trošak reda između jezgri):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Veži i ponovno koristi adresu slušanja
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Primanje putem upravljanog prozora, nakon čega se sadržaj izvorno vraća (`write` adaptivno izbjegava kopiranje prema veličini opterećenja)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
