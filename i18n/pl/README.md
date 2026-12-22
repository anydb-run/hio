# hio

Przenośna międzyplatformowo, jednowątkowa per-rdzeń, niskozapamięciowa asynchroniczna maszyna wykonawcza, zaprojektowana specjalnie dla silników pamięci masowej i wieloshlakowych transferów sieciowych.

Każde jądro wykonawcze niezależnie uruchamia prywatną pętlę zdarzeń i pulę pamięci, eliminując operacje atomowe i walkę o blokadę na ścieżkach gorących, a po opadnięciu szczytu dużej współbieżności automatycznie zwraca wolną pamięć fizyczną systemowi operacyjnemu.

## Ocena wydajności

Na 11 rzeczywistych maszynach wykonano kompilację natywną i porównano na tej samej maszynie wyniki z `tokio`, `smol`, `compio`, `monoio` oraz różnymi bibliotekami kanałów, kolejków i buforów bajtów. Zakres obejmuje Linux (x86_64, aarch64), macOS i Windows – łącznie 103 porównywalnych scenariuszy. Średnia geometryczna wskaźnika przyspieszenia dla wszystkich scenariuszy wynosi ×1.4 (wartość > 1 oznacza, że hio jest szybsze):

| Platforma | Liczba hostów | Geometryczna średnia przyspieszenia |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Prowadzą: perywaty synchronizacji (×6,6), rozwiązywanie nazw domen (×4,4), timery (×3,8), sygnały (×3) i pochodzenie zadań (×2,6); kanały, sieć i klient zapytań doszły do poziomu referencyjnego (×1), jedynie tablica slotów (×0,7) nadal odstaje. Pozycje do poprawy odnotowano w [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Zestawienie wg kategorii, porównanie scenariuszy i rozbicie per host w [raporcie z benchmarku](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Kluczowe cechy

- Scheduling jednowątkowy: 56-bajtowy nagłówek zadania z licznikiem przesuniętym, 2 KB stałego pierścienia gotowości z intruzywną listą wiązaną przepełnień, 4 KB warstwowego koła czasowego opartego na bitmapie, pamięć rezydentna pojedynczego rdzenia poniżej 64 KB, zero instrukcji atomowych na ścieżce gorącej.
- Elastyczne odzyskiwanie pamięci fizycznej: tablica slotów z podwójną listą bitową mikrostronic 4 KB w połączeniu z `PagedGenSlab` o zerowym polu rozróżniającym oraz monotonicznie rosnącą dolną granicą pokolenia zapobiega fałszywym trafieniom; pięciostopniowa, wyrównana do granic stronic pula buforów automatycznie zwalnia pamięć fizyczną wg ruchomego progu. W połączeniu z modułem `idle` z `hio_tcp`, na Linuxie 20 000 nieaktywnych połączeń TCP zużywa zaledwie 15 bajtów sterty na połączenie (łącznie 311,2 KiB pamięci stertowej, szczegóły w [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) oraz [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Natywne sterowniki dla wszystkich platform: Linux na nowoczesnych jądrach (5.1+) domyślnie używa `io_uring`, zachowując odciążanie zadań przez jądro, a na starszych jądrach lub w ograniczonych kontenerach automatycznie wraca do `epoll`; backend można określić za pomocą `RuntimeBuilder::backend` / `Backend` lub `HIO_LINUX_BACKEND`, a faktycznie używany backend sprawdzić przez `Runtime::backend()`; macOS dopasowuje klasy usług do rdzeni wydajnościowych i energooszczędnych oraz obsługuje wskazówki dotyczące liczby bajtów zdarzeń; Windows łączy zerobajtowe sondowanie aktywności z bez wątkowym pierścieniem wejścia/wyjścia. Pakiety dla poszczególnych platform są kompilowane niezależnie i w izolacji.
- Automatyczne dostrajanie do platformy: podczas kompilacji wykrywany jest tryb niskiego poboru energii, limit CPU cgroup i lokalny węzeł NUMA; system automatycznie przechodzi na oczekiwanie na przerwania, unika wątków odpytywania jądra i przydziela kolejki pierścieniowe w węźle lokalnym; priorytet wątków blokujących jest obniżany zależnie od platformy (klasa usług w tle w macOS, EcoQoS w Windows, ograniczenie do zbioru rdzeni energooszczędnych w systemie Linux), a ustawienia można nadpisać za pomocą `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- Ortogonalne przekroje możliwości: fundament sieciowy, transfer strumieniowy, datagramy, gniazda domen lokalnych, odczyt i zapis plików, rozwiązywanie nazw domen, szyfrowany transfer, kompresja treści i zapytania hipertekstowe są wzajemnie odseparowane; funkcje włącza się warunkowo, a nieaktywne moduły nie generują żadnych kosztów kompilacji.
- Czyste użyczanie własności: cała architektura oparta na modelu użyczania własności i zarządzanych okien zero-copy, szyfrowane strumienie stosują in-place szyfrowanie/odszyfrowanie bez podwójnego bufora z obsługą offloadingu do jądra, silnik żądań wykorzystuje osadzane klucze witryn i wektorowe skanowanie o szerokości słowa.

## Warstwowa struktura pakietów

Przestrzeń robocza jest warstwowana zgodnie z kierunkiem zależności: kontrakt, podstawa, fundamenty POSIX, backend, harmonogramowanie, domena i protokoły, aplikacja, interfejs — oraz dodatkowy zestaw testów międzyśrodowiskowych. Każda warstwa zależy wyłącznie od warstw poniżej, a jej komponenty mogą być wydawane niezależnie.

1. Warstwa kontraktów: `hio_trait` (protokół dekompozycji buforów, topologia sprzętowa, wybudzanie między rdzeniami i ortogonalne cechy sterowników).
2. Warstwa fundamentu: `hio_slab` (intruzywne listy wiązane i tabele slotów mikrostron), `hio_buf` (dekompozycja surowych wskaźników, nieatomowe bufory wycinków, pięciopoziomowa pula pamięci i uniwersalne kombinatory strumieni), `hio_queue` (międzyprocesowy pierścień pamięci współdzielonej bez blokad, tabele slotów z blokadami sekwencyjnymi i synchronizacja przez oczekiwanie na adres).
3. Warstwa podstaw POSIX: `hio_posix` (abstrakcja POSIX wspólna dla backendów Linux i macOS), `hio_linux_sys` (prymitywy systemowe współdzielone przez obie pętle zdarzeń Linux), `hio_fsblock` (synchroniczny silnik plików; generuje przekierowania sterowników plików przez `fs_driver_impl!`), `hio_reactor` (wspólny silnik gotowości obu pętli zdarzeń POSIX; generuje przekierowania sterowników gniazd przez `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` oraz `uds_driver_impl!`).
4. Warstwa backendów: `hio_uring` (bezpośrednie połączenie z pierścieniem `io_uring` bez warstwy opakowania; wielu oczekiwaczy wielowyzwolonych współdzieli maszynę stanów `multishot`), `hio_linux` (autoodpasowywanie `io_uring` i `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, czysto pamięciowy deterministyczny backend testów chaosu `hio_mock` oraz backend bare-metal `hio_bare`. Sterowniki gniazd i plików dla `hio_epoll` i `hio_mac` są generowane przez makra warstwy podstaw; pozostawia się jedynie pętle zdarzeń, publiczne uchwyty i wywołania systemowe platformy.
5. Warstwa planowania: `hio_exec` (jednordzeniowa pętla zdarzeń i leniwie uruchamiana pula blokująca), `hio_sync` (prymitywy synchronizacji umieszczane bezpośrednio na stosie, bez alokacji na stercie), `hio_mesh` (siatka kanałów międzyrdzeniowych alokowana leniwie, na żądanie), `hio_chan` (blokujące i asynchroniczne kanały bez blokad).
6. Warstwa domenowa i protokołowa: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` i `hio_req`, a także wspólny dla klienta i serwera `hio_http_base` (wspólna gramatyka pól, kodowanie Huffmana i liczby przedrostkowe dla HTTP/1.1, HTTP/2 i HTTP/3), `hio_compress` (negocjacja `Accept-Encoding` wg RFC 9110, kontrakt kodowania/dekodowania bez `dyn` oraz implementacje Zstandard/Brotli/gzip), `hio_h2` (HPACK, kodowanie/dekodowanie ramek wg RFC 9113 i bramka broadcastu generacji single-core) oraz `hio_http1` (skanowanie bajtów kontrolnych SIMD, tabela tokenów wg RFC 9110, segmentacja wierszy pól, okno odczytu wyprzedzającego i dekodowanie chunked).
7. Warstwa aplikacyjna: `hio_srv` (serwer HTTP/1.1, HTTP/2 i HTTP/3), `hio_srv_mw` (uniwersalne middleware HTTP: zaufany IP klienta, CORS, limit rozmiaru ciała zapytania i czas obsługi), `hio_restart` (bezszwowe przejęcie nasłuchu i rozdział ruchu eBPF), `hio_quic` (transmisja QUIC), `hio_quic_dcid` (układ ID połączenia docelowego QUIC, współdzielony przez stos userspace i trasowanie restartu eBPF), `hio_h3` (HTTP/3 i QPACK), `hio_cert` (dynamiczny cache certyfikatów single-core) oraz `hio_cert_trait` (kontrakt ładowania certyfikatów).

8. Warstwa interfejsu: `hio_macro` (makra proceduralne oparte wyłącznie na bibliotece standardowej, bez zależności) oraz statycznie składany interfejs najwyższego poziomu `hio` (zarówno nazwa pakietu, jak i biblioteki to `hio`; wewnętrzne symbole dostrajania i połączeń zamknięte za pomocą `#[doc(hidden)]`).
9. Zestawy testów porównawczych: `hio_bench` (benchmark wydajnościowy między runtime) oraz `hio_bench_mem` (dowód zużycia pamięci nieczynnych połączeń w izolowanym procesie).

Rdzeń RPC, ekstraktor ciasteczek urządzenia i kodów weryfikacyjnych oraz generator kodu bez makr wydzielono do osobnego repozytorium [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); runtime przeglądarki znajduje się w `@i18n.site/icode`. Przy jednoczesnej budowie obu repozytoriów ze źródeł należy wyklonować `hix` do katalogu równoległego (`../hix`); przy korzystaniu wyłącznie z opublikowanych crate'ów zależność od tego runtime'u deklaruje się wg wersji, bez konieczności wyklanowania źródeł.

## Użycie i interfejsy

Podział zadań i ewolucję architektury zob. [issue](https://atomgit.com/anydb/hio/tree/main/issue). Nazwa pakietu fasady to `hio`, a nazwa biblioteki to `hio`.

Fasada domyślnie włącza `macro`, `epoll`, `uring`; przykład single-core poniżej wymaga włączenia cechy `req` (implikuje `tcp`, `dns`, `tls`, `fs` oraz pełną kompresję `zstd`/`br`/`gzip`), przykład multi-core wymaga `tcp`.

Przy włączeniu `srv` lub `req` fasada domyślnie kaskadowo stosuje kompresję trzema algorytmami; aby zachować tylko jeden algorytm, użyj slice'a `compress-zstd`, `compress-br` lub `compress-gzip`; gdy potrzebna jest wyłącznie negocjacja i kontrakt (bez linkowania żadnego kodera/dekodera), użyj `compress`.

Fasada dodatkowo udostępnia ogólną tablicę slotów `hio::slab`, gramatykę i kodowanie/dekodowanie formatu liniowego `hio::http`, kontrakt kodowania treści `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` oraz konfiguracje poszczególnych algorytmów) i deterministyczny backend testowy `hio::mock` – implementacje protokołów i testy można bezpośrednio ponownie wykorzystać, bez konieczności bezpośredniego podłączenia pakietów niższego poziomu.

Minimalistyczny przykład uruchomienia na jednym jądrze:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Utwórz klienta i wyślij żądanie HTTPS, odczytaj pełne ciało odpowiedzi
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Wygodne interfejsy

Fasada `hio::tcp` została rozszerzona o wygodne funkcje oparte na bieżącym rdzeniu, eliminujące ręczne tworzenie `NetCore`:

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

- `listen` / `listen_reused`: wiąże adres nasłuchu w bieżącym rdzeniu wykonania; druga opcja włącza ponowne użycie adresu.
- `connect`: łączy się z adresem numerycznym.
- `connect_host` (wymaga cechy `dns`): bezpośrednie połączenie z adresem IP podanym dosłownie; dla nazwy domenowej wykonywane jest naprzemienne rozwiązywanie rekordów A/AAAA, a następnie rozłożone w czasie rywalizacyjne próby połączenia z każdym adresem — nieudany typ rekordu lub martwy adres kosztuje jedynie ułamek jednego RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: pobranie resolvera powiązanego z bieżącym wątkiem na danym rdzeniu.

Wygodne interfejsy po stronie buforów i plików:

- `hio::buf::ReadRentExt::append(buf)`: czyta bezpośrednio do pozostałej pojemności `Vec` i rozszerza długość; gdy wolna pojemność wynosi zero, zwraca `Ok(0)`, bez pośrednich alokacji.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: zapis pozycyjny zmodyfikowany do współdzielonego odbiorcy; back-end zatwierdza z jawnym przesunięciem, a zapisy do wielu przedziałów rozłącznych mogą przebiegać równolegle.

Przykład symetrycznego nasłuchu wielujądrowego (zerowy koszt kolejkowania międzyjądrowego):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Powiąż i ponownie użyj adresu nasłuchu
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Odbiór w zarządzanym oknie, następnie zapis bez zmian (`write` adaptuje zerokopiowanie do rozmiaru ładunku)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
