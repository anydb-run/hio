# hio

ລະບົບ runtime ແບບ async ທີ່ໃຊ້ memory ນ້ອຍ ແຕ່ core ໜຶ່ງ ໃຊ້ thread ເລຂາດຽວ ທຸກ platform, ອອກແບບມາສຳລັບ storage engine ແລະ ການສົ່ງຮັບຂໍ້ມູນຜ່ານ network ເຫຼາຍ path.

ແຕ່ລະ execution core ເຄື່ອນໄຫວດ້ວຍຕົນເອງ ຜ່ານ event loop ແລະ memory pool ທີ່ເປັນຂອງຕົນເອງ, hot path ລົບ atomic operations ແລະ lock contention ອອກ, ແລະ ຫຼັງຈາກ peak ຂອງ concurrency ສູງຜ່ານໄປ ຈະຖອຍ physical memory ທີ່ຫວ່າງກັບ OS ດ້ວຍອັດຕະໂນມັດ.

## ການວັດແທກປະສິດທິພາບ

11 ເຄື່ອງຈິງ ສ້າງໂປຣແກມແບບນິ້ມ, ປຽບທຽບເທິເຄື່ອງດຽວກັນກັບ `tokio`, `smol`, `compio`, `monoio` ແລະ ກະບົດສາເຂດຊ່ອງທາງ, ວາງຖັງ, ຄັງຂໍ້ມູນບາຍຕ່າງໆ, ຈັບກວດ Linux (x86_64, aarch64), macOS ແລະ Windows, ລວມ 103 ສະຖານທີ່ປຽບທຽບໄດ້. ອັດຕາເສີມຄວາມໄວມາດຕະຖືມູນເຊີໂມເຕຣກຂອງທຸກສະຖານທີ່ແມ່ນ ×1.4 (ໃຫຍ່ກວ່າ 1 ໝາຍເຫດວ່າ hio ໄວກວ່າ):

| ຫ້ອຍພື້ນທິ | ຈຳນວນເຄື່ອງ | ຄ່າມັດລຸນກະເພນີອັດຕາເລັດທັນທ້າຍ |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

ການປະສານພື້ນຖານ (×6.6), ການແກ້ໄຂຊື່ໂດເມນ (×4.4), ໂຕຈັບເວລາ (×3.8), ສີໂງ (×3) ແລະ ການສ້າງທາສກ໌ (×2.6) ນຳໜ້າ, ຊ່ອງທາງ, ເຄືອຂ່າຍ ແລະ ລູກຄ້າການຂໍ້ມູນ ໄດ້ທົບທຽບກັບຄ່າມາດຕະຖານແລ້ວ (×1), ມີພຽງຕາຕະລາງຊ່ອງ (×0.7) ທີ່ຍັງຕາຍຫຼັງ, ຂໍ້ປັບປຸງຖືກບັນທຶກໄວ້ໃນ [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). ການສະຫຼຸບແບ່ງປະເພດ, ການປຽບທຽບຕາມແຕ່ລະສະຖານະການ ແລະ ລາຍລະອຽດແຕ່ລະໜ່ວຍ ເບິ່ງໄດ້ທີ່ [ລາຍງານການປະເມີນ](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## ຂໍ້ເດັ່ນ

- ແຈຣະຈາຍແຍກນິວເຄຼຍ: ຕົ້ນຫົວຈັງຫວະຕຳນອງຕົ້ນຕາ 56 ເບີດ, ເຮືອນພ້ອມຕັ້ງໄວ 2 KB ເຊື່ອມຕໍ່ກັບ ຮຸ້ງແຖບລະເມີດ overflow, ເຮືອນເວລາແຍກຂັ້ນລະຍະພອດ 4 KB, ມີມອຣີພື້ນຖານແຍກນິວເຄຼຍຕ່ຳກວ່າ 64 KB, ເສັ້ນທາງຮ້ອນມີແອັດຕາການກຳນົດສ່ວນສູນ.
- ການກູ້ຄືນໜ້າຈຳແບບຟີຊິກ: ຕາຕະລາງຊ່ອງ bitmap ສອງຊັ້ນຂອງໜ້າຈຳຍ່ອຍ 4 KB ພ້ອມ `PagedGenSlab` ທີ່ບໍ່ມີ tag ກວດກາ ເຮັດວຽກຮ່ວມກັບຂອບເຂດລຸ່ມຂອງຍຸກແບບເພີ່ມຂຶ້ນຕາມລຳດັບເພື່ອປ້ອງກັນການຮັບຮູ້ຜິດ, ກອງບັບເຟີຈັດຂະໜາດໜ້າຈຳຫ້າລະດັບຄືນຄ້າງໜ່ວຍຈຳແບບຟີຊິກໂດຍອັດຕະໂນມັດຕາມລະດັບນ້ຳແບບເລື່ອນ; ເຮັດວຽກຮ່ວມກັບໂມດູນ `idle` ຂອງ `hio_tcp`, ເຊື່ອມຕໍ່ TCP ທີ່ບໍ່ໄດ້ໃຊ້ງານ 20,000 ເສັ້ນໃນ Linux ໃຊ້ heap ພຽງ 15 ໄບຕ໌ຕໍ່ເສັ້ນ (ໜ່ວຍຈຳ heap ທັງໝົດ 311.2 KiB, ເບິ່ງລາຍລະອຽດທີ່ [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) ແລະ [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- ດີໄວເຈີ native ທົ່ວພລາດຟອມ: Linux ໃນເຄີນເນີວທັນສະໄໝ (5.1+) ໃຊ້ `io_uring` ໂດຍອັດຕະໂນມັດ ແລະ ຮັກສາ kernel offload, ເມື່ອເຄີນເນີວເກົ່າ ຫຼື ໃນ container ທີ່ຖືກຈຳກັດ ຈະກັບຄືນໄປໃຊ້ `epoll` ອັດຕະໂນມັດ, ສາມາດຊີ້ບອກໄດ້ຜ່ານ `RuntimeBuilder::backend` / `Backend` ຫຼື `HIO_LINUX_BACKEND`, ແລະ ກວດສອບ backend ທີ່ໃຊ້ຈິງຜ່ານ `Runtime::backend()`; macOS ສະໜັບສະໜູນ QoS ຂອງຕະໜອກໃຫຍ່/ນ້ອຍ ແລະ ເຕືອນ byte ຂອງ event; Windows ອັດສະນະ zero-byte liveness probe ແລະ threadless I/O ring. ແຕ່ລະພລາດຟອມ compile ແຍກຕ່າງຫາກເປັນບາກ.
- ການ tune ຕາມພລາດຟອມຢ່າງທຳເອົາ: ໃນຂະນະ build ຈະ probe ການໃຊ້ພະລັງງານຕ່ຳ, cgroup CPU quota ແລະ NUMA local node, ອັດຕະໂນມັດປ່ຽນໄປໃຊ້ interrupt wait, ເຫຼືອ kernel polling thread ແລະ ລັດແຈ້ງ ring queue ໃນ local node; blocking thread ຈະ degrade ຕາມພລາດຟອມ (macOS background QoS, Windows EcoQoS, Linux ຈຳກັດໃສ່ຊຸດ eff-core), ສາມາດ override ໄດ້ດ້ວຍ `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- ການແບ່ງສ່ວນຄວາມສາມາດແບບຕັ້ງສາກ: ພື້ນຖານເຄືອຂ່າຍ, ການສົ່ງຂໍ້ມູນແບບສະໄຕຣມ, ດາຕາແກຣມ, ຊັອັກເດີ້ໂດເມນທ້ອງຖິ່ນ, ການອ່ານ-ຂຽນໄຟລ໌, ການແກ້ໄຂຊື່ໂດເມນ, ການສົ່ງຂໍ້ມູນແບບເຂົ້າລະຫັດ, ການບີບອັດເນື້ອຫາ ແລະ ການຂໍ້ມູນແບບຮີເຕັກ ເສຍັງຈາກກັນແນ່ນອນ, ເປີດໃຊ້ຄຸນສົມບັດຕາມຄວາມຕ້ອງການ, ໂມດູນທີ່ບໍ່ໄດ້ເປີດໃຊ້ບໍ່ມີຄ່າໃຊ້ຈ່າຍໃນຂັ້ນຕອນແກ້ໄຂ.
- Ownership lease ທ້າງໃຈ: ທຸກ stack ແນໃສ່ ownership lease ແລະ managed window zero-copy model, encrypted stream ໃຊ້ in-place encryption/decryption ທີ່ບໍ່ໃຊ້ dual buffer ແລະ ສະໜັບສະໜຸນ kernel offloading, request engine ໃຊ້ inline site key ແລະ word-width vector scanning.

## ໂຄງໂຄງ package ແບບ layer

ພື້ນທີ່ເຮັດວຽກຖືກແບ່ງເປັນຊັ້ນຕາມທິດທາງຂໍ້ຂຶ້ນຕາມ: ສັນຍາ, ພື້ນຖານ, ພື້ນຖານ POSIX, ພາຍຫຼັງ, ການຈັດສັນ, ຂອບເຂດ ແລະ ໂປຣໂຕຄອນ, ແອັບພລິເຄຊັນ, ໜ້າສຳຜັດ, ນອກຈາກນີ້ຍັງມີຊຸດການປະເມີນທີ່ໃຊ້ຮ່ວມກັນລະຫວ່າງຮັນໄທມ. ແຕ່ລະຊັ້ນອາໄສພຽງຊັ້ນທີ່ຢູ່ລຸ່ມເທົ່ານັ້ນ, ສະມາຊິກສາມາດປ່ອຍອອກໄດ້ແບບເອກະລາດ.

1. Contract layer: `hio_trait` (buffer decomposition protocol, hardware topology, cross-core wake-up ແລະ orthogonal driver traits).
2. Base layer: `hio_slab` (intrusive linked list ແລະ micro-page slot table), `hio_buf` (raw pointer decomposition, non-atomic slice buffer, five-tier memory pool ແລະ general stream combinators), `hio_queue` (cross-process lock-free shared memory ring, sequence lock slot table ແລະ address wait synchronization).
3. ຫ້ອຍພື້ນ POSIX: `hio_posix` (ຫ້ອຍພື້ນ POSIX ທີ່ຫ້ອຍພື້ນ Linux ແລະ macOS ສືບຕໍ່ໃຊ້ພ້ອມກັນ), `hio_linux_sys` (ມື່ອຍໂຕພື້ນທິເຄື່ອງສາຍເຄື່ອງມືທີ່ຫ້ອຍພື້ນ Linux ທັງ 2 ຈຸດກາງເຫືອຂຶ້ນໃຊ້ພ້ອມກັນ), `hio_fsblock` (ມື່ອຍໂຕເທັກໂນໂລຈີຈາມບໍ່ບັອດ, ສ້າງການແທນຈາມໂຕ ຜ່ານ `fs_driver_impl!`), `hio_reactor` (ມື່ອຍໂຕພື້ນພ້ອມກັນຂອງຫ້ອຍພື້ນ POSIX ທັງ 2, ສ້າງການແທນໂຕເມັດສອກ ຜ່ານ `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` ແລະ `uds_driver_impl!`).
4. ຫ້ອຍພື້ນຕັ້ງແຖບ: `hio_uring` (ເຊື່ອມຕໍ່ກັບໜຽວ `io_uring` ຍ້ອນຕໍ່ໄປບໍ່ມີຫ້ອຍພື້ນພ້ອມ, ຫ້ອຍພື້ນຫຼາຍ shot ໃຊ້ມື່ອຍໂຕປັບຕັ້ງ `multishot` ພ້ອມກັນ), `hio_linux` (ປັບ `io_uring` ແລະ `epoll` ດ້ວຍຕົນເອງ), `hio_epoll`, `hio_mac`, `hio_win`, ຫ້ອຍພື້ນປັບພັດທະນາແບບຄ້ອມເທືອນ `hio_mock` ແລະ ຫ້ອຍພື້ນເທົ່າໜ້າ `hio_bare`. ໂຕເມັດສອກ ແລະ ຈາມໂຕຂອງ `hio_epoll` ແລະ `hio_mac` ສ້າງໂດຍມື່ອຍໂຕເມືອງຂອງຫ້ອຍພື້ນ, ສືບສະຖິດພຽງແຕ່ຫ້ອຍພື້ນຂອງເຕົາຕອນ, ຫ້ອຍພື້ນຕັ້ງແຖບ ແລະ ສືນສືນສ່ວນສື່ຂອງເຄື່ອງ.
5. Scheduling layer: `hio_exec` (single-core event loop ແລະ lazy-start blocking pool), `hio_sync` (stack-inline zero-heap-allocation synchronization primitives), `hio_mesh` (lazy-allocated cross-core channel mesh on demand), `hio_chan` (blocking ແລະ async lock-free channels).
6. ຊັ້ນໂດເມນ ແລະ ໂປຣໂຕຄອນ: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` ແລະ `hio_req`, ພ້ອມທັງ `hio_http_base` ທີ່ລູກຄ້າ ແລະ ເຊີບເວີໃຊ້ຮ່ວມກັນ (ໄພວິຍະໄທຟີລຖ້ທີ່ HTTP/1.1, HTTP/2 ແລະ HTTP/3 ໃຊ້ຮ່ວມກັນ, Huffman ແລະ ຈຳນວນບົກແບບບູລິມະສິດ), `hio_compress` (ການເຈລະຈາ `Accept-Encoding` ຕາມ RFC 9110, ສັນຍາການເຂົ້າ-ແກ້ໄຂລະຫັດທີ່ບໍ່ໃຊ້ `dyn` ແລະ ການຖ່າຍ Zstandard/Brotli/gzip), `hio_h2` (HPACK, ການເຂົ້າ-ແກ້ໄຂເຟຣມຕາມ RFC 9113 ແລະ ເປື່ອຍຂ່າວຍຸກໃນຄອບໂຄຣດຽວ) ແລະ `hio_http1` (ການສະແກນໄບຕ໌ຄວບຄຸມດ້ວຍ SIMD, ຕາຕະລາງ token ຕາມ RFC 9110, ການແບ່ງແຖວຟີລຖ້, ໜ້າຕ່າງການອ່ານລ່ວງໜ້າ ແລະ ການແກ້ໄຂ chunked).
7. ຊັ້ນແອັບພລິເຄຊັນ: `hio_srv` (ເຊີບເວີ HTTP/1.1, HTTP/2 ແລະ HTTP/3), `hio_srv_mw` (ມິດເວີ HTTP ສາກົນ: IP ຂອງລູກຄ້າທີ່ໄວ້ວາງໃຈ, CORS, ຂໍ້ຈຳກັດຂະໜາດຮ່າງຂໍ້ມູນ ແລະ ເວລາທີ່ໃຊ້ໃນການຂໍ້ມູນ), `hio_restart` (ການຮັບສົ່ງການຟັງໂດຍບໍ່ມີການຂັດຈັງຫວະ ແລະ ການຈັດສາຍດ້ວຍ eBPF), `hio_quic` (ການສົ່ງຂໍ້ມູນ QUIC), `hio_quic_dcid` (ໂຄງສ້າງ QUIC Target Connection ID, ສຳລັບໃຊ້ຮ່ວມລະຫວ່າງສະເຕັກຜູ້ໃຊ້ ແລະ ການຈັດສາຍໃໝ່ດ້ວຍ eBPF), `hio_h3` (HTTP/3 ແລະ QPACK), `hio_cert` (ກອງສຳເນີນໂປຣໂຕຄອນໄບນາມິກໃນຄອບໂຄຣດຽວ) ແລະ `hio_cert_trait` (ສັນຍາການໂຫຼດໂປຣໂຕຄອນ).

8. ຊັ້ນໜ້າສຳຜັດ: `hio_macro` (ໂມໂຄແບບໂປຣເຊດສັນທີ່ບໍ່ມີຂໍ້ຂຶ້ນຕາມ ແລະ ໃຊ້ພຽງຫໍ່ເລີ່ມຕົ້ນມາດຕະຖານ) ແລະ ໜ້າສຳຜັດການຕໍ່ເຊື່ອມແບບສະຖິດຊັ້ນເທິງ `hio` (ທັງຊື່ພາກສ່ວນ ແລະ ຊື່ຫໍ່ເລີ່ມຕົ້ນແມ່ນ `hio`, ການປັບແຕ່ງພາຍໃນ ແລະ ເຄື່ອງໝາຍການເຊື່ອມຕໍ່ຖືກປິດໄວ້ດ້ວຍ `#[doc(hidden)]`).
9. ຊຸດຕະກຳ: `hio_bench` (ລັດັ່ງປະສິດທິພາບລັບ runtime ກ່າວ) ແລະ `hio_bench_mem` (ການພິສູດເຄື່ອນໄຫວສະຖານທີ່ເນື້ອຕໍ່ຫຼາຍເວລາໃນເປີດແຍກ).

ແກນ RPC, ອຸປະກອນ Cookie ແລະ ໜ່ວຍດຶງ CAPTCHA, ພ້ອມທັງໂຕສ້າງໂຄດແບບບໍ່ໃຊ້ໂມໂຄ ຖືກແຍກໄປໄວ້ໃນຣີໂພຊິໂຕເອກະລາດ [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`), runtime ຂອງເບຣົາເຊີຢູ່ທີ່ `@i18n.site/icode`. ເມື່ອສ້າງທັງສອງຣີໂພຊິໂຕຈາກຊອບແວແຫຼ່ງ, ຕ້ອງ checkout `hix` ໄປໄວ້ໃນໄດເຣັກທໍຣີ້ດຽວກັນກັບຣີໂພຊິໂຕນີ້ (`../hix`); ຫາກພຽງແຕ່ນຳໃຊ້ crate ທີ່ໄດ້ປ່ອຍອອກແລ້ວ, ໃຫ້ອາໄສ runtime ນີ້ຕາມເວີຊັນ ໂດຍບໍ່ຈຳເປັນຕ້ອງ checkout ຊອບແວແຫຼ່ງ.

## ການໃຊ້ ແລະ interface

ການແບ່ງງານ ແລະ ການພັດທະນາສະບາຍກຽນ ເບິ່ງ [issue](https://atomgit.com/anydb/hio/tree/main/issue). ຊື່ໂປແກກຂອງໂປແກກເຝາເຊັດ ແມ່ນ `hio`, ຊື່ລັບຣາຣີ ແມ່ນ `hio`.

ໜ້າປະຕູເປີດໃຊ້ `macro`, `epoll`, `uring` ໂດຍປົກກະຕິ; ຕົວຢ່າງແບບຄອບໂຄຣດຽວດ້ານລຸ່ມຈຳເປັນຕ້ອງເປີດໃຊ້ຄຸນສົມບັດ `req` (ເຊິ່ງຈະນຳເອົາ `tcp`, `dns`, `tls`, `fs` ແລະ ການບີບອັດ `zstd`/`br`/`gzip` ທັງໝົດເຂົ້າມາໂດຍອັດຕະໂນມັດ), ຕົວຢ່າງແບບຫຼາຍຄອບໂຄຣຈຳເປັນຕ້ອງເປີດໃຊ້ `tcp`.

ເມື່ອເປີດໃຊ້ `srv` ຫຼື `req`, ໜ້າປະຕູຈະເຊື່ອມຕໍ່ການບີບອັດສາມວິທີເປັນລຳດັບໂດຍປົກກະຕິ; ຫາກຕ້ອງການເກັບໄວ້ພຽງວິທີດຽວ ສາມາດໃຊ້ສະໄລຊ໌ `compress-zstd`, `compress-br` ຫຼື `compress-gzip`, ຫາກຕ້ອງການພຽງການເຈລະຈາ ແລະ ສັນຍາ (ບໍ່ເຊື່ອມຕໍ່ໜ່ວຍເຂົ້າ-ແກ້ໄຂລະຫັດໃດໆ) ໃຫ້ໃຊ້ `compress`.

ໜ້າປະຕູຍັງເປີດໃຊ້ `hio::slab` ຕາຕະລາງຊ່ອງສາກົນ, `hio::http` ໄພວິຍະໄທ wire format ແລະ ການເຂົ້າ-ແກ້ໄຂລະຫັດ, `hio::compress` ສັນຍາການເຂົ້າລະຫັດເນື້ອຫາ (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` ແລະ ການຕັ້ງຄ່າຂອງແຕ່ລະວິທີ), `hio::mock` ໜ່ວຍທົດສອບແບບກຳນົດຜົນໄດ້ຢ່າງແນ່ນອນ, ການຖ່າຍໂປຣໂຕຄອນ ແລະ ການທົດສອບສາມາດນຳໃຊ້ຊ້ຳໄດ້ໂດຍກົງ ໂດຍບໍ່ຈຳເປັນຕ້ອງເຊື່ອມຕໍ່ກັບ package ຊັ້ນລຸ່ມໂດຍກົງ.

ຕົວຢ່າງ run ແບບ minimal ເລຂາດຽວ core:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // ສ້າງຄລາຍເນີ້ນ ແລະ ສົ່ງຄຳຮ້ອງ HTTPS, ຕາຍຕັ້ງກະທານສະເປສຸດທິ
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### ໜ້າສຳຜັດທີ່ສະດວກໃຊ້

ແປ້ງໜ້າ `hio::tcp` ເພີ່ມຟັງຊັນສະດວກເພັດ ໃສ່ແກ່ກ runtime ແປ່ ບໍ່ຕ້ອງສ້າງ `NetCore` ໂດຍມື:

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

- `listen` / `listen_reused`: ເຊື່ອມລູກທີມຢູ່ແກ່ກ runtime ແປ່, ທີ່ສຸດເປີດການນຳໃຊ້ຮ້ອນລູກທີມ.
- `connect`: ເຊື່ອມຕໍ່ລູກທີມຈຳນວນ.
- `connect_host` (ຕ້ອງໃຊ້ຄຸນສົມບັດ `dns`): ເຊື່ອມຕໍ່ໂດຍກົງດ້ວຍ IP ໃນຮູບແບບຕົວເລກ; ສຳລັບຊື່ໂດເມນຈະແກ້ໄຂແບບສະຫຼັບກັນລະຫວ່າງ A/AAAA ແລະ ລຸ້ນແຂ່ງກັບທຸກທີ່ຢູ່ໂດຍຈັດເວລາໃຫ້ຫ່າງກັນ, ທີ່ຢູ່ທີ່ບໍ່ດີ ຫຼື ທີ່ຢູ່ທີ່ຕາຍໄປແລ້ວສູນເສຍພຽງສ່ວນນ້ອຍຂອງ RTT ໜຶ່ງເທົ່ານັ້ນ.
- `hio::current_resolver` / `hio::try_current_resolver`: ຮັບເອົາໂຕແກ້ໄຂທີ່ຢູ່ໃນເທຣດຂອງຄອບເຄື່ອງປັດຈຸບັນ.

ໜ້າສຳຜັດທີ່ສະດວກໃຊ້ທາງດ້ານບັບເຟີ ແລະ ເຟລ໌:

- `hio::buf::ReadRentExt::append(buf)`: ຄອບໂດຍກົງເຂົ້າໃນບົວທຽນຂອງ `Vec` ແລະ ປັບພາກຕັ້ງ, ບົວທຽນເປັນສູນຄືນ `Ok(0)`, ບໍ່ເກີດການຈັດຖາວະກາງ.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: ຍັງຢູ່ຈຸດປັບໃຫ້ເປັນຜູ້ຮັບປະກອບ, ແປ້ງຫຼັງນຳສົ່ງຕາມຄ່າປັບໂດຍກົງ, ຍັງໃນເຂດບໍ່ເຊື່ອມໂທດຫຼາຍຕາມກັນໄດ້ຢູ່ໃນກາງໂດຍໄວ.

ຕົວຢ່າງ listen ແບບ symmetric ເຫຼາຍ core (zero cross-core queue overhead):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // ປັບແລະຟື່ນໃຊ້ທີ່ຢູ່ຝັນ
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // ຮັບຂໍ້ຄວາມຜ່ານໜ້າຕ່າງທີ່ຈັດການໃຫ້, ແລ້ວຂຽນກັບຄືນໃນຮູບແບບເດີມ (`write` ຈະປັບຕົວເພື່ອບໍ່ກັບຄັອບີ້ຕາມຂະໜາດຂອງພາກສ່ວນຂໍ້ມູນ)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
