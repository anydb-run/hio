# hio

Entorn d’execució asíncron multiplataforma, amb un sol fil per nucli i un consum reduit de memòria, dissenyat específicament per a motors d’emmagatzematge i transport de xarxa per múltiples camins.

Cada nucli d’execució executa de manera independent el seu propi bucle d’esdeveniments i la seva pròpia reserva de memòria; la ruta crítica elimina les operacions atòmiques i la contenció de panys i, un cop desaparegut el pic de concurrència elevada, retorna automàticament al sistema operatiu la memòria física lliure.

## Avaluació del rendiment

Compilació natiu en 11 equips reals, comparació en el mateix equip amb `tokio`, `smol`, `compio`, `monoio` i diverses biblioteques de canals, cues i buffers de bytes, cobrint Linux (x86_64, aarch64), macOS i Windows, per un total de 103 escenaris comparables. La mitjana geomètrica de l'acceleració en tots els escenaris és ×1,4 (un valor superior a 1 indica que hio és més ràpid):

| Plataforma | Nombre de màquines | Mitjana geomètrica de l'acceleració |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Les primitives de sincronització (×6,6), la resolució de noms de domini (×4,4), els temporitzadors (×3,8), els senyals (×3) i la derivació de tasques (×2,6) lideren; els canals, la xarxa i els clients de sol·licituds ja han igualat el referent (×1), i només la taula de ranures (×0,7) continua endarrerida. Les millores estan documentades a [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Per a l'agregació per categories, la comparació detallada per escenari i el desglossament per màquina, vegeu [informe d'avaluació](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Característiques principals

- Planificació d'un sol nucli: capçalera de tasca amb comptador esbiaixat de 56 bytes, anella de llestos fixa de 2 KB amb llista enllaçada d'overflow intrusiva, roda temporal jeràrquica amb bitmap de 4 KB; memòria resident en un sol nucli inferior a 64 KB i zero instruccions atòmiques a la ruta calenta.
- Recuperació elàstica de pàgines físiques: una taula de ranures de bitmaps de doble nivell per a micropàgines de 4 KB, combinada amb un `PagedGenSlab` sense discriminador i un límit inferior monòton per generació que evita encerts erronis; un grup de cinc nivells de búfers alineats per pàgines que retorna automàticament memòria física segons un llindar desplaçable. Amb el mòdul `idle` de `hio_tcp`, a Linux cada una de les 20.000 connexions TCP inactives només ocupa 15 bytes al heap (311,2 KiB de memòria heap total; vegeu [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) i [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem) per a més detalls).
- Drivers natius a totes les plataformes: Linux utilitza per defecte `io_uring` en nuclis moderns (5.1+) i manté l'ofsort al nucli, amb retrocesi automàtic a `epoll` en nuclis antics o contenidors restringits; es pot especificar mitjançant `RuntimeBuilder::backend` / `Backend` o `HIO_LINUX_BACKEND`, i consultar el backend real a través de `Runtime::backend()`; macOS s'adapta als nivells de servei dels nuclis grans i petits i a les indicacions de bytes d'esdeveniments; Windows integra la detecció de vida amb bytes zero i bucles d'entrada/sortida sense fil. Cada plataforma es compila de manera aïllada en paquets independents.
- Ajust adaptatiu per plataforma: en temps de construcció detecta el mode de baix consum, la quota de CPU de cgroup i els nodes locals de NUMA, i passa automàticament a l'espera d'interrupció, evita els fils de pol·l del nucli i assigna els bucles de cua al node local; els fils bloquejants es degraden segons la plataforma (nivell de servei de segon pla a macOS, EcoQoS a Windows, limitació al conjunt de nuclis d'eficiència energètica a Linux), i es pot anul·lar amb `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA` o `HIO_NO_NUMA_LOCAL`.
- Segmentació ortogonal de capacitats: la base de xarxa, la transmissió per fluxos, els datagrames, els sòcs de domini local, la lectura i l'escriptura de fitxers, la resolució de noms de domini, la transmissió xifrada, la compressió de contingut i les sol·licituds d'hipertext estan desacoblades entre si. Les funcionalitats s'activen segons calgui, i els mòduls no habilitats no generen cap cost de compilació.
- Préstec de propietat pur: tota la pila es basa en un model de còpia zero amb préstecs de propietat i finestres gestionades; els fluxos xifrats fan servir xifratge i desxifratge in situ sense doble memòria intermèdia i admeten descàrrega al nucli; el motor de sol·licituds utilitza claus de lloc incrustades i exploració vectorial amb amplada de paraula.

## Estructura de paquets per capes

L'espai de treball es divideix en capes segons la direcció de dependències: contractes, base, fonaments POSIX, backends, planificació, domini i protocol·ls, aplicacions i façana, a més de la suite de benchmark entre temps d'execució. Cada capa només depèn de la capa inferior, i els membres es poden publicar de forma independent.

1. Capa de contractes: `hio_trait` (protocol de desglossament de búfers, topologia de maquinari, esmaixada entre nuclis i trets de controladors ortogonals).
2. Capa base: `hio_slab` (llistes intrusives i taules d'entrades de micro-pàgines), `hio_buf` (desglossament de punts nus, búfers de talls no atòmics, piscina de memòria de cinc nivells i combinadors de flux genèrics), `hio_queue` (anells de memòria compartida sense pètols entre processos, taula d'entrades de pèrol seqüencial i sincronització d'espera per adreça).
3. Capa base POSIX: `hio_posix` (empaquetatament POSIX compartit entre els backends de Linux i macOS), `hio_linux_sys` (primitius de sistema compartits pels dos bucles d'esdeveniments de Linux), `hio_fsblock` (motor de fitxers bloquejant, que genera el redirigiment del controlador de fitxers mitjançant `fs_driver_impl!`), `hio_reactor` (motor de preparació compartit pels dos bucles d'esdeveniments POSIX, que genera el redirigiment dels controladors de sòcol mitjançant `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` i `uds_driver_impl!`).
4. Capa de backend: `hio_uring` (connexió directa a l'anell `io_uring` sense cap empaquetatament; els esperadors multishot comparteixen la màquina d'estats `multishot`), `hio_linux` (adaptació automàtica entre `io_uring` i `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, el backend de proves de caos deterministes en memòria pura `hio_mock` i el backend bare-metal `hio_bare`. Els controladors de sòcol i fitxers de `hio_epoll` i `hio_mac` es generen amb macros de la capa base; només es mantenen el bucle d'esdeveniments, els manenys públics i les crides de sistema de la plataforma.
5. Capa d'agendament: `hio_exec` (bucle d'esdeveniments uniprocessador i piscina de fils bloquejants amb inici diferit), `hio_sync` (primitives de sincronització enlaçades a la pila sense assignacions al muc), `hio_mesh` (graella de canals entre nuclis amb assignació diferida sota demanda), `hio_chan` (canals sense pètols, bloquejants i asíncrons).
6. Capes de domini i de protocol: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` i `hio_req`, així com `hio_http_base` compartit entre clients i servidors (gramàtica de camps, Huffman i enteros prefixats comuns a HTTP/1.1, HTTP/2 i HTTP/3), `hio_compress` (negociació de `Accept-Encoding` segons RFC 9110, contracte de codificació/descodificació sense `dyn` i implementacions de Zstandard/Brotli/gzip), `hio_h2` (HPACK, codificació/descodificació de trames segons RFC 9113 i difusió per generacions en un únic nucli) i `hio_http1` (escaneig de bytes de control amb SIMD, taula de tokens de RFC 9110, divisió de línies de camps, finestra de prelectura i descodificació amb chunked).
7. Capa d'aplicació: `hio_srv` (servidor HTTP/1.1, HTTP/2 i HTTP/3), `hio_srv_mw` (middleware HTTP genèric: IP de clients fiables, CORS, límit de mida del cos de la sol·licitud i temps de resposta de la sol·licitud), `hio_restart` (transició d'escoltadors sense interrupcions i desviament mitjançant eBPF), `hio_quic` (transmissió QUIC), `hio_quic_dcid` (estructura de l'ID de connexió de destinació de QUIC, compartida entre la pila en espai d'usuari i el reencaminament en reiniciar amb eBPF), `hio_h3` (HTTP/3 i QPACK), `hio_cert` (memòria cau dinàmica de certificats en un únic nucli) i `hio_cert_trait` (contracte de càrrega de certificats).

8. Capa de façana: `hio_macro` (macros procedimentals de la biblioteca estàndard pura, sense dependències) i la façana d'assemblatge estàtic de nivell superior `hio` (el nom del paquet i el nom de la biblioteca són `hio`; els symbols de ajust intern i connexió queden restringits amb `#[doc(hidden)]`).
9. Conjunts d'avaluació: `hio_bench` (referent de rendiment entre execucions) i `hio_bench_mem` (demonstració de memòria de connexions inactives en un procés aïllat).

El nucli RPC, l'extractor de cookies de dispositius i codis de verificació i el generador de codi sense macros s'han separat en el repositori independent [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha` i `higen`); l'entorn d'execució del navegador es troba a `@i18n.site/icode`. En compilar tots dos repositoris des del codi font, cal fer el checkout de `hix` al directori del mateix nivell que aquest repositori (`../hix`); si només es consumeixen crate publicats, cal dependre d'aquest entorn d'execució segons la versió i no cal fer el checkout del codi font.

## Ús i interfícies

La descomposició de tasques i l'evolució de l'arquitectura es poden consultar a [issue](https://atomgit.com/anydb/hio/tree/main/issue). El nom de paquet del paquet de façana és `hio` i el nom de la biblioteca és `hio`.

Per defecte, la interfície habilita `macro`, `epoll` i `uring`; l'exemple d'un sol nucli que figura a continuació requereix activar la funcionalitat `req` (que inclou implícitament `tcp`, `dns`, `tls`, `fs` i la compressió completa amb `zstd`/`br`/`gzip`), mentre que l'exemple de múltiples nuclis requereix activar `tcp`.

Quan s'habiliten `srv` o `req`, la interfície encadena per defecte tres algorismes de compressió; per conservar-ne només un, es poden utilitzar els segments `compress-zstd`, `compress-br` o `compress-gzip`. Si només calen la negociació i el contracte (sense enllaçar cap codificador ni descodificador), utilitzeu `compress`.

La interfície també exposa la taula de ranures genèrica `hio::slab`, la gramàtica i la codificació/descodificació del format de línia `hio::http`, el contracte de codificació de contingut `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` i les configuracions de cada algorisme) i el backend de proves deterministes `hio::mock`. Les implementacions i les proves de protocol es poden reutilitzar directament, sense connectar-se directament als paquets de nivell inferior.

Exemple minimalista d’execució en un sol nucli:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Crea un client i envia una petició HTTPS, llegeix el cos de la resposta complet
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Interfícies pràctiques

Les façanes de `hio::tcp` inclouen noves funcions pràctiques basades en el nucli actual que eviten la creació manual de `NetCore`:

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

- `listen` / `listen_reused`: enllaça una adreça d'escolta al nucli de temps d'execució actual; el segon habilita la reutilització d'adreces.
- `connect`: connecta a una adreça numèrica.
- `connect_host` (requereix el tret `dns`): connexió directa per literal IP; els noms de domini es resolen amb intercalació A/AAAA i s'executa una competició desfasada per adreça, de manera que les famílies defectuoses o les adreces mortes només suposen la pèrdua d'una fracció d'un RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: obté el resolutor intern de fil del nucli actual.

Interfícies pràctiques del costat de memòries cau i fitxers:

- `hio::buf::ReadRentExt::append(buf)`: llegeix directament a la capacitat residual del `Vec` i n'expandeix la longitud; si la capacitat lliure és zero, retorna `Ok(0)` sense generar cap allocació intermèdia.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: l'escriptura posicional passa a fer servir un receptor compartit; el motor emet amb un desplaçament explícit i es poden tenir simultàniament en curs escriptures de diversos intervals disjunts.

Exemple d’escolta simètrica en diversos nuclis (cost nul de les cues entre nuclis):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Vincula i reutilitza l'adreça d'escolta
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Recepció amb finestra gestionada, després reescritura tal com era (`write` utilitza zero-còpia adaptatiu segons la mida de la càrrega)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
