# hio

Plataforma arteko, nukleo bakoitzean hiri bakarreko, memoria baxuko exekuzio-ingurune asinkronoa, biltegiratze-motorrentzat eta bide anitzeko sare-transmisiorako bereziki diseinatua.

Exekuzio-nukleo bakoitzak berezko gertaera-zikloa eta memoria-pila modu independentean exekutatzen ditu; bide-beroan operazio atomikoak eta blokeo-lehiaketa ezabatzen dira, eta paralelo handiko gorakada handiak joan ondoren memoria fisiko librea automatikoki eragile-sistemari itzultzen da.

## Prestazio-ebaluazioa

11 tresna errealen gainean konpilazio natiboa, `tokio`, `smol`, `compio`, `monoio` eta kanal, ilara, byte-buffer liburu desberdinak makinaren parean konparatuta, Linux (x86_64, aarch64), macOS eta Windows estaltzen dituen 103 konparagarriko eszena. Eszena guztien erdibide geometrikoaren azelerazio-koefizientea ×1.4 da (1 baino handiagoak hio azkarragoa dela adierazten du):

| Platafoma | Makina-kopurua | Azelerazio geroiko batura |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Sinkronizazio-primitiboak (×6.6), dominio-izenezko ebazketa (×4.4), denbaramatzaileak (×3.8), seinaleak (×3) eta zeregin-deribazioa (×2.6) aurreratu daude; kanalak, sarea eta eskaile-klientea oinarrizko mailak berretuta daude (×1), eta soilik slot-taula (×0.7) atzeran dago; hobetze-elementuak [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo)-n erregistratuta daude. Kategoriazko laburpenak, eszena-ka eszenako konparazioa eta node-xehetasunak [balorazio-txostena](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md)-n daude.

## Ezaugarri nagusiak

- Nukleo bakarreko eskedatzea: 56 byte-ko kontadore-hestetako lanburu-burua, 2 KB-ko finko prest-zirklua gainaztur-zerrenda intrusiboarekin konbinatuta, 4 KB-ko bit-mapen denbora-zerra mailakatua; nukleo bakoitzeko memorian bizi dena 64 KB-ren azpitik, bide beroan atomo-instrukziorik ez.
- Orri fisiko birkudeiketa elastikoa: 4 KB mikro-orrietako bitoreta bikoitzeko slot-taulak `PagedGenSlab` zero-diskriminatzailearekin elkarlanean, monotoi belaunaldia beherako mugak okerreko erasoari eragozten; bost mailako orri-aldaratutako bufer-poolak uren maila mugikorraren arabera automatikoki fisikoki memoria itzultzen du; `hio_tcp`-ren `idle` modulua elkarlanean, Linux-en 20.000 hutsik dagoen TCP konexio bakoitzaren heap-erabilera 15 bytekoa besterik ez da (311.2 KiB guztizko heap-memoria, [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) eta [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem) ikus ditzazunez).
- Jatorrizko plataforma-osoko gidatzaileak: Linux-ek kernel modernoetan (5.1+) `io_uring` erabiltzen du lehenetsita, kernel-deskarga mantenduz; kernel zaharretan edo konteyner mugatuetan `epoll`-ra itzulera automatikoa egiten du; `RuntimeBuilder::backend` / `Backend` edo `HIO_LINUX_BACKEND` zehaztu daitezke, eta `Runtime::backend()` bidez benetako backend kontsulta daiteke; macOS zentro handi/txikien zerbitzu-mailak eta gertaera-byte iragarkiak egokitzen ditu; Windows zero-byte bizitza-egiaztapena eta thread-gabeko sarrera-irteera eraztunak batzen ditu. Plataformen bakoitza pakete independenteetan bereizita konpilatzen da.
- Plataforma-ordezkako doikuntza adaptiboa: eraikitzean potentzia baxua, cgroup CPU kotak eta NUMA nodo lokalak detektatzen dira; automatikoki interrupt-itxarona erabiltzen da, kernel-en polling thread-a saihesten da eta nodo lokalean eraztun-ilarak esleitzen dira; blokeatutako thread-ak platformaren arabera jaitsi egiten dira (macOS atzeko zerbitzu-maila, Windows EcoQoS, Linux energia-efizientziako zentro multzora mugatuta); `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL` gainiruzteko erabil daitezke.
- Gaitasun-orri ortogonalak: sare-oinarria, isurtze-transmisioa, datagramak, soketa lokalak, fitxategi irakurketa-idazketa, dominio-izenezko ebazketa, transmisio enkriptatua, eduki konpresioa eta hipereskaintza-eskakizunak elkarrekiko desberdinak dira; behar diren ezaugarriak aktibatzen dira, eta desgaitutako moduluak zero-kompilazio-kostua dute.
- Jabetzaren mailegu purua: stack guztia jabetzaren mailegu eta kudeatutako bideko zero-kopia modeloan oinarritua; fluxu enkriptatuak buffer bikoitzik gabe in-situ enkriptatze/deskriptatzean eta kernel-deskarga eusten; eskari-motorra gune-zenbaketa inline eta hitz-zabalbeheko bektore-scan erabiltzen ditu.

## Paketeen egitura gerakakoa

Lan-eremua menpekotasun-norabidean mailakatuta dago: kontratuak, oinarria, POSIX oinarria, backend-a, programazioa, eremua eta protokoloa, aplikazioak, facade-a, eta gainera, runtime-transko balorazio-suitea. Maila bakoitzak maila beheagokoak soilik menperatzen ditu, kideak independenteki argitara emaiten dira.

1. Kontratu maila: `hio_trait` (buffer-desegite protokoloa, hardware topologia, zentro arteko esnakerik eta gidatzaile ortogonal ezaugarriak).
2. Oinarrizko maila: `hio_slab` (lotura intrusiboak eta mikro-orri slot-taulak), `hio_buf` (pointer zuzen desegitea, atomo-berik buffer zatikiak, 5 mailako memoria-pilaketa eta fluxu orokor konbinatzaileak), `hio_queue` (prozesu arteko lokoz partekatutako memoria eraztuna, sekuentzia-loko slot-taulak eta helbide-itxaron sinkronizazioa).
3. POSIX oinarri-maila: `hio_posix` (Linux eta macOS atzealdien artean partekatutako POSIX zabalkundea), `hio_linux_sys` (Linux bi gertaera-zikloek partekatutako sistemaren primitiboak), `hio_fsblock` (blokeatzen duen fitxategi-eragilea, `fs_driver_impl!` bidez fitxategi-eragile-enbidea sortzen duena), `hio_reactor` (POSIX bi gertaera-zikloek partekatutako prest-eragilea, `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` eta `uds_driver_impl!` bidez socket-eragile-enbidea sortzen duena).
4. Atzealde-maila: `hio_uring` (zero-enbalatze `io_uring` eremuko konektura zuzena, multi-shot itxarailuek `multishot` estatuen makina partekatzen duten), `hio_linux` (`io_uring` eta `epoll` arteko auto-egokitura), `hio_epoll`, `hio_mac`, `hio_win`, memoria puruko determinismo kaotiko test atzealdea `hio_mock` eta bare-metal atzealdea `hio_bare`. `hio_epoll` eta `hio_mac`-ren socket eta fitxategi-eragileak oinarri-mailako makroek sortzen ditu, gertaera-zikloa, eskumen orrialdeak eta plataformeraren sistemaren deiak bakarrik mantenduz.
5. Doikuntza maila: `hio_exec` (zentro bakarreko gertaera-bira eta pixka-pixka abiarazten den blokeatutako pilotua), `hio_sync` (pila-orri zeru-pila-esleipen sinkronizazio primitiboak), `hio_mesh` (beharrezkoa denean pixka-pixka esleitzen den zentro-arte kanalen sare), `hio_chan` (blokeatu eta asinkrono lokoz kanala).
6. Arlo- eta protokolo-geruza: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` eta `hio_req`, baita bezeroa eta zerbitzaria konpartitzen duten `hio_http_base` ere (HTTP/1.1, HTTP/2 eta HTTP/3 erabiltzen duten eremu-gramatika, Huffman eta aurrakarri-zenbaki osoak), `hio_compress` (RFC 9110 `Accept-Encoding` negoziazioa, zero `dyn` kodeketa-deskodeketa kontratua eta Zstandard/Brotli/gzip errealizazioak), `hio_h2` (HPACK, RFC 9113 marka kodeketa-deskodeketa eta mono-nukleo belaunaldi zabalpen ateak) eta `hio_http1` (SIMD kontrol-byte eskaneatzea, RFC 9110 token taula, eremu-lerro zatiketa, aurre-irakurketa leihoa eta zatikatutako deskodeketa).
7. Aplikazio-geruza: `hio_srv` (HTTP/1.1, HTTP/2 eta HTTP/3 zerbitzaria), `hio_srv_mw` (unibertsal HTTP bitartekaria: konfiantzazko bezero IP, CORS, eskaera-gorputzaren tamara-muga eta eskaeraren denbora), `hio_restart` (zero-etengabeko entzune-aldaketa eta eBPF banaketa), `hio_quic` (QUIC transmisioa), `hio_quic_dcid` (QUIC helburu-konexio ID konfigurazioa, erabiltzaile-egoerako stack eta eBPF bide-orri berriarekin partekatzeko), `hio_h3` (HTTP/3 eta QPACK), `hio_cert` (mono-nukleo zertifikatu dinamikoen cache) eta `hio_cert_trait` (zertifikatu kargatze kontratua).

8. Facade maila: `hio_macro` (liburutegi estandarraren macro prozesuak zero menpekotasunekin) eta goi-mailako assemble statiko facade-a `hio` (pakete-izena eta liburutegi-izena biak `hio` dira; barne-tuning-ak eta kable-zinakiak `#[doc(hidden)]`-rekin ixten dira).
9. Baliozketa-multzoa: `hio_bench` (runtime arteko errendimendu-benchmarka) eta `hio_bench_mem` (prozesu isolatuko konexio inaktiboen memoria-frogatza).

RPC nuklea, gailu Cookie eta captcha ateraera, zero-makro kode-geratzailea epezi biltegitan banatuta daude: [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`), nabigatzaile-runtimeak `@i18n.site/icode`-n daude. Biltegi bitan iturri-kodea eraikitzean, `hix` biltegi bereko bide-mailan ateratu behar da (`../hix`); kanpoko crateak bakarrik kontsumitzen badira, bertsioaren araberako menpekotasunez erabili runtime hau, ez da iturri-koa ateratzea behar.

## Erabilera eta interfazeak

Zereginen zatiketa eta arkitektura eboluzioa [issue](https://atomgit.com/anydb/hio/tree/main/issue) ikusi. Fachada-paketaren izena `hio` da, liburutegiaren izena `hio` da.

Fatxadak modu lehenetsian `macro`, `epoll` eta `uring` gaitzen ditu; honako mono-nukleoko adibideak `req` ezaugarria aktibatu behar du (espresuki `tcp`, `dns`, `tls`, `fs` eta osagai oroko `zstd`/`br`/`gzip` konpresioa sartzen ditu), eta zenbat nukleoko adibideak `tcp` aktibatzea behar du.

`srv` edo `req` aktibatzean, fatxadak modu lehenetsian hiru algoritmo konpresio lotzen du; algoritmo bakarra mantenduz `compress-zstd`, `compress-br` edo `compress-gzip` orriak erabil ditzake; negoziazioa eta kontratua bakarrik behar badira (ez da inongo kodeketa-deskodeketa lotu) `compress` erabili.

Fatxadak gainera `hio::slab` unibertsal slot-taula, `hio::http` wire-formatu gramatika eta kodeketa-deskodeketa, `hio::compress` eduki-kodeketa kontratua (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` eta algoritmo bakoitzaren konfigurazioa), `hio::mock` determinista proba-ondoaldea eskaintzen ditu; protokolo-errealizazioak eta probak zuzenean bererabilgarri daude, ez da beherako paketa zuzenean lotzea behar.

Nukle bakarreko sinpleena exekuzio-adibidea:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Bezeroa sortu eta HTTPS eskaera aurkezi, erantzun osoko gorputza irakurri
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Interfaze egokiak

`hio::tcp` aurrealdeak nukleo uneko funtzio errazi berriak ematen ditu, `NetCore` eskuz sortzea saihestuz:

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

- `listen` / `listen_reused`: runtime nukleo unean entzute-helbidea lotzen du; bigarrenak helbide-bererabilera gaitzen du.
- `connect`: helbide numerikoarekin konektatzen du.
- `connect_host` (`dns` ezaugarria behar du): IP literal-zuzenak; domenu-izenak A/AAAA txandaka deskodetzen dira eta helbide bakoitzak desfasatu lasterketa egiten du; familia gaiztoak edo helbide hilezak RTT baten zatia baino ez dute galtzen.
- `hio::current_resolver` / `hio::try_current_resolver`: nukleoa oraineko thread barneko deskodetzailea lortzen du.

Buffer eta fitxategi aldeko interfaze egokiak:

- `hio::buf::ReadRentExt::append(buf)`: `Vec`-aren gainerako kapasitatean zuzenean irakurri eta luzera hedatzen du; gainerako kapacitatea zero denean `Ok(0)` itzultzen du, ez du tarterako esleipenik sortzen.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: kokapen-idazketak jasoile partekatua erabiltzen du orain; atzealdeak dezitzio esplizitzarekin ematen du, eta tarte gurutzatu ez guztiei idazketak aldi berean ari izan daitezke.

Nukle anitzeko simetrikoa entzun-adibidea (nukle-arte zero ilara kostua):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Entzule-helbidea lotu eta berrerabiltzen du
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Leiho kudeatuak jaso, ondoren jatorrizko moduan idatzi berriro (`write` kargaren tamarekin egokitu zero-copy)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
