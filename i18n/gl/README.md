# hio

Runtime asíncrono de baixo consumo de memoria, un fío por núcleo, multiplataforma, deseñado especificamente para motores de almacenamento e transmisión de rede multipuxo.

Cada núcleo de execución xera un bucle de eventos e unha pousa de memoria privados; a ruta quente elimina operacións atómicas e contención de candados, e tras o decaemento dos picos de alta concorrencia devolve automaticamente a memoria física ociosa ao sistema operativo.

## Avaliación de rendemento

Compilación nativa en 11 máquinas reais, comparadas na mesma máquina con `tokio`, `smol`, `compio`, `monoio` e con varias bibliotecas de canles, colas e búfers de bytes, cubrindo Linux (x86_64, aarch64), macOS e Windows, con un total de 103 escenarios comparables. A taxa de aceleración media xeométrica para todos os escenarios é de ×1,4 (un valor superior a 1 indica que hio é máis rápido):

| Plataforma | Nº de máquinas | Razón de aceleración media xeométrica |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

As primitivas de sincronización (×6.6), a resolución de nomes de dominio (×4.4), os temporizadores (×3.8), as sinalizacións (×3) e a derivación de tarefas (×2.6) lideran; os canles, a rede e os clientes de solicitudes xa igualaron a referencia (×1), e só a táboa de ranuras (×0.7) continúa atrasada. As melloras rexístranse en [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). O resumo por categorías, a comparación por escenarios e os detalles por subsistema figuran no [informe de avaliación](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Características principais

- Agendamento monocore: cabeceira de tarefa con contaxe por desprazamento de 56 bytes, aro de listo fixo de 2 KB en parella cunha lista ligada intrusiva de desbordamento, roda de tempo xerárquica con mapa de bits de 4 KB, memoria residente monocore inferior a 64 KB, cero instrucións atómicas na traxectoria quente.
- Recuperación elástica de páxinas físicas: unha táboa de ranuras con bitmaps de dobre capa para micropáxinas de 4 KB e un `PagedGenSlab` sen discriminantes, combinados cun límite inferior monótono por xeracións para evitar acertos falsos; unha piscina de búferes con cinco niveis de aliñación de páxinas libera automaticamente memoria física segundo un nivel variable. En combinación co módulo `idle` de `hio_tcp`, en Linux 20.000 conexións TCP inactivas ocupan só 15 bytes por conexión no heap (311,2 KiB de memoria total de heap; véxanse en detalle [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) e [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Controlador nativo para todas as plataformas: Linux nos núcleos modernos (5.1+) usa `io_uring` por defeito e preserva a descarga ao núcleo; nos núcleos antigos ou contedores restrinxidos, retrocede automaticamente a `epoll`. Pódese especificar mediante `RuntimeBuilder::backend` / `Backend` ou `HIO_LINUX_BACKEND` e consultar o backend real vía `Runtime::backend()`; macOS adapta os niveis de servizo dos núcleos grandes e pequenos e os indicios de bytes de eventos; Windows fusiona a probe de vivencia de cero bytes coas aneis de entrada/saída sen fíos. Cada plataforma ten un empaquetado independente que illa a compilación.
- Axuste autoadaptativo por plataforma: en tempo de compilación detecta baixo consumo, cota de CPU de cgroup e nodo local NUMA; cambia automaticamente a espera por interrupción, evita os fíos de sondeo do núcleo e asigna as filas circulares no nodo local; os fíos bloqueantes degradan segundo a plataforma (nivel de servizo de segundo plano en macOS, EcoQoS en Windows, limitado ao conxunto de núcleos de eficiencia enerxética en Linux), e pódese sobrescribir mediante `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA` ou `HIO_NO_NUMA_LOCAL`.
- Segmentación ortogonal de capacidades: a infraestrutura de rede, a transmisión por fluxos, os datagramas, os sockets de dominio local, a lectura e escritura de ficheiros, a resolución de nomes de dominio, a transmisión cifrada, a compresión de contido e as solicitudes de hipertexto están desacopladas entre si; as funcionalidades actívanse sob demanda e os módulos non habilitados teñen cero custo de compilación.
- Cesión de propiedade pura: todo o conxunto baséase nun modelo de cesión de propiedade e fiestra xestionada sen copia; os fluxos cifrados empregan cifrado e descifrado in situ sen dobre pousa e con soporte de descarga ao núcleo; o motor de solicitudes utiliza chaves de sitio inline e escaneamento vectorial a ancho de palabra.

## Estrutura de paquetes en capas

O espazo de traballo está estratificado segundo a dirección das dependencias: contratos, base, POSIX base, backend, agendador, dominio e protocolo, aplicacións, fachada, e tamén unha suite de avaliación entre runtime. Cada capa só depende da inferior; os membros pódense publicar independentemente.

1. Capa de contrato: `hio_trait` (protocolo de descomposición de búferes, topoloxía de hardware, despertado entre núcleos e trazos de controladores ortogonais).
2. Capa de base: `hio_slab` (listas ligadas intrusivas e táboas de slots de micro-páxinas), `hio_buf` (descomposición de punteiros nus, búferes de rebanas non atómicas, cinco niveis de pocha de memoria e combinadores xerais de fluxos), `hio_queue` (aneis de memoria compartida sen bloqueo entre procesos, táboas de slots con bloqueo por secuencia e sincronización de espera por enderezo).
3. Capa base POSIX: `hio_posix` (envoltura POSIX compartida polos back-ends de Linux e macOS), `hio_linux_sys` (primitivas de sistema compartidas polos dous bucles de eventos de Linux), `hio_fsblock` (motor de ficheiros bloqueante que xera o reenvío do conductor de ficheiros mediante `fs_driver_impl!`), `hio_reactor` (motor de listaxe compartido polos dous bucles de eventos POSIX, que xera o reenvío dos condutores de sockets mediante `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` e `uds_driver_impl!`).
4. Capa de back-ends: `hio_uring` (conexión directa á `io_uring` sen envoltura; o agardador multi-shot comparte a máquina de estados `multishot`), `hio_linux` (adaptación automática entre `io_uring` e `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, o back-end de probas de caos determinista en memoria pura `hio_mock` e o back-end bare-metal `hio_bare`. Os condutores de sockets e ficheiros de `hio_epoll` e `hio_mac` son xerados polas macros da capa base; só se conservan o bucle de eventos, as manipulacións públicas e as chamadas de sistema da plataforma.
5. Capa de planificación: `hio_exec` (bucle de eventos dun único núcleo e piscina de fíos bloqueantes con arranque diferido), `hio_sync` (primitivas de sincronización enliñadas na pila sen asignación en memoria dinámica), `hio_mesh` (grella de canles entre núcleos con asignación diferida baixo demanda), `hio_chan` (canles bloqueantes e asíncronas sen bloqueo).
6. Capas de dominio e protocolo: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` e `hio_req`, así como `hio_http_base` compartido por clientes e servidores (gramática de campos común para HTTP/1.1, HTTP/2 e HTTP/3, Huffman e enteiros con prefixo), `hio_compress` (negociación de `Accept-Encoding` segundo RFC 9110, contrato de codificación/decodificación sen `dyn` e implementacións de Zstandard/Brotli/gzip), `hio_h2` (HPACK, codificación/decodificación de tramas segundo RFC 9113 e porta de difusión por xeracións nun único núcleo) e `hio_http1` (escaneo de bytes de control con SIMD, táboa de tokens de RFC 9110, división de liñas de campos, xanela de prelectura e decodificación chunked).
7. Capa de aplicación: `hio_srv` (servidores HTTP/1.1, HTTP/2 e HTTP/3), `hio_srv_mw` (middleware HTTP xenérico: IP de clientes fiables, CORS, límite de tamaño do corpo da solicitude e tempo de execución da solicitude), `hio_restart` (transición sen interrupcións dos listeners e desvío mediante eBPF), `hio_quic` (transmisión QUIC), `hio_quic_dcid` (estruturación do ID de conexión de destino de QUIC, compartida entre a pila en espazo de usuario e o enrutamento de reinicio mediante eBPF), `hio_h3` (HTTP/3 e QPACK), `hio_cert` (caché dinámica de certificados nun único núcleo) e `hio_cert_trait` (contrato de carga de certificados).

8. Capa de fachada: `hio_macro` (macros procedimentais puras de bibliotecas estándar sen dependencias) e a fachada de ensamblaxe estática de nivel superior `hio` (o nome do paquete e o da biblioteca son ambos `hio`; os símbolos internos de axuste e conexionado están pechados con `#[doc(hidden)]`).
9. Suite de avaliación: `hio_bench` (referencia de rendemento entre runtimes) e `hio_bench_mem` (proba de memoria de conexións ociosas en proceso illado).

O núcleo RPC, o extractor de cookies de dispositivos e códigos de verificación, e o xerador de código sen macros segregáronse no repositorio independente [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); o tempo de execución do navegador atópase en `@i18n.site/icode`. Ao compilar ambos os repositorios desde o código fonte, cómpre facer o checkout de `hix` no directorio do mesmo nivel ca este repositorio (`../hix`); se só se consomen crates publicadas, cómpre depender dese tempo de execución pola versión, sen necesidade de facer o checkout do código fonte.

## Uso e interfaces

A división de tarefas e a evolución da arquitectura pódense consultar en [issue](https://atomgit.com/anydb/hio/tree/main/issue). O nome do paquete de fachada é `hio` e o nome da biblioteca é `hio`.

A interface habilita por defecto `macro`, `epoll` e `uring`; o exemplo dun único núcleo que aparece a continuación require habilitar a funcionalidade `req` (que inclúe implicitamente `tcp`, `dns`, `tls`, `fs` e a compresión completa con `zstd`/`br`/`gzip`), mentres que o exemplo de múltiples núcleos require habilitar `tcp`.

Ao habilitar `srv` ou `req`, a interface encadea por defecto tres algoritmos de compresión; para conservar un único algoritmo pódense empregar as seccións `compress-zstd`, `compress-br` ou `compress-gzip`. Se só se precisan a negociación e o contrato (sen enlazar ningún codificador/decodificador), emprégase `compress`.

A interface tamén expón publicamente a táboa de ranuras xenérica `hio::slab`, a gramática e a codificación/decodificación de formatos de liña de `hio::http`, o contrato de codificación de contido de `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` e as configuracións de cada algoritmo) e o backend determinista de probas `hio::mock`. As implementacións e probas de protocolos pódense reutilizar directamente, sen necesidade de conectar directamente cos paquetes inferiores.

Exemplo mínimo de execución dun só núcleo:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Crea un cliente e inicia unha solicitude HTTPS; lée o corpo completo da resposta
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Interfaces prácticas

A fachada `hio::tcp` engade funcións de conveniencia baseadas no actual tempo de execución, eliminando a necesidade de crear `NetCore` manualmente:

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

- `listen` / `listen_reused`: vincula un enderezo de escoita no actual tempo de execución; a segunda opción activa a reutilización de enderezos.
- `connect`: conecta cun enderezo numérico.
- `connect_host` (requer a característica `dns`): conexión directa con literais de IP; os dominios resólvense alternando A/AAAA e se corre contra cada dirección con desfasamento, de modo que unha familia defectuosa ou un endpoint inactivo só custa unha fracción dun RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: obtén o resolvedor intrahilo do núcleo actual.

Interfaces prácticas para buffers e para o lado de ficheiros:

- `hio::buf::ReadRentExt::append(buf)`: le directamente na capacidade restante de `Vec` e estende a lonxitude; se a capacidade libre é cero, devolve `Ok(0)` sen producir aloxamentos intermedios.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: a escritura posicionada cambia a receptor compartido; o backend presenta segundo un desprazamento explícito, e varias escrituras a intervalos disxuntos poden estar en curso á vez.

Exemplo de escoita simétrica multinúcleo (cero sobrecarga de cola entre núcleos):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Liga e reusa a dirección de escucha
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Recibe unha xanela xestionada e devólvea tal cal (`write` adapta a copia cero segundo o tamaño da carga útil)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
