# hio

Krosszplatformos, magonkénti monoszálas, alacsony memóriaigényű aszinkron runtime, tárház-motorokhoz és többútvonalas hálózati adatátvitelhez tervezve.

Minden futtatómag saját, privát eseménykört és memóriatartályt üzemeltet; a kritikus útvonalakon az atomműveletek és a zárviaszk nulla, a magas egyidejűség csúcai után pedig a szabad fizikai memória automatikusan visszaadott az operációs rendszernek.

## Teljesítmény-elemzés

11 valódi eszközön natív fordítás, azonos gépen történő összehasonlítás `tokio`, `smol`, `compio`, `monoio` valamint különféle csatorna-, sor- és byte-pufferkönyvtárakkal, Linux (x86_64, aarch64), macOS és Windows fedezete alatt, összesen 103 összehasonlítható szcénára. Az összes szcénára számított geometriai átlaggyorsulás ×1,4 (1-nél nagyobb érték azt jelenti, hogy az hio gyorsabb):

| Platform | Gép száma | Geometriai átlagos gyorsulási tényező |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

A szinkronizációs primitívak (×6.6), a domainnév-feloldás (×4.4), az időzítők (×3.8), a jelek (×3) és a feladatleszármaztatás (×2.6) vezetnek; a csatornák, a hálózat és a lekérdező kliens elérte az alapszintet (×1), egyedül a réstáblázat (×0.7) marad le. A fejlesztési tételsor az [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo) oldalon található. A kategóriánkénti összesítés, a forgatókönyvenkénti összehasonlítás és a gépenkénti részletek a [benchmark-jelentés](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md)ben érhetők el.

## Főbb jellemzők

- Egy magos ütemezés: 56 bájtos eltolásos-számlázású feladatfej, 2 KB-os fix kész gyűrű invazív csorgós listajelöléssel, 4 KB-os bitkés hierarchikus időkerék; egy magos állandó memória kevesebb mint 64 KB, a forró útvonalon nulla atomi utasítás.
- Fizikai oldalak rugalmas visszanyerése: a 4 KB-os mikrolapok kétrétegű bitmappal ellátott réstáblázata és a nulla diskriminánsú `PagedGenSlab` együttműködik a monotón generációs alsó korláttal a téves találatok megelőzésére; az öt fokozatú, oldalkizárású puffermedence a csúszó vízállás alapján automatikusan visszaadja a fizikai memóriát. A `hio_tcp` `idle` moduljával együtt Linuxon 20 000 inaktív TCP-kapcsolat esetén kapcsolatonként mindössze 15 bájt halomfoglalás (311,2 KiB összes halommemória; részletek: [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) és [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Natív teljes platfroms-vezérlők: Linux az újabb magokon (5.1+) alapértelmezetten az `io_uring`-t használja a magterhelés-átvitel megtartásával, a régebbi magokon vagy korlátozott konténerekben pedig automatikusan `epoll`-ra tér vissza; a backend megadható a `RuntimeBuilder::backend` / `Backend` vagy a `HIO_LINUX_BACKEND` segítségével, a tényleges backend lekérdezése a `Runtime::backend()`-on keresztül történik; macOS: nagy és kis magok szolgáltatási szintjeihez és eseménybájtos utaláshoz való alkalmazkodás; Windows: nulla bájtos élességellenőrzés és szál nélküli I/O gyűrű ötvözése. Minden platform önálló csomagba van bontva szigetelt fordításhoz.
- Platformra alkalmazkodó hangolás: fordításkor az alacsony fogyasztású üzemmód, a cgroup CPU-kvóta és a NUMA helyi csomópont felismerése, automatikus áttérés megszakításvárakozásra, a magszintű polling-szál elkerülése és a gyűrűs sorok helyi csomópontra való kiosztása; a blokkoló szálak platformonkénti ledegrálása (macOS háttér-szolgáltatási szint, Windows EcoQoS, Linux energiahatékony magcsoportba korlátozás), felülírható a `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL` segítségével.
- Képességek ortogonális szeletelése: a hálózati alapréteg, a folyamatos adatátvitel, a datagramok, a helyi domain-socketek, a fájlolvasás és -írás, a domainnév-feloldás, a titkosított adatátvitel, a tartalomkompresszió és a hiperszöveges lekérdezések egymástól függetlenek; a funkciók igény szerint kapcsolhatók be, a nem használt modulok nulla fordítási túlköltséget okoznak.
- Tiszta ownership-bérlet: a teljes stack ownership-bérlet és managed ablakos nulla-másolásos modellre épül; a titkosított streamek duplapuffer-mentes, helyszíni titkosítást/dekódolást alkalmaznak kernel offload támogatással; a kérés-motor inline site-kulcsokat és szószélességű vektorszkenelést használ.

## Rétegesített csomagstruktúra

A munkaterület a függőség iránya szerint rétegekre oszlik: szerződés, alapréteg, POSIX-alapok, háttérrendszer, ütemezés, domén- és protokollréteg, alkalmazásréteg, valamint felületréteg; emellett futtatókörnyezet-átnyúló mérési csomag is rendelkezésre áll. Minden réteg csak az alatta lévő rétegtől függ, tagjai pedig függetlenül kiadhatók.

1. Szerződésréteg: `hio_trait` (puffer-szétválasztási protokoll, hardvertopológia, magok közti ébresztés és ortogonális vezérlő-tulajdonságok).
2. Alapréteg: `hio_slab` (beágyazott láncolt listák és mikrolap-slot táblázatok), `hio_buf` (nyers pointer szétválasztás, nem atomáris szelet-pufferek, ötfokozatú memóriaparkok és általános stream-kombinátorok), `hio_queue` (folyamatok közti zárolásmentes közös memória gyűrű, sorrend-zárolt slot táblázatok és cím-alapú várakozási szinkronizáció).
3. POSIX alapréteg: `hio_posix` (a Linux és a macOS backendek által közösen használt POSIX burkolat), `hio_linux_sys` (a két Linux eseményciklus által megosztott rendszerprimitívek), `hio_fsblock` (blokkoló fájlmotor, fájl-driver-átirányítást generál a `fs_driver_impl!` segítségével), `hio_reactor` (a két POSIX eseményciklus által közös készenléti motor, socket-driver-átirányítást generál a `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` és `uds_driver_impl!` segítségével).
4. Backend-réteg: `hio_uring` (burkolat nélkül közvetlen `io_uring` gyűrűhöz, a multi-shot várakozók közös `multishot` állapotgépet használnak), `hio_linux` (`io_uring` és `epoll` automatikus alkalmazkodása), `hio_epoll`, `hio_mac`, `hio_win`, tisztán memóriában futó determinisztikus káoszteszt backend: `hio_mock` és bare-metal backend: `hio_bare`. Az `hio_epoll` és `hio_mac` socket- és fájl-driverjeit az alapréteg makrói generálják, így csak az eseményciklus, a nyilvános fogantyúk és a platform rendszerhívások maradtak meg.
5. Ütemezési réteg: `hio_exec` (egymagos eseménykörforgás és késleltetett indítású blokkoló medence), `hio_sync` (stack-en beágyazott, nulla heap-allokációs szinkronizációs prímek), `hio_mesh` (szükségleti alapú késleltetett allokalációjú magok közti csatornarács), `hio_chan` (blokkoló és aszinkron zárolásmentes csatornák).
6. Területi és protokollréteg: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` és `hio_req`, valamint a kliens és a szerver által közösen használt `hio_http_base` (az HTTP/1.1, HTTP/2 és HTTP/3 közös mező-szintaktikája, Huffman-kódolása és prefixes egészei), `hio_compress` (az RFC 9110 szerinti `Accept-Encoding`-egyeztetés, nulla `dyn`-es kódolási–dekódolási szerződés, valamint Zstandard/Brotli/gzip-megvalósítások), `hio_h2` (HPACK, az RFC 9113 szerinti keretkódolás és -dekódolás, valamint egymagos generációs broadcast-kapu) és `hio_http1` (SIMD-alapú vezérlőbájt-szkenelés, az RFC 9110 token-táblázata, mezősor-olvasztás, előolvasási ablak és darabolt dekódolás).
7. Alkalmazási réteg: `hio_srv` (HTTP/1.1-, HTTP/2- és HTTP/3-kiszolgáló), `hio_srv_mw` (általános HTTP-köztesprogram: megbízható kliens-IP, CORS, a lekérdezéstartalom méretkorlátja és a lekérdezés időigénye), `hio_restart` (megszakításmentes figyelőátadás és eBPF-alapú forgalomelosztás), `hio_quic` (QUIC-átvitel), `hio_quic_dcid` (a QUIC célkapcsolat-azonosítójának elrendezése, amelyet a felhasználói szintű verem és az eBPF-alapú újraindítási útválasztás közösen használ), `hio_h3` (HTTP/3 és QPACK), `hio_cert` (egymagos dinamikus tanúsítványgyorsítótár) és `hio_cert_trait` (tanúsítványbetöltési szerződés).

8. Felületréteg: `hio_macro` (tisztán standardkönyvtáras, nulla függőséggel rendelkező procedurális makrók) és a felső szintű statikusan összerakott `hio` felület (a csomag és a könyvtár neve egyaránt `hio`; a belső finomhangolási és bekötési szimbólumokat `#[doc(hidden)]` zárja le).
9. Értékelő suite: `hio_bench` (futtatható környezetek közti teljesítményreferenciamérés) és `hio_bench_mem` (szigetelt folyamat inaktív kapcsolat-memória-bizonyíték).

Az RPC-magot, az eszköz-cookie- és a hitelesítő-kód-kinyerőt, valamint a nulla makrós kódgenerátort egy különálló [hix](https://atomgit.com/net3/hix) tárolóba helyezték (`hix`, `hix_cookie`, `hix_captcha`, `higen`); a böngésző futtatókörnyezete a `@i18n.site/icode` csomagban található. Amikor mindkét tárolót forráskódból fordítják, a `hix`-et a jelenlegi tárolóval azonos szinten, a `../hix` könyvtárba kell klónozni. Ha kizárólag a közzétett crate-okat használják, a futtatókörnyezetre verzióalapú függőséggel hivatkozva nincs szükség a forráskód klónozására.

## Használat és interfész

A feladatok bontása és az architektúra fejlődése – lásd [issue](https://atomgit.com/anydb/hio/tree/main/issue). A facade-csomag neve `hio`, a könyvtár neve `hio`.

A homlokzat alapértelmezés szerint bekapcsolja a `macro`, `epoll` és `uring` funkciókat; az alábbi egymagos példához be kell kapcsolni a `req` funkciót (amely implicit módon magában foglalja a `tcp`, `dns`, `tls`, `fs` funkciókat, valamint a teljes `zstd`/`br`/`gzip` kompressziós támogatást), a többmagos példához pedig a `tcp` funkciót.

Ha a `srv` vagy a `req` funkció be van kapcsolva, a homlokzat alapértelmezés szerint három algoritmust sorba kötő kompressziót alkalmaz; egyetlen algoritmus megtartásához a `compress-zstd`, `compress-br` vagy `compress-gzip` szelet használható, ha kizárólag az egyeztetés és a szerződés szükséges (bármely kódoló/dekódoló bekapcsolása nélkül), akkor a `compress` szelet.

A homlokzat emellett elérhetővé teszi a `hio::slab` általános réstáblázatát, a `hio::http` sorformátum-szintaktikáját és kódolását-dekódolását, a `hio::compress` tartalomkódolási szerződését (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` és az egyes algoritmusok konfigurációi), valamint a `hio::mock` determinisztikus teszthátterét; a protokollmegvalósítások és tesztek közvetlenül újrahasznosíthatók, így nincs szükség az alsóbb rétegi csomagok közvetlen csatolására.

Minimális egymagos futási példa:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Klienst hoz létre és HTTPS-kérést indít, majd a teljes választestet beolvassa
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Kényelmi interfészek

`hio::tcp` facáda új kényelmi függvényeket kapott a jelenlegi magra építve, így feleslegessé vált a `NetCore` kézi létrehozása:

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

- `listen` / `listen_reused`: a jelenlegi futásidejű magon történő listenő cím kötése; a `listen_reused` cím-újrahasznosítást is engedélyez.
- `connect`: numerikus címhez való csatlakozás.
- `connect_host` (a `dns` funkció szükséges hozzá): közvetlen kapcsolat IP-cím-literalokkal; domainnevek esetén váltakozva oldja fel az A- és AAAA-recordokat, majd az egyes címekhez időben eltolt versenyt indít. A hibás család vagy elhalt cím csupán egy RTT töredékével növeli a veszteséget.
- `hio::current_resolver` / `hio::try_current_resolver`: lekéri az aktuális mag szálbelső feloldóját.

Pufferekhez és fájlokhoz kapcsolódó kényelmi interfészek:

- `hio::buf::ReadRentExt::append(buf)`: közvetlenül a `Vec` fennmaradó kapacitásába olvas és növeli a hosszát; ha a szabad kapacitás nulla, `Ok(0)`-t ad vissza, köztes allokáció nélkül.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: az eltolásos írás megosztott vevőre váltott; a backend explicit eltolással adja le, így több, egymást nem átfedő intervallum írása egyszerre tarthat fenn.

Szimmetrikus többmagos figyelési példa (nulla magok közti sor-költség):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Figyelő címhez kötözés és újrahasznosítás
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Kezelt ablakos fogadás, majd eredeti formában történő visszaírás (a `write` a hasznosadat-mérethez igazodva alkalmaz adaptív nulla-átmásolást)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
