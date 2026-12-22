# hio

Cross-Platform, per-core single-threaded, low-memory async runtime, designed specifically for storage engines and multi-path network transport.

Each execution core runs a private event loop and memory pool independently; the hot path eliminates atomic operations and lock contention, and idle physical memory is automatically returned to the OS after high-concurrency bursts subside.

## Leistungstests

Nativ kompiliert auf 11 physischen Maschinen und auf denselben Maschinen mit `tokio`, `smol`, `compio`, `monoio` sowie verschiedenen Bibliotheken für Kanäle, Warteschlangen und Bytepuffer verglichen; abgedeckt sind Linux (x86_64, aarch64), macOS und Windows, insgesamt 103 vergleichbare Szenarien. Der geometrisch gemittelte Speedup über alle Szenarien beträgt ×1.4 (Werte größer als 1 bedeuten, dass hio schneller ist):

| Plattform | Anzahl der Hosts | Geometrisch gemittelter Speedup |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Synchronisationsprimitiven (×6,6), Domainauflösung (×4,4), Timer (×3,8), Signale (×3) und Task-Ableitung (×2,6) führen; Kanäle, Netzwerk und Request-Client haben den Baseline-Wert erreicht (×1). Lediglich die Slot-Tabelle (×0,7) liegt noch zurück. Verbesserungspunkte sind in [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo) dokumentiert. Kategorisierende Zusammenfassungen, Szenario-Übersicht und Einzelkomponenten-Details finden Sie im [Bench-Bericht](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Kernmerkmale

- Einkern-Scheduling: 56-Byte-Bias-Zählungs-Aufgabenkopf, 2-kB-fester Bereitschaftsring in Kombination mit invasiver Overflow-Linkedlist, 4-kB-Bitmap-basiertes hierarchisches Time Wheel, Resident Memory unter 64 KB pro Kern, null atomare Instruktionen auf dem Hot Path.
- Elastische Rückgewinnung physischer Seiten: Eine zweistufige Bitmap-Slot-Tabelle für 4-KB-Mikroseiten arbeitet in Kombination mit dem diskriminierungsfreien `PagedGenSlab` zusammen; eine monotone untere Generationsgrenze verhindert Fehltreffer. Ein Pufferpool mit fünf Ausrichtungsstufen gibt physischen Speicher entsprechend dem gleitenden Wasserstand automatisch zurück. In Verbindung mit dem `idle`-Modul von `hio_tcp` belegt jede von 20.000 inaktiven TCP-Verbindungen unter Linux nur 15 Byte Heap (insgesamt 311,2 KiB Heap-Speicher; siehe [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) und [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Native Treiber für alle Plattformen: Linux verwendet auf modernen Kerneln (5.1+) standardmäßig `io_uring` und behält Kernel-Offloading bei, wechselt auf älteren Kerneln oder in eingeschränkten Containern automatisch zu `epoll`, wobei sich das Backend mit `RuntimeBuilder::backend` / `Backend` oder `HIO_LINUX_BACKEND` festlegen und mit `Runtime::backend()` das tatsächlich verwendete Backend abfragen lässt; macOS passt sich an Serviceklassen für Performance- und Effizienzkerne sowie an Ereignis-Byte-Hinweise an; Windows kombiniert Zero-Byte-Liveness-Prüfungen mit einem threadlosen E/A-Ring. Jede Plattform wird separat paketiert und isoliert kompiliert.
- Plattformadaptive Optimierung: Beim Build werden Energiesparbetrieb, cgroup-CPU-Kontingente und lokale NUMA-Knoten erkannt, woraufhin automatisch auf Interrupt-Warten umgestellt, Kernel-Polling-Threads vermieden und Ringwarteschlangen auf dem lokalen Knoten allokiert werden; blockierende Threads werden je nach Plattform herabgestuft (Hintergrund-Serviceklasse unter macOS, EcoQoS unter Windows, Beschränkung auf den Effizienzkern-Satz unter Linux), und diese Anpassungen lassen sich mit `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA` und `HIO_NO_NUMA_LOCAL` überschreiben.
- Orthogonale Feature-Slices: Netzwerk-Infrastruktur, Streaming-Transfer, Datagramme, lokale Domain-Sockets, Datei-Lese- und -Schreibzugriff, Domainauflösung, verschlüsselte Übertragung, Inhaltskompression und Hypertext-Anfragen sind voneinander entkoppelt. Features werden nach Bedarf aktiviert; nicht aktivierte Module verursachen keinen Kompilierungsaufwand.
- Pure ownership lending: the full stack is built on an ownership-lending and managed-window zero-copy model; encrypted streams use double-buffer-free in-place encryption/decryption with kernel offloading support; the request engine employs inline site keys and word-width vector scanning.

## Schichtweise Paketstruktur

Der Workspace ist nach Abhängigkeitsrichtung in Ebenen gegliedert: Vertrag, Basis, POSIX-Fundament, Backend, Scheduler, Domäne und Protokolle, Anwendungen, Fassade – zusätzlich eine Cross-Runtime-Bench-Suite. Jede Ebene hängt ausschließlich von unteren Ebenen ab; Mitglieder lassen sich unabhängig veröffentlichen.

1. Vertragsschicht: `hio_trait` (Pufferzerlegungsprotokoll, Hardwaretopologie, kernübergreifendes Aufwecken und orthogonale Treiber-Traits).
2. Fundamentschicht: `hio_slab` (intrusive verkettete Listen und Mikroseiten-Slot-Tabellen), `hio_buf` (Rohzeiger-Zerlegung, nicht atomare Slice-Puffer, fünfstufige Speicherpools und allgemeine Stream-Kombinatoren), `hio_queue` (prozessübergreifende sperrenfreie Shared-Memory-Ringe, Seqlock-Slot-Tabellen und adressbasierte Warte-Synchronisation).
3. POSIX-Basisschicht: `hio_posix` (eine von den Linux- und macOS-Backends gemeinsam genutzte POSIX-Kapselung), `hio_linux_sys` (von den beiden Linux-Ereignisschleifen gemeinsam genutzte Systemprimitive), `hio_fsblock` (blockierende Datei-Engine; mit `fs_driver_impl!` werden Dateitreiber-Weiterleitungen generiert), `hio_reactor` (gemeinsame Readiness-Engine der beiden POSIX-Ereignisschleifen; mit `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` und `uds_driver_impl!` werden Socket-Treiber-Weiterleitungen generiert).
4. Backend-Schicht: `hio_uring` (direkter Zugriff auf den `io_uring`-Ring ohne Wrapper; Multishot-Waiter teilen sich die `multishot`-Zustandsmaschine), `hio_linux` (automatische Anpassung an `io_uring` und `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, das vollständig speicherinterne, deterministische Backend für Chaos-Tests `hio_mock` und das Bare-Metal-Backend `hio_bare`. Die Socket- und Dateitreiber von `hio_epoll` und `hio_mac` werden von Makros der Basisschicht generiert, sodass nur Ereignisschleifen, öffentliche Handles und plattformspezifische Systemaufrufe verbleiben.
5. Scheduler-Schicht: `hio_exec` (Single-Core-Ereignisschleife und verzögert gestarteter Pool für blockierende Aufgaben), `hio_sync` (inline auf dem Stack gespeicherte Synchronisationsprimitive ohne Heap-Allokationen), `hio_mesh` (kernübergreifendes Kanalnetz mit bedarfsgesteuerter verzögerter Allokation), `hio_chan` (blockierende und asynchrone sperrenfreie Kanäle).
6. Domänen- und Protokollebene: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` und `hio_req` sowie die für Client und Server gemeinsam genutzten Module `hio_http_base` (gemeinsame Feldgrammatik für HTTP/1.1, HTTP/2 und HTTP/3, Huffman-Codierung und Präfix-Integer), `hio_compress` (Verhandlung gemäß RFC 9110 `Accept-Encoding`, `dyn`-freier Codec-Vertrag sowie Zstandard-/Brotli-/gzip-Implementierungen), `hio_h2` (HPACK, Frame-Kodierung/-Dekodierung nach RFC 9113 und Single-Core-Generation-Broadcast-Gate) und `hio_http1` (SIMD-Scanning von Steuerbytes, RFC 9110 Token-Tabelle, Feldzeilen-Aufteilung, Pre-Read-Fenster und Chunked-Dekodierung).
7. Anwendungsebene: `hio_srv` (HTTP/1.1-, HTTP/2- und HTTP/3-Server), `hio_srv_mw` (allgemeine HTTP-Middleware: vertrauenswürdige Client-IP, CORS, Body-Größenlimit und Request-Dauer), `hio_restart` (unterbrechungsfreie Listener-Übergabe und eBPF-Traffic-Aufteilung), `hio_quic` (QUIC-Transfer), `hio_quic_dcid` (Layout der QUIC-Zielverbindungs-ID, gemeinsam nutzbar für User-Space-Stack und eBPF-Neustart-Routing), `hio_h3` (HTTP/3 und QPACK), `hio_cert` (Single-Core-dynamischer Zertifikat-Cache) und `hio_cert_trait` (Vertrag für das Laden von Zertifikaten).

8. Fassadenebene: `hio_macro` (reine Standard-Library, null Abhängigkeiten, prozedurales Makro) und die Top-Level statische Assembly-Fassade `hio` (Paket- und Library-Name beide `hio`, interne Tuning- und Wiring-Symbole über `#[doc(hidden)]` gekapselt).
9. Benchmark-Suite: `hio_bench` (Runtimeübergreifende Performance-Benchmarks) und `hio_bench_mem` (Isolierte Idle-Connection-Memory-Belege in einem separaten Prozess).

RPC-Kern, Geräte-Cookie- und Captcha-Extractor sowie der makrofreier Code-Generator sind in das eigenständige Repository [hix](https://atomgit.com/net3/hix) ausgelagert (`hix`, `hix_cookie`, `hix_captcha`, `higen`). Die Browser-Laufzeitumgebung befindet sich unter `@i18n.site/icode`. Werden beide Repositories gleichzeitig aus dem Quellcode gebaut, muss `hix` im Elternverzeichnis dieses Repositories ausgecheckt werden (`../hix`). Werden nur die veröffentlichten Crates konsumiert, erfolgt die Abhängigkeit von dieser Laufzeitumgebung über die Versionsangabe – ein Auschecken des Quellcodes ist in diesem Fall nicht erforderlich.

## Verwendung und Schnittstellen

Zur Aufgabenzerlegung und Architekturevolution siehe [issue](https://atomgit.com/anydb/hio/tree/main/issue). Der Paketname des Fassadenpakets ist `hio`, der Bibliotheksname ist `hio`.

Die Facade aktiviert standardmäßig `macro`, `epoll` und `uring`. Das folgende Single-Core-Beispiel erfordert das Aktivieren des Features `req` (wodurch implizit `tcp`, `dns`, `tls`, `fs` sowie die vollständigen Kompressionen `zstd`/`br`/`gzip` mitgezogen werden). Für Multi-Core-Beispiele muss `tcp` aktiviert werden.

Werden `srv` oder `req` aktiviert, schaltet die Facade standardmäßig drei Kompressionsalgorithmen in einer Kette. Zur Reduktion auf einen einzelnen Algorithmus stehen die Slices `compress-zstd`, `compress-br` oder `compress-gzip` zur Verfügung. Ist lediglich die Verhandlung und der Vertrag erforderlich (ohne Linken eines Codecs), genügt `compress`.

Darüber hinaus stellt die Facade die generische Slot-Tabelle `hio::slab`, die Drahtformat-Grammatik und -Codec `hio::http`, den Content-Encoding-Vertrag `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` sowie die Konfigurationen der einzelnen Algorithmen) und das deterministische Test-Backend `hio::mock` bereit. Protokollimplementierungen und Tests lassen sich direkt wiederverwenden, ohne die unterliegenden Pakete unmittelbar einzubinden.

Minimales Single-Core-Beispiel:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Client erstellen und HTTPS-Anfrage senden, kompletten Response-Body lesen
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Komfortschnittstelle

Die `hio::tcp`-Fassade bietet neue Bequemlichkeitsfunktionen auf Basis des aktuellen Kernels, die das manuelle Erstellen von `NetCore` entfallen lassen:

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

- `listen` / `listen_reused`: Bindet eine Hörlaufadresse am aktuellen Laufzeitkern; Letzteres aktiviert die Adresswiederverwendung.
- `connect`: Verbindet zu einer numerischen Adresse.
- `connect_host` (erfordert `dns`-Feature): IP-Literal-Verbindung; Domains werden per A/AAAA alternierend aufgelöst und pro Adresse gestaffelt im Racing-Modus verbunden – defekte Familien oder tote Adressen kosten lediglich einen Bruchteil eines RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: Zugriff auf den In-Thread-Resolver des aktuellen Cores.

Komfortschnittstellen für Puffer und Dateien:

- `hio::buf::ReadRentExt::append(buf)`: Liest direkt in die verbleibende Kapazität eines `Vec` ein und verlängert dessen Länge; bei null freier Kapazität wird `Ok(0)` zurückgegeben, ohne Zwischenzuweisungen.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: Positioniertes Schreiben wechselt zu einem geteilten Receiver; Backends übermitteln mit expliziten Offsets, und Schreibvorgänge auf nicht überlappenden Intervallen können parallel in Bearbeitung sein.

Symmetrisches Multi-Core-Listen-Beispiel (null Cross-Core-Queue-Overhead):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Listen-Adresse binden und wiederverwenden
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Verwaltetes Fenster empfangen, dann unverändert zurückschreiben (`write` adaptiert Zero-Copy an die Payload-Größe)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
