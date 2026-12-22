# hio

Krosplatformski asinhroni runtime sa jednom niti po jezgru i malom potrošnjom memorije, specijalno dizajniran za storidžine i mrežni prenos putem više putanja.

Svako izvršno jezgro nezavisno pokreće privatnu petlju događaja i memorijski bazen, eliminišući atomske operacije i takmičenje za brave na vrućoj putanji, i automatski vraća neiskorišćenu fizičku memoriju operativnom sistemu nakon što se slegne talas visokog obima konkurentnosti.

## Бенчмарк перформанси

Nativno kompajliranje na 11 pravim mašinama; upoređenje na istoj mašini sa `tokio`, `smol`, `compio`, `monoio` i raznim bibliotekama za kanale, redove i baferove bajtova. Pokriveno Linuxom (x86_64, aarch64), macOS i Windowsom, ukupno 103 uporediva scenarija. Geometrijska srednja vrednost ubrzanja za sve scenarije iznosi ×1.4 (veće od 1 znači da je hio brži):

| Platforma | Broj hostova | Geometrijska sredina ubrzanja |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Синхронизационе примитиви (×6.6), резолуција домена (×4.4), тајмери (×3.8), сигнали (×3) и спавирање задатака (×2.6) воде; канали, мрежа и клијенти за захтеве су изједначили референтни ниво (×1), док је једино табела слотова (×0.7) и даље иза. Ставке за побољшање забележене су у [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Класификовани преглед, упоређење по сценаријумима и детаљи по машини погледајте у [извештају о тестирању](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Ključne karakteristike

- Једнојезгашко распоређивање: заглавље задатка са помакнутим бројачем од 56 бајтова, фиксни прст спремних од 2 KB у комбинацији са интрузивним списком прелива, хијерархијско временско кочање са битмапом од 4 KB, резидентна меморија једне језгре испод 64 KB, нула атомских инструкција на топлом путу.
- Еластично повлачење физичких страна: двослојна битмап табела слотова за микростране од 4 KB и `PagedGenSlab` без дискриминатора, у комбинацији са монотоном доњом границом генерације ради спречавања погрешних погодака, омогућава буферском пулу са пет нивоа поравнања страна да аутоматски враћа физичку меморију према клизећем нивоу; у комбинацији са `idle` модулом из `hio_tcp`, на Linux-у 20.000 неактивних TCP веза користи само 15 бајтова по вези на хипу (укупно 311,2 KiB меморије на хипу; детаљи у [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) и [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Нативни драјвери за све платформе: Linux на савременим кернелима (5.1+) подразумевано користи `io_uring` и задржава пребацивање посла на кернел, док се на старијим кернелима или у ограниченим контејнерима аутоматски враћа на `epoll`; бекенд се може задати помоћу `RuntimeBuilder::backend` / `Backend` или `HIO_LINUX_BACKEND`, а стварни бекенд проверити помоћу `Runtime::backend()`; macOS се прилагођава нивоима услуге за велика и мала језгра и наговештајима броја бајтова догађаја; Windows обједињује пробе одзива нулте дужине и прстен улаза/излаза без нити. Свака платформа има засебан пакет и изоловану компилацију.
- Аутоматско подешавање према платформи: при изградњи се откривају режим мале потрошње, cgroup CPU квота и локални NUMA чвор, па се аутоматски прелази на чекање прекида, избегавају кернелске нити за пулинг, а кружни редови се алоцирају на локалном чвору; блокирајуће нити се пребацују у штедљивији режим према платформи (позадински ниво услуге на macOS-у, EcoQoS на Windows-у, ограничавање на скуп енергетски ефикасних језгара на Linux-у), а ова подешавања се могу преиначити помоћу `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA` и `HIO_NO_NUMA_LOCAL`.
- Ортогонално сецање могућности: мрежна основа, стриминг, датаграми, локалним доменским соковима, читање и писање датотека, резолуција домена, шифрован пренос, компресија садржаја и захтеви за хипертекст међусобно су одвојени; функције се укључују по потреби, а неукључени модули немају никаквих трошкова компилације.
- Čista zakupanja vlasništva: celokupan stek se zasniva na modelu zakupanja vlasništva i upravljanog prozora sa nula kopiranja, šifrovani tokovi koriste enkripciju i dekripciju u mestu bez dvostrukog bafera i podržavaju istovar u jezgro, zahtevni endžin koristi inline ključe sajta i pregled vektora širine reči.

## Hijerarhijska struktura paketa

Radni prostor je podeljen na slojeve po smeru zavisnosti: ugovori, temelj, POSIX osnova, pozadina, zakazivanje, domena i protokoli, aplikacije, fasada, plus prekoračni evaluacioni set. Svaki sloj zavisi samo od sloja ispod, a članovi se mogu nezavisno objaviti.

1. Уговорни слој: `hio_trait` (протокол растављања бафера, хардверска топологија, буђење између језгара и ортогонални трејтови драјвера).
2. Темељни слој: `hio_slab` (интрузивне повезане листе и табеле слотова микространица), `hio_buf` (растављање сирових показивача, неатомички бафери исечака, меморијски базени у пет нивоа и општи комбинатори токова), `hio_queue` (кружни бафери у дељеној меморији без закључавања, за рад између процеса, табеле слотова са секвенцијским закључавањем и синхронизација чекањем на адресу).
3. POSIX osnovni sloj: `hio_posix` (POSIX omotač zajednički za Linux i macOS backendove), `hio_linux_sys` (sistemski primarni zajednički za dve Linux event petlje), `hio_fsblock` (blokujuci fajl engine, generisanje preusmeravanja fajl drajvera putem `fs_driver_impl!`), `hio_reactor` (engine spremnosti zajednički za dve POSIX event petlje, generisanje preusmeravanja socket drajvera putem `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` i `uds_driver_impl!`).
4. Backend sloj: `hio_uring` (nulto omotače, direktno povezivanje na `io_uring` prsten, višestruki shot čekaoci dele `multishot` mašinu stanja), `hio_linux` (automatska adaptacija `io_uring` i `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, čisto memorijski deterministički haotični testni backend `hio_mock` i bare-metal backend `hio_bare`. Socket i fajl drajveri za `hio_epoll` i `hio_mac` generisu makroi osnovnog sloja; zadržani su samo event petlja, javni ručke i platformski sistemski pozivi.
5. Слој распоређивања: `hio_exec` (петља догађаја на једном језгру и базен блокирајућих нити са лењим покретањем), `hio_sync` (синхронизационе примитиве уграђене у стек, без алокација на гомили), `hio_mesh` (мрежа канала између језгара са лењом алокацијом по потреби), `hio_chan` (блокирајући и асинхрони канали без закључавања).
6. Домански и протоколски слој: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` и `hio_req`, као и `hio_http_base` заједнички за клијенте и сервере (граматика поља заједничка за HTTP/1.1, HTTP/2 и HTTP/3, Хафманово кодирање и префиксни цели бројеви), `hio_compress` (договарање `Accept-Encoding` према RFC 9110, уговор за кодовање/дековање без `dyn` и имплементације Zstandard/Brotli/gzip), `hio_h2` (HPACK, кодовање/дековање кадрова према RFC 9113 и једнојезгарна врата за ширење генерације) и `hio_http1` (SIMD скенирање контролних бајтова, табела токена према RFC 9110, раздвајање редова поља, прозор за унапред-читање и декодовање chunked).
7. Апликациони слој: `hio_srv` (сервери за HTTP/1.1, HTTP/2 и HTTP/3), `hio_srv_mw` (универзални HTTP посредници: поуздана IP адреса клијента, CORS, ограничење величине тела захтева и трајање захтева), `hio_restart` (преузимање слушања без прекида и прерутовање преко eBPF), `hio_quic` (QUIC пренос), `hio_quic_dcid` (распоред циљног ID везе QUIC, заједнички за кориснички стек и eBPF руте за рестарт), `hio_h3` (HTTP/3 и QPACK), `hio_cert` (динамичка кеш сертификата на једном језгру) и `hio_cert_trait` (уговор за учитавање сертификата).

8. Fadadni sloj: `hio_macro` (čisti makro iz standardne biblioteke, nula zavisnosti) i vršna statička fasada za spajanje `hio` (naziv paketa i biblioteke je `hio`, unutrašnji simboli za podešavanje i povezivanje su zatvoreni sa `#[doc(hidden)]`).
9. Evaluacioni paket: `hio_bench` (međuruntime referentni testovi performansi) i `hio_bench_mem` (dokaz memorije slobodnih veza u izolovanom procesu).

Језгро RPC-а, екстрактор колачића уређаја и кодова за потврду, као и генератор кода без макроија, издвојени су у засебни репозиторијум [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`), а прегледничко радно окружење налази се у `@i18n.site/icode`. При изградњи оба репозиторијума из извора, `hix` мора бити извучен у директоријум на истом нивоу као овај репозиторијум (`../hix`); при коришћењу објављених crate-ова зависност се наводи према верзији и није потребно извлачење извора.

## Korišćenje i interfejsi

Декомпозицију задатака и еволуцију архитектуре погледајте у [issue](https://atomgit.com/anydb/hio/tree/main/issue)。Назив фасадног пакета је `hio`, а назив библиотеке је `hio`。

Фасадни модул подразумевано укључује `macro`, `epoll`, `uring`; једнојезгарни примери испод захтевају укључивање функције `req` (која имплицитно доноси `tcp`, `dns`, `tls`, `fs` и комплетну компресију `zstd`/`br`/`gzip`), док вишејезгарни примери захтевају укључивање `tcp`.

При укључивању `srv` или `req`, фасадни модул подразумевано повезује компресију трију алгоритма; за задржавање само једног алгоритма могу се користити сечења `compress-zstd`, `compress-br` или `compress-gzip`; ако су потребни само договарање и уговор (без повезивања било каквих кодера/декодера), користи се `compress`.

Фасадни модул такође објављује универзалну табелу слотова `hio::slab`, граматике жице и кодовање/дековање `hio::http`, уговор за кодирање садржаја `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` и конфигурације алгоритма) и детерминистички тестни бекенд `hio::mock`; имплементације протокола и тестови могу се директно поново користити без директног повезивања са нижим пакетима.

Jednostavni primer pokretanja na jednom jezgru:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Креира клијента и покреће HTTPS захтев, чита комплетно тело одговора
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Udobni interfejsi

Фасада `hio::tcp` доноси нове корисне функције засноване на тренутном језгру, без ручног стварања `NetCore`-а:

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

- `listen` / `listen_reused`: везује адресу за слушање на тренутном језгру, други омогућава поновно коришћење адресе.
- `connect`: везивање на нумеричку адресу.
- `connect_host` (zavisi od `dns` osobine): IP literala se povezuju direktno; domena se rešavaju naizmenično A/AAAA i za svaku adresu se trka sa pomakom, loš family ili mrtva adresa košta samo udeo jednog RTT-a.
- `hio::current_resolver` / `hio::try_current_resolver`: dobi rešivač u niti za trenutno jezgro.

Udobni interfejsi za buferiranje i fajlove:

- `hio::buf::ReadRentExt::append(buf)`: директно читање у преостали капацитет `Vec`-а и проширење дужине; када је преостали капацитет нула, врати се `Ok(0)` без интермедијарне алокације.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: писање са позиционирањем пребацује се на заједничког примача, бекенд се подноси на експлицитни офсет, тако да више писања на непреклапајуће интервале може истовремено бити у току.

Primer simetričnog nadgledanja na više jezgara (nula overheada za redove preko jezgara):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Везује и поново користи слушајућу адресу
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Primanje u upravljanom prozoru, zatim se piše nazad bez promena (`write` adaptivno nula-kopiranje po veličini opterećenja)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
