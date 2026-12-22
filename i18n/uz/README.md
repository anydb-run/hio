# hio

Platformalararo, har yadro uchun yakka xotirali, past xotira asinxron ishlash muhiti — saqlash dvigatellari va koʻp yoʻnalishli tarmoq uzatish uchun maxsus ishlab chiqilgan.

Har bir ishlash yadrosi xususiy voqea siklini va xotira havuzini mustaqil ishlataadi; qizil yoʻllarda atomiy amallar va qulflash raqobati yoʻq etiladi, yuqori parallelizm toshqini oʻtganidan keyin boʻsh fizik xotira avtomatik ravishda operatsion tizimga qaytariladi.

## Samaradorlik baholash

11 ta fizik mashinada nativ kompilyatsiya qilinib, `tokio`, `smol`, `compio`, `monoio` hamda turli kanal, navbat va bayt buferi kutubxonalari bilan bir mashinada solishtirildi; Linux (x86_64, aarch64), macOS va Windows platformalari qamrab olindi, jami 103 ta solishtiriladigan stsenariy. Barcha stsenariylar bo‘yicha geometrik o‘rtacha tezlanish nisbati ×1.4 (1 dan katta qiymat hio tezroq ekanini bildiradi):

| Platforma | Uskunalar soni | Geometrik o'rtacha tezlashish ko'rsatkichi |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Sinxronizatsiya primitivlari (×6.6), domen nomlarini hal qilish (×4.4), taymerlar (×3.8), signallar (×3) va vazifa keltirib chiqarish (×2.6) yetakchilik qilmoqda; kanallar, tarmoq va soʻrov klienti meʼyorga yetib keldi (×1), faqat slot jadvali (×0.7) hali ham orqada. Yaʼnilar [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo) da qayd etilgan. Tasnif boʻyicha jamlanma, sahna-sahna taqqoslash va mashina boʻyicha batafsil maʼlumotlar [baholash hisoboti](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md) da koʻrsatilgan.

## Asosiy xususiyatlar

- Yagona yadro jadvali: 56 bayt siljishli hisoblagich vazifa sarlavhasi, 2 KB oʻrta qamrov tayyor halqasi invaziv toshib ketish roʻyxati bilan, 4 KB bit kartali qatlamli vaqt roʻlati; yagona yadro doimiy xotirasi 64 KB dan kam, issik yoʻlda atomik buyruqlar yoʻq.
- Jismoniy sahifalarni moslashuvchan qaytarish: 4 KB mikro-sahifalar uchun ikki qatlamli bitmapa slot jadvali va farqlovchisiz `PagedGenSlab` monoton avlod qubi chegarasi bilan notoʻgʻri mosliklarning oldini oladi; besh darajali sahifa tekislashtirish bufer havuzi sirpanma suv sathi boʻyicha jismoniy xotirani avtomatik qaytaradi; `hio_tcp` ning `idle` moduli bilan birgalikda Linux da 20 000 ta boʻsh TCP aloqasining har biri stackda atigi 15 bayt egallaydi (umumiy stack xotirasi 311.2 KiB, batafsil maʼlumot uchun [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) va [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem) ga qarang).
- Tug'ma platforma bo'yicha to'liq dasturlash: Linux zamonaviy yadrolarda (5.1+) `io_uring` ni standart ravishda ishlatadi va yadro bo'shatishni saqlab qoladi; eski yadrolarda yoki cheklangan konteynerlarda avtomatik ravishda `epoll` ga qaytadi. `RuntimeBuilder::backend` / `Backend` yoki `HIO_LINUX_BACKEND` orqali ko'rsatiladi, `Runtime::backend()` orqali amaldagi backend so'raladi; macOS katta-kichik yadro xizmat darajalari va hodisa baytlari ogohlantirishiga moslashtiriladi; Windows nol bayt jonliligi tekshiruvi va tsarsiz kirish/chiqish halqalarini birlashtiradi. Har platforma mustaqil paketlanib ajratilgan kompilyatsiya qilinadi.
- Platforma moslashuvli sozlash: qurilish paytida past quvvat, cgroup CPU kvotasi va NUMA lokal tuguni aniqlanadi; avtomatik ravishda uzilish kutishiga o'tiladi, yadro aylanma tsaridan qochiladi va lokal tugunda halqali navbatlar ajratiladi; bloklash tsaralari platformaga qarab pastga tushiriladi (macOS orqa xizmat darajasi, Windows EcoQoS, Linux energiya samaradorligi yadro to'plamiga cheklanadi), `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL` orqali yutilishi mumkin.
- Imkoniyatlar ortogonal boʻlimi: tarmoq asosi, oqimli uzatish, datagrammalar, mahalliy domen soketlari, fayllarni oʻqish va yozish, domen nomlarini hal qilish, shifrlangan uzatish, kontentni siqish va gipertekst soʻrovlari bir-biridan ajratilgan; xususiyatlar zaruriyatga koʻra yoqiladi, yoqilmagan modullar hech qanday kompilyatsiya xarajatini keltirmaydi.
- Toza mulk ijarasi: butun yechim mulk ijarasi va boshqarilgan oyna nol nusxalash modeliga asoslangan; shifrlangan oqimlar ikki bufferdan ozod holda joyida shifrlash/decode qiladi va kernel ofsetini qoʻllab-quvvatlaydi; soʻrov dvigateli ichki sayt kalitlari va soʻz kengligidagi vektor skaneridan foydalanadi.

## Qatlamli paket tuzilishi

Ishlash maydoni bog'liqlik yo'nalishi bo'yicha qatlamlarga ajratilgan: kontraktlar, poydevor, POSIX asoslari, backend'lar, jadval, soha va protokollar, ilovalar, faasad, shuningda cross-runtime benchmark to'plami. Har bir qatlam faqat pastdagi qatlamlarga bog'liq bo'ladi, a'zolar mustaqil ravishda nashr etilishi mumkin.

1. Shartnoma qatlami: `hio_trait` (buffer parchalash protokoli, qurilma topologiyasi, yadro orqali uyg'otish va ortogonal dastur xususiyatlari).
2. Asos qatlami: `hio_slab` (invyaziv tizma va mikro-sahifa joy jadvali), `hio_buf` (xom ko'rsatkich parchalash, atomli bo'lmagan slice buferlari, besh bosqichli xotira havuzi va universal oqim kombineytorlari), `hio_queue` (protsesslararo qulflisiz umumiy xotira halqasi, ketma-ket qulf joy jadvali va manzil kutish sinxronizatsiyasi).
3. POSIX asos qatlami: `hio_posix` (Linux va macOS backendlari uchun umumiy POSIX qoplamasi), `hio_linux_sys` (ikki Linux hodisalar sikli uchun umumiy tizim primitivlari), `hio_fsblock` (bloklovchi fayl dvigateli, `fs_driver_impl!` orqali fayl dvigateli yo'naltirishini generatsiya qiladi), `hio_reactor` (ikki POSIX hodisalar sikli uchun umumiy tayyorlik dvigateli, `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` va `uds_driver_impl!` orqali soket dvigateli yo'naltirishini generatsiya qiladi).
4. Backend qatlami: `hio_uring` (no'x qoplama, `io_uring` halqasiga to'g'ridan-to'gir ulanish; ko'p-shot kutuvchilar `multishot` holat mashinasini umumiy ishlatadi), `hio_linux` (`io_uring` va `epoll` avtomatik moslashuvi), `hio_epoll`, `hio_mac`, `hio_win`, sof xotiradagi aniqka asoslangan xaos test backendi `hio_mock` va baremetal backend `hio_bare`. `hio_epoll` va `hio_mac` soket va fayl dvigatellari asos qatlam makrolari orqali generatsiya qilinadi, faqat hodisalar sikli, ochiq tarmoqchilar va platforma tizim chaqiruvlari qoladi.
5. Jadalash qatlami: `hio_exec` (yakkartaroq hodisa sikli va kechiktirilgan putil bloklash havuzi), `hio_sync` (stolda ichki nola heap ajratish sinxron primitivlari), `hio_mesh` (kechiktirilgan ajratishda yadro orqali kanal to'ri), `hio_chan` (bloklash va asinxron qulflisiz kanallar).
6. Soha va protokol qatlami: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` va `hio_req`, shuningdek, klient va serverda umumiy ishlatiladigan `hio_http_base` (HTTP/1.1, HTTP/2 va HTTP/3 uchun umumiy maydon grammatikasi, Huffman va prefikslangan butun sonlar), `hio_compress` (RFC 9110 `Accept-Encoding` kelishuvi, nol `dyn` kodlash-koddan chiqarish shartnomasi hamda Zstandard/Brotli/gzip amalga oshirilishlari), `hio_h2` (HPACK, RFC 9113 kadr kodlash-koddan chiqarish va yadroli avlod kengaytirish eshigi) va `hio_http1` (SIMD orqali nazorat baytlarini skanerlash, RFC 9110 token jadvali, maydon va satri ajratish, oldindan oʻqish oynasi va chunked koddan chiqarish).
7. Ilova qatlami: `hio_srv` (HTTP/1.1, HTTP/2 va HTTP/3 serverlari), `hio_srv_mw` (umumiy HTTP vositalari: ishonchli klient IP, CORS, soʻrov tana hajmi cheklovi va soʻrov davomiyligi), `hio_restart` (uzilishsiz kuzatuvni topshirish va eBPF orqali trafikni taqsimlash), `hio_quic` (QUIC uzatish), `hio_quic_dcid` (QUIC maqsad aloqa ID tizimi, foydalanuvchi holatidagi stack va eBPF qayta ishga tushirish maromiri uchun umumiy), `hio_h3` (HTTP/3 va QPACK), `hio_cert` (yadroli dinamik sertifikatalar keshi) va `hio_cert_trait` (sertifikatlarni yuklash shartnomasi).

8. Faasad qatlami: `hio_macro` (toza standart kutubxonali, bog'liqsiz protseduraviy makrolar) va ustsavi statik yig'ilish faasadi `hio` (paket nomi va kutubxona nomi ikkalasi ham `hio`, ichki sozlash va ulanish belgilari `#[doc(hidden)]` orqali yashirilgan).
9. Baholash to'plami: `hio_bench` (runtime'lararo samaradorlik me'yori) va `hio_bench_mem` (ajratilgan jarayonda bo'sh ulanishlarning xotira isboti).

RPC yadrosi, qurilma Cookie lari va tasdiqlash raqamlarini ajratib olish mexanizmi, shuningdek, makrosiz kod generatori alohida [hix](https://atomgit.com/net3/hix) repozitoriyiga ajratilgan (`hix`, `hix_cookie`, `hix_captcha`, `higen`), brauzer ish vaqti `@i18n.site/icode` da joylashgan. Ikkala repozitoriyni ham manbadan qurishda `hix` ni shu repozitoriyning yuqori darajali katalogida (`../hix`) tekshirib olish kerak; faqat chop etilgan crate lardan foydalanilganda ish vaqti versiyaga koʻra bogʻlanadi, manba kodlarini tekshirib olish shart emas.

## Ishlatish va interfeyslar

Vazifalarni ajratish va arxitektura evolyutsiyasi haqida [issue](https://atomgit.com/anydb/hio/tree/main/issue) bo‘limiga qarang. Fasad paketining paket nomi `hio`, kutubxona nomi esa `hio`.

Fasad `macro`, `epoll` va `uring` xususiyatlarini standart ravishda yoqadi; quyidagi yadroli misol uchun `req` xususiyatini yoqish kerak (u `tcp`, `dns`, `tls`, `fs` hamda toʻliq `zstd`/`br`/`gzip` siqish xususiyatlarini yashirin oʻz ichiga oladi), koʻp yadroli misol uchun esa `tcp` xususiyatini yoqish kerak.

`srv` yoki `req` yoqilganda fasad standart ravishda uch algoritmni ketma-ket siqishni amalga oshiradi; bitta algoritmni saqlab qolish uchun `compress-zstd`, `compress-br` yoki `compress-gzip` boʻlimlari ishlatiladi. Faqat kelishuv va shartнома kerak boʻlib, hech qanday kodlash-koddan chiqarish ishlab chiqaruvchisi bogʻlanmasa, `compress` dan foydalaning.

Fasad shuningdek `hio::slab` umumiy slot jadvali, `hio::http` satri formatlari grammatikasi va kodlash-koddan chiqarish vositalari, `hio::compress` kontent kodlash shartnomasi (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` hamda har bir algoritm sozlamalari) va `hio::mock` aniq test orqa tizimini ochiq koʻrsatadi. Protokol amalga oshirilishlari va testlarni pastdagi paketlarga toʻgʻridan-toʻgʻri bogʻlanmasdan bevosita qayta ishlatish mumkin.

Bir yadro uchun minimal ishlatish namunasi:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Klien yaratish va HTTPS so'rovini yuborish, to'liq javob telenini o'qish
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Qulay interfeys

`hio::tcp` fasadiga joriy yadro asosidagi qulay funksiyalar qo'shildi, shuning bilan `NetCore` ni qo'lda yaratish shart emas:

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

- `listen` / `listen_reused`: joriy runtime yadrosida kuzatuv manzilini bog'lash, ikkinchisi manzil qayta ishlatishni yoqadi.
- `connect`: sonli manzilga ulanish.
- `connect_host` (`dns` xususiyati kerak): IP literal to'g'ridan-to'g'ri ulanish; domen nomi A/AAAA almashinib yechiladi va har bir manzil uchun suriluvchi peshqarmonlik, buzilgan oila yoki o'lik manzil atigi bitta RTT ning bir qismini yo'qotadi.
- `hio::current_resolver` / `hio::try_current_resolver`: joriy yadro ichidagi oqim ichki yechuvchini oladi.

Buffer va fayl qismini qulay interfeyslar:

- `hio::buf::ReadRentExt::append(buf)`: `Vec` ning qolgan sig'imiga to'g'ridan-to'g'ri o'qish va uzunlikni kengaytirish, bo'sh sig'im nolga teng bo'lsa `Ok(0)` qaytaradi, o'rtada aloqador ajratishni amalga oshirmaydi.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: ko'rsatilgan joylashgan yozish umumiy qabul qiluvchiga o'tkazildi, backend aniq siljish asosida topshiradi, bir nechta kesishmaydigan oraliklarning yozishlari bir vaqtda harakatda bo'lishi mumkin.

Koʻp yadro simmetrik kuzatuv namunasi (yadro-ora navbat xarajatsiz):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Tinglash manzilini bog'lash va qayta ishlatish
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Boshqariluvchi oyna qabul qilish, keyin o'z holatida yozish (`write` yuklama hajmi bo'yicha avtomatik nol nusxalash)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
