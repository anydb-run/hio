# hio

Muda wa asinkroni wa kumbukumbu ya chini, kiufundi mmoja kwa kila kiufundi, wa mizunguko, ulioandaliwa mahususan kwa injini za uhifadhi na usafirishaji wa mtandao wa njia nyingi.

Kila kiufundi cha utelezi kinazungusha mzunguko wa matukio na poo ya kumbukumbu ya kibinafsi, njia za kasi hutoa operesheni za atomiki na mgogoro wa vidungi, na baada ya wimbi la utaratibu wa juu kupona, hawarudisha kikumbukumbu cha kimwili cha bure kwa mfumo wa operesheni kiotomatiki.

## Kipimo cha Mwangaliko

Kompyuta 11 halisi zilizokusanywa kwa asili, zikiwili na `tokio`, `smol`, `compio`, `monoio` na mabiblia mbalimbali ya njia, vitenzi na bufaya za baiti kwenye kompyuta ileile, zikitumia Linux (x86_64, aarch64), macOS na Windows, kwa jumla hali 103 za kulinganisho. Uwiano wa wastani wa kijiometri wa kasi kwa hali zote ni ×1.4 (zaidi ya 1 inamaanisha hio ni ya haraka zaidi):

| Jukwaa | Idadi ya mifumo | Wastani wa jiometri wa uwiano wa kasi |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Primitifu za usawazishaji (×6.6), utafutaji wa majina ya kikoa (×4.4), timer (×3.8), ishara (×3) na kuzaliwa kwa kazi (×2.6) ziko mbele; channel, mtandao na mteja wa ombi zimefikia kiwango cha msingi (×1), na jedwali la nafasi (×0.7) ndilo pekee lilio nyuma. Mambo yaliyoangaliwa kwa maboresho yamekumbushwa katika [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Muhtasari wa kategoria, ulinganishaji kila hali na maelezo ya kila mshakile yanaonekana katika [ripoti ya uchunguzi](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Sifa za Kuu

- Usiriadisho wa kiini kimoja: kichwa cha kazi chenye hesabu ya upanuzi ya mabaiti 56, mzunguko thabiti wa tayari wa KB 2 pamoja na orodha ya kuongezeka ya kuingiliwa, duara la wakati la taratibu la ramani ya biti ya KB 4, kumbukumbu ya kudumu ya kiini kimoja chini ya KB 64, njia ya moto yenye sifuri ya maagizo ya atomiki.
- Urejelezaji nyumbufu wa kurasa za kimwili: jedwali la nafasi la bitmap ya tabaka mbili la kurasa ndogo za 4 KB na `PagedGenSlab` isio na tagi ya aina, pamoja na mpaka wa chini wa kizazi kinachoendelea mbele kuzuia kutuma kwa makosa; pool ya kumbukumbu ya kurasa zilizolinganishwa yenye ngazi tano inarudisha kumbukumbu ya kimwili kiotomatiki kulingana na kiwango cha maji kinachosogea; pamoja na moduli ya `idle` ya `hio_tcp`, kwenye Linux, viungo 20,000 vya TCP vilivyotulia vinautumia wa heap wa baiti 15 tu kwa kila kiungo (jumla ya kumbukumbu ya heap ni 311.2 KiB; angalia [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) na [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Drivua ya asili ya vyombo vyote: Linux kwenye kiini cha kisasa (5.1+) hutumia `io_uring` kwa msingi na kuhifadhi offloading ya kiini, kwenye viini vya kale au komba zilizo linganywa hurudi kwenye `epoll` kiotomatiki, inaweza kusababishwa kwa `RuntimeBuilder::backend` / `Backend` au `HIO_LINUX_BACKEND`, na kutathminiwa kwenye `Runtime::backend()`; macOS hufaa kiwango cha huduma ya vichanga vikubwa na vidogo na ishara za baiti za matukio; Windows huchanganya ukaguzi wa haii wa byuri sifuri na mzunguko wa I/O usio na uga. Kila eneo la vyombo lina kura yake ya kujenga tofauti.
- Utaratibu wa kutegemea vyombo: wakati wa ujenzi hutambua nishati ndogo, kodi ya CPU ya cgroup, na nodi ya ndani ya NUMA, husubiri kwa maingizo kiotomatiki, hupinga uga wa kutazama kiini, na kuweka mstari mzunguko kwenye nodi ya ndani; uga wa kukata hupungua kulingana na vyombo (macOS kiwango cha huduma ya nyuma, Windows EcoQoS, Linux ikawa na kikomo kwenye seti ya vichanga vya ufanisi wa nishati), inaweza kubadilishwa kwa `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- Vipande ortogonali vya uwezo: msingi wa mtandao, uhamishaji wa mtiririko, datagram, soketi za kikoa cha ndani, kusoma na kuandika faili, utafutaji wa majina ya kikoa, uhamishaji uliofichwa, ukandamizaji wa maudhui na ombi la hypertext vimejitenganisha; vipengele vinaonekana kadiri inavyohitajika, na moduli zisizowashwa hazina gharama yoyote ya uundaji.
- Kukodisha usawa wa mamlaka: jumla ya stack iliundwa kwenye ukodishaji wa mamlaka na modeli ya kufuta sifuri ya dirisha la uongozi, mtiririko wa usiri hutumia usiri na utupu sifuri wa mahali pale bila bufaa mbili na unakubali kuhamisho wa kiini, injini ya maombi hutumia vitufe vya tovuti vya ndani na utambuzi wa vekta ya upana wa neno.

## Muundo wa Tabaka ya Paki

Uundaji wa kazi umegawanywa kwa kufuata mwelekeo wa utegemezi: maeleko, mwingiliano, msingi wa POSIX, upakizi, ushawishi, eneo na muungano, maombi, ukurasa, na pia seti ya uagizaji inayopitia matumizi. Kila hatua inategemea hatua chini tu, wanachama wanaweza kuchapishwa kwa utengano.

1. Tabaka la mikataba: `hio_trait` (protokoli ya kuchanganua buffa, topolojia ya hardware, kufungua vichanga vya nje na sifa za drivua orthogonal).
2. Tabaka la msingi: `hio_slab` (mstari wa kuingilia na jedwali la nafasi za kurasa ndogo), `hio_buf` (kuchanganua pointer ya nje, buffa ya vipande ambavyo si atomiki, mabaka mitano ya kumbukumbu na mchanganyiko wa mizunguko ya kawaida), `hio_queue` (mzunguko wa kumbukumbu ya pamoja bila lock kati ya miradi, jedwali la nafasi za lock ya mfululizo na mwingiliano wa kusubiri anwani).
3. Tabaka la msingi la POSIX: `hio_posix` (usafirishaji wa POSIX unaoshirikiwa na kibaba za Linux na macOS), `hio_linux_sys` (vyanzo vya mfumo vilivyoshirikiwa na mizunguko mbili ya matukio ya Linux), `hio_fsblock` (injini ya faili zinazozunguka, inayotengeneza usafirishaji wa drayiva za faili kwa `fs_driver_impl!`), `hio_reactor` (injini ya uhai inayoshirikiwa na mizunguko mbili ya matukio ya POSIX, inayotengeneza usafirishaji wa drayiva za soketi kwa `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` na `uds_driver_impl!`).
4. Tabaka la kibaba: `hio_uring` (ushirikiano wa moja kwa moja na `io_uring` bila usafirishaji wowote, waiters za multiple-shot zinaendeshwa pamoja na mfumo wa hali wa `multishot`), `hio_linux` (mpangilio wa kiotomatiki wa `io_uring` na `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, kibaba cha uchunguzi wa kushindwana cha kumbukumbu safi `hio_mock` na kibaba cha bare-metal `hio_bare`. Drayiva za soketi na faili za `hio_epoll` na `hio_mac` zinatengenezwa na makro ya tabaka la msingi, zikibakiza mizunguko ya matukio, mikono ya umma na maingizi ya mfumo wa jukwaa.
5. Tabaka la mpanga: `hio_exec` (mzunguko wa matukio ya kiini kimoja na mazinga ya kukata ya kuanza polepole), `hio_sync` (mifumo ya mwingiliano inayowekwa kwenye stack bila kuweka kwenye heap), `hio_mesh` (mkondo wa mifumo ya nje unaowekwa polepole kwa mahitaji), `hio_chan` (mifumo ya kukata na ya async isiyo na lock).
6. Tabaka la kikoa na protokoli: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` na `hio_req`, pamoja na `hio_http_base` inayotumika na wateja na seva (sintaksisi ya viambajengo ya pamoja ya HTTP/1.1, HTTP/2 na HTTP/3, Huffman na namba za awali), `hio_compress` (ushauriano wa RFC 9110 `Accept-Encoding`, mkataba wa uundaji na utenganishaji usiotumia `dyn` na utekelezaji wa Zstandard/Brotli/gzip), `hio_h2` (HPACK, uundaji na utenganishaji wa fremu za RFC 9113 na lango la utangazaji la kizazi cha kiini kimoja) na `hio_http1` (ukaguzi wa byte za udhibiti kwa SIMD, jedwali la token za RFC 9110, ugawaji wa mistari ya viambajengo, dirisha la kusoma mapema na utenganishaji wa chunked).
7. Tabaka la programu: `hio_srv` (seva za HTTP/1.1, HTTP/2 na HTTP/3), `hio_srv_mw` (middleware ya jumla ya HTTP: IP za wateja waaminifu, CORS, kikomo cha ukubwa wa mwili wa ombi na muda wa ombi), `hio_restart` (kupokea usikilizaji bila kukatika na ugawaji kwa eBPF), `hio_quic` (uhamishaji wa QUIC), `hio_quic_dcid` (mpangilio wa ID ya kiungo lengwa ya QUIC, inayoshirikiwa na stack ya hali ya mtumiaji na eBPF kwa njia za upya), `hio_h3` (HTTP/3 na QPACK), `hio_cert` (cache ya cheti ya kiini kimoja inayobadilika) na `hio_cert_trait` (mkataba wa kupakia cheti).

8. Hatua ya ukurasa: `hio_macro` (makro ya mchakato isiyotegemea kitu kinachotoka kwenye mktarabunga wa kawaida) na ukurasa wa mwingiliano wa kimataifa `hio` (jina la pakeji na jina la maktaba ni `hio`, alama za kurekebisha na kuunganisha ndani zimeshikiliwa kwa `#[doc(hidden)]`).
9. Seti ya uchunguzi: `hio_bench` (msingi wa uendeshaji kunusurika mfululizo) na `hio_bench_mem` (uthibitisho wa kumbukumbu ya muunganisho usiokaa katika mchakato uliogatizwa).

Kiini cha RPC, kivunja cha cookie za kifaa na namba za uthibitishaji, na jenereta ya msimbo isiyo na macro vimegawanywa katika hifadhi ya kujitegemea [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); mazingira ya uendeshaji ya kivinjari yako katika `@i18n.site/icode`. Wakati wa kujenga hifadhi hizi mbili kutoka kwenye chanzo, `hix` inapaswa kutolewa kwenye folda iliyo sawa na hifadhi hii (`../hix`); ikiwa unatumia tu crate zilizotolewa, tegemea mazingira haya ya uendeshaji kulingana na toleo, bila kuhitaji kutolea chanzo.

## Matumizi na Kikamilisho

Mgawanyo wa majukumu na mageuko ya muundo, angalia [issue](https://atomgit.com/anydb/hio/tree/main/issue). Jina la pakeji ya lala ni `hio`, jina la maktaba ni `hio`.

Kifaa cha ngome kwa kawaida kinawasha `macro`, `epoll` na `uring`; mfano wa kiini kimoja ulio chini unahitaji kuwasha kipengele cha `req` (kinachohamasisha kiotomatiki `tcp`, `dns`, `tls`, `fs` na ukandamizaji kamili wa `zstd`/`br`/`gzip`), huku mfano wa viini vingi ukihitaji kuwasha `tcp`.

Wakati `srv` au `req` inawashwa, kifaa cha ngome kwa kawaida huingiza ukandamizaji wa algorithimu tatu mfululizo; ili kuhifadhi algorithimu moja tu, unaweza kutumia vipande vya `compress-zstd`, `compress-br` au `compress-gzip`. Ikiwa unahitaji tu ushirikiano na mkataba (bila kuunganisha encoder/decoder yoyote), tumia `compress`.

Kifaa cha ngome pia kinafungua `hio::slab` jedwali la nafasi la jumla, `hio::http` sintaksisi ya muundo wa mstari na uundaji/utenganishaji, `hio::compress` mkataba wa uandikishaji wa maudhui (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` na mipangilio ya kila algorithimu), na `hio::mock` kiumbe cha nyuma cha jaribu kinachothibitishwa; utekelezaji na majaribio ya protokoli yanaweza kutumika tena moja kwa moja, bila haja ya kuunganisha moja kwa moja na pakiti ya chini.

Mfano wa kuendesha kwa kiufundi mmoja mdogo zaidi:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Unda mteja fanya ombi la HTTPS, soma nguzo kamili ya jibu
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Kifungo la urahisi

Facade ya `hio::tcp` imeongeza function rahisi zinazotumia core ya sasa, na kuondoa haja ya kuunda `NetCore` kwa mkono:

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

- `listen` / `listen_reused`: hufunga anwani ya kusikiliza kwenye core ya runtime ya sasa, huku ya pili ikiwezesha matumizi tena ya anwani.
- `connect`: huunganisha na anwani ya nambari.
- `connect_host` (inayohitaji sifa ya `dns`): IP ya moja kwa moja; majina ya domain yanachanganuzwa kwa mpangilio wa A/AAAA na kila anwani hushindana kwa mzunguko tofauti, kundi lisonajiriwa au anwani iliyokufa hutupa tu sehemu ndogo ya RTT moja.
- `hio::current_resolver` / `hio::try_current_resolver`: kupata uchanganuzi wa mtiririko wa sasa wa kiini.

Kifungo la urahisi kwa upande wa kumbukumbu na faili:

- `hio::buf::ReadRentExt::append(buf)`: husoma moja kwa moja kwenye uwezo uliobaki wa `Vec` na kuongeza urefu wake; uwezo wa ziada ukiwa sifuri, hurejesha `Ok(0)` bila kufanya ugawaji wa kumbukumbu wa kati.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: uandishi kwa nafasi maalum sasa unatumia mpokeaji wa pamoja; backend huwasilisha kwa kutumia offset iliyoainishwa wazi, na operesheni nyingi za kuandika kwenye masafa yasiyokatana zinaweza kuwa zinaendelea kwa wakati mmoja.

Mfano wa kusikiliza usawa wa kiufundi kadhaa (gharama sifuri ya uthangakamuu wa kufikia kiufundi):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Unganisha na rudisha kutumia anwani ya kusikiliza
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Kupokea dirisho la kushikilia, kisha kurudia kwa hali ilivyo (`write` inafanya kazi kwa ukubwa wa mizigo bila kukataa)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
