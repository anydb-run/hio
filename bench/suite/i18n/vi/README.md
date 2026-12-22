# hio_bench

Bộ công cụ đánh giá chuẩn đa thời gian chạy cho thành phần hio. Các nhóm đánh giá chuẩn `buf`, `slab`, `queue`, `spawn` (bao gồm đánh thức lưới đa nhân và giải tải chặn), `timer`, `sync`, `signal`, `chan`, `net`, `fs`, `req`, `tls`, `dns`, `mock` đều đã được tích hợp triển khai hio, so sánh trên cùng máy với đối thủ cạnh tranh.

Mỗi máy chủ đích đều chạy nguyên bản trên phần cứng thật, không sử dụng trình mô phỏng dị cấu: máy chủ có khả năng biên dịch sẽ biên dịch và chạy ngay trên máy; thiết bị chỉ chạy với `build: false` (chẳng hạn `6t`) được biên dịch chéo trên máy build do `build.js` chỉ định, sau đó sản phẩm được phân phối tới phần cứng thật và chạy nguyên bản. Kết quả được thu hồi theo từng máy chủ dưới dạng JSON, kiểm tra fingerprint xác định khi hợp nhất, rồi cuối cùng kết xuất thành chương hiệu năng trong tài liệu.

${ ./bench/overview.md }

## Công bằng và siêu dữ liệu

Mỗi dòng kết quả đều kèm `meta`: phiên bản thư viện triển khai, feature biên dịch, số luồng runtime, reactor sự kiện tầng dưới (`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), có dùng Direct I/O hay không, có dùng SIMD hay không, lý do bỏ qua, cùng bản tóm tắt `meta.profile` về mức phần cứng thực sự có hiệu lực trong runtime `hio`.

Nếu kernel của máy chủ Linux không hỗ trợ `io_uring` (chẳng hạn Linux 4.9 trên `6t`), mọi kịch bản `hio` đều chạy thông qua fallback `epoll` tự động; `compio` và `monoio` được bỏ qua trên máy chủ đó mà không làm thay đổi fingerprint của Linux. Các dòng bị bỏ qua không bị ngụy trang thành 0; JSON thô chứa `meta.skip_reason`; bảng chi tiết chỉ liệt kê các dòng thực sự đo được, còn các dòng bị bỏ qua không tham gia tổng hợp. Lỗi chỉ xuất hiện trong lúc chạy cũng chỉ làm mất một dòng: khi test case phát sinh lỗi trong luồng đo (ví dụ kernel từ chối socket), framework benchmark sẽ bắt panic này, đánh dấu toàn bộ dòng là đã bỏ qua kèm lý do, các dòng còn lại tiếp tục đo đến hết, nhờ đó việc thu thập trên nhiều máy chủ không bị vô hiệu chỉ vì một vấn đề môi trường cục bộ.

Các dòng Direct I/O kiểm tra thực tế thư mục đích trong giai đoạn đăng ký: thư mục do `HIO_BENCH_DIRECT_DIR` chỉ định được ưu tiên và dùng độc quyền; nếu chưa thiết lập, hệ thống lần lượt thăm dò thư mục tạm của hệ thống, `/var/tmp` và thư mục hiện tại; chỉ cần một trong `O_DIRECT` (Linux)/`F_NOCACHE` (macOS)/`FILE_FLAG_NO_BUFFERING` (Windows) thất bại thì dòng sẽ bị bỏ qua, tuyệt đối không âm thầm fallback về page cache rồi vẫn gắn nhãn `direct = true`. Trường `reactor` của `compio` trên Linux được ghi là `io_uring`.

`meta.profile` ghi lại giá trị thực tế có hiệu lực mà `Runtime::profile()` và `Runtime::cap()` báo cáo, `preset` ghi riêng hạng được yêu cầu. Các trường bao gồm `preset` (`balanced` / `latency` / `throughput` / `low_memory`), `page_byte` và `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode` và `poll_us`, `net_busy_poll_us`, `napi`, cùng các bit khả năng `cap_sqpoll` / `cap_iopoll` / `cap_napi`. `SqPoll` / `IoPoll` / NAPI bị kernel từ chối hoặc hạ xuống sẽ xuất hiện với `interrupt` và `napi = false` sau khi lùi về, không ghi giá trị yêu cầu thành sự thật.

Trong cùng một máy, trước tiên hệ số tăng tốc được tính trong các nhóm có `direct`, số luồng, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, bit năng lực, `sq_cap` và `max_blocking` hoàn toàn giống nhau; cấm đưa các dòng Direct I/O và page cache, đơn luồng và đa luồng, hoặc các dòng thuộc mức phần cứng khác nhau vào cùng một phép tính trung bình.

Khi tổng hợp liên máy chủ, dữ liệu tiếp tục được gộp theo khóa ý định không phụ thuộc máy chủ (kịch bản, `direct`, số luồng, `preset`, chính sách polling, NAPI và bit năng lực); `page_byte`, `sq_cap`, `max_blocking` chỉ có hiệu lực trong khóa công bằng theo máy cục bộ. Vì vậy, ngay cả khi kích thước trang hoặc độ sâu vòng khác nhau giữa các máy chủ, dữ liệu vẫn có thể được tổng hợp thành một giá trị trung bình hình học mà không bị chia thành nhiều nhóm không thể gộp chung. Các dòng đối thủ không có `profile` sử dụng cách nhóm của dòng `hio` mặc định trong cùng kịch bản để đảm bảo nhóm đối chứng vẫn hợp lệ; cache lịch sử hoàn toàn không có `meta` được xếp riêng vào nhóm dữ liệu cũ, không tính chung với bất kỳ mức cấu hình thực đo nào. `reqwest` và `hyper` mỗi bên là một dòng độc lập, không hợp nhất thành cùng một client tầng cao/tầng thấp. Chi tiết thô giữ lại toàn bộ các dòng và metadata để thuận tiện kiểm tra lại theo điều kiện.

### Hạng phần cứng và đối chứng NAPI

`net/tcp_echo_64b` ngoài dòng `hio` mặc định, còn đăng ký thêm ba dòng đối chiếu phân cấp hiển thị và một dòng đối chiếu NAPI, tất cả dùng hậu tố triển khai độc lập, nên ID và ngữ nghĩa dòng mặc định hiện có không thay đổi, cũng không vào trung bình mặc định:

- `hio-latency`: `.preset(ProfilePreset::Latency)`, rút ngắn độ dài tick bánh xe thời gian và thắt chặt ngân sách in-flight; preset không suy ra chế độ polling.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, tăng chiều sâu ring và mở rộng ngân sách đang đi.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, thu hẹp chiều sâu ring và trần pool blocking.
- `hio-napi`: đọc mức cấu hình của runtime thăm dò, đặt `napi = true` và cung cấp ngân sách busy-poll cho socket, sau đó trình điều khiển đăng ký NAPI khi build thực tế. Chỉ đo trên Linux và khi kernel chấp nhận đăng ký (`Runtime::profile().napi` có giá trị đúng); nếu không, dòng đó ghi lý do bằng `meta.skip_reason` và không xuất hiện trong bảng chi tiết.

Các dòng đối chiếu nêu trên hiển thị song song với dòng `hio` mặc định trong bảng chi tiết; trung bình hình học phần tổng quan chỉ thống kê dòng mặc định cùng nhóm với đối thủ cạnh tranh, dòng phân cấp và NAPI không bị trộn vào trung bình mặc định.

Tổng quan trước tiên đưa ra hệ số tăng tốc trung bình hình học cho toàn bộ kịch bản và phân loại có thể so sánh, sau đó liệt kê theo từng kịch bản triển khai hio nhanh nhất, đối thủ tốt nhất và thời gian trung vị của cả hai. Kết quả chỉ một máy chủ được ghi rõ máy đo, không giả là tổng hợp đa máy.

NAPI bị tắt theo mặc định và mức cấu hình được chỉ định tường minh cũng chỉ tác động tới các dòng đối chiếu; `RuntimeBuilder::new()` mặc định vẫn dùng mức `Balanced`. Việc thêm dòng đối chiếu sẽ làm thay đổi fingerprint của registry, vì vậy khi hợp nhất kết quả phải chạy lại toàn bộ trên mọi máy chủ với cùng một bản build.

## Kịch bản

- `buf`: phân bổ/thả (bốn mức 64B～1MB), clone handle, view vùng, ghi lấp đầy. `hio_buf` so với `Vec` và `bytes`. Phân bổ, lấy pool, view vùng và clone handle của `bytes`/`hio_buf` đều không di chuyển byte, chỉ báo số thao tác mỗi giây; chỉ sao chép khối của `Vec` và ghi lấp đầy báo tốc độ byte.
- `slab`: đăng ký/giải đăng ký slot và tìm kiếm khóa nóng. `Slab` dày đặc của `hio_slab` so với `slab` không kiểm tra thế hệ; `GenSlab` có thế hệ và `PagedSlab` dạng trang đối chiếu riêng với `slotmap` cũng kiểm tra thế hệ, chi phí riêng của lớp bảo vệ và cái giá đối thủ trả cho an toàn thế hệ được tách rõ.
- `queue`: round-trip đơn luồng, một producer một consumer liên lõi và fan-out bốn producer bốn consumer. `SpscRing`, `MpmcRing`, `OneSpsc` có dung lượng 1024 được so sánh với `ArrayQueue` của `crossbeam-queue`; vòng một producer một consumer còn được đối chiếu với `rtrb`; `SpscSeg`, `MpmcSeg` phân đoạn không giới hạn được so sánh với `SegQueue`. Mỗi batch của kịch bản liên lõi gồm 65536 message và được tính giờ theo batch cố định; thời gian một lần và độ trễ đuôi trong bảng đều là thời gian của batch đó, throughput đã được quy đổi thành số message mỗi giây. Các batch liên lõi chỉ gửi tác vụ vào pool worker thường trực, không tạo lại luồng.
- `spawn`: tạo và join tác vụ rỗng, round-trip nhường lượt, tạo hàng loạt 64 tác vụ, đánh thức từ xa dạng lưới liên lõi, offload tác vụ chặn đơn lẻ và 64 tác vụ chặn đồng thời. `hio_exec` được so sánh với `tokio` (đơn luồng và đa luồng), `smol`, `compio`, ngoài ra còn có `monoio` trên Linux; `spawn/remote_wake` do `hio_mesh::Sharded` phân phối luân phiên giữa bốn shard thường trực; `spawn/blocking_round` và `spawn/blocking_batch64` dùng `hio_exec::spawn_blocking` để so sánh với `tokio::task::spawn_blocking`, cả hai phía đều giữ độ rộng pool chặn mặc định của runtime (giới hạn trên mặc định của hio là 16, mặc định của tokio là 512). Dòng `tokio` đa luồng dùng `tokio::spawn` để thực sự đưa các tác vụ hàng loạt tới các luồng worker work-stealing, thay vì quay vòng vô ích trên `LocalSet`.
- `timer`: hủy sleep sau khi thiết lập, hàng loạt sleep đồng thời quy mô nghìn đến hạn và fast path timeout cho request đã sẵn sàng. Kịch bản đồng hồ ảo (`timer/fire_batch_virtual`, hio và tokio với thời gian bị tạm dừng) và kịch bản đồng hồ thực (`timer/fire_batch`, các runtime còn lại) sử dụng ID kịch bản khác nhau nên báo cáo không đưa hai loại đồng hồ vào cùng một phép so sánh; số lượng batch `Work::Op` của mỗi kịch bản (số batch × mức đồng thời) được giữ nhất quán trên toàn bộ runtime.
- `sync`: mutex không tranh, đọc chia sẻ và ghi độc quyền của rwlock, semaphore, oneshot, mpsc có giới hạn, ping-pong thông báo. `hio_sync` và `tokio::sync` mỗi bên ghép runtime riêng, so sánh cùng stack.
- `signal`: mỗi vòng gửi một tín hiệu cho chính mình và chờ giao, đo đường kernel giao cùng runtime đánh thức. `hio_signal` dùng `SIGUSR1`, `tokio::signal` dùng `SIGUSR2`, hai bộ handler có thể đồng tồn trong cùng tiến trình; chỉ Unix đăng ký kịch bản này.
- `chan`: ma trận chặn đầy đủ và ma trận bất đồng bộ trên cùng stack.
  - Ma trận chặn: dung lượng 1, giới hạn 100 và không giới hạn, bao phủ `spsc`, `mpsc` (1/2/4/8/16 producer) và `mpmc` (fan-out đối xứng 2/4/8/16), ngoài ra còn có `select` (luân phiên/ngẫu nhiên/thiên lệch), ghép kênh có trọng số (`multiplex`), wait group và `oneshot` bất đồng bộ.
  - Các đối thủ: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; tất cả đều đã được tích hợp với `hio_chan`. Producer/consumer của các batch chặn nằm thường trực trong pool worker cấp tiến trình; trong mỗi batch chỉ gửi tác vụ vào pool.
  - Ma trận bất đồng bộ `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, cùng các dòng park có dung lượng 1 là `rt_spsc_park`, `rt_mpsc4_park` và các dòng đối chứng bắt buộc bất đối xứng `rt_spsc_park_asym`, `rt_mpsc4_park_asym` (tên triển khai `hio-chan-asym`), cùng đối chứng SC bắt buộc cho các dòng throughput là `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc` (tên triển khai `hio-chan-sc`).
  - Quy tắc chọn cạnh: khi dung lượng `<= 256`, `bounded_async` mặc định dùng SC đối xứng; hàng dừng `_asym` đối chiếu buộc phía bên kia; `./tool/benchGuard.js` dùng tỷ số trung vị của hai nhóm để đặt ngưỡng hồi quy. `rt_select4_typed_rr` và `rt_select4_rr` cùng giao thức cùng tham số, chỉ thay selector bằng `TypedSelect` (vỏ kiểu đồng dạng của `Select`), để xác nhận vỏ kiểu không thêm chi phí; `rt_*_local_b100` dùng endpoint cục bộ `!Send`, chỉ đăng ký trên `HioCore` đơn luồng.
  - Quy cách đối chiếu với các đối thủ: endpoint bất đồng bộ của `hio_chan` chạy trên `hio_exec`, `select` dùng `SelectMode::Rr`, `multiplex` dùng `Multiplex` với bốn ring độc lập, `oneshot` dùng triển khai nguyên bản; spsc/mpsc của `tokio` dùng `tokio::sync::mpsc`, cả `rt_select4_rr` và `rt_multiplex4` đều dùng `tokio::select!` xoay vòng điểm bắt đầu trên bốn channel độc lập (an toàn khi hủy, không mất message), `rt_oneshot` dùng `tokio::sync::oneshot`, còn `rt_mpmc4_b100` bị bỏ qua vì đầu nhận mpsc không thể clone; `async-channel`, `kanal` và `crossfire` không có select/multiplex bất đồng bộ bốn đường nguyên bản nên các dòng tương ứng dùng `select` công bằng có khả năng thực sự tạm dừng, `rt_oneshot` được điều khiển bởi một tác vụ gửi độc lập để đầu nhận tạm dừng, còn oneshot của `async-channel`/`kanal` dùng `bounded(1)` để mô phỏng một lần bàn giao.
- `net`: các kịch bản TCP loopback, UDP và Unix domain.
  - Các kịch bản: echo 64B, echo đồng thời trên 64 kết nối, proxy tầng 4 4KiB, luồng pipeline 64KiB, tốc độ thiết lập kết nối, UDP ping-pong, xử lý hàng loạt 64 gói UDP, `net/udp_managed_64` (so sánh nhận gói theo pool được quản lý với nhận gói kiểu kinh điển dùng bộ đệm của phía gọi trên cùng một server loopback), echo Unix domain và lưới echo bốn lõi.
  - Các đối thủ: `std::net`, `tokio`, `smol`, `compio` (trên Linux còn có `monoio`) và `hio_tcp`/`hio_udp`/`hio_uds`.
  - Mô hình đơn luồng: echo một kết nối, proxy tầng 4, UDP ping-pong, xử lý hàng loạt 64 gói UDP, tốc độ thiết lập kết nối (`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) và hai luồng pipeline (`net/tcp_pipe_64k`, `net/uds_echo_64k`) cho tác vụ client và server dùng chung một luồng runtime, nhất quán với mô hình hai đầu của `tokio`/`smol`/`compio`, nhằm tránh tính độ trễ lập lịch khi đánh thức liên luồng vào chi phí truyền tải. Dòng hio của `net/udp_batch_64` chỉ dùng 1 luồng, cả hai đầu nhận gói hàng loạt không chặn kết hợp yield để tiến triển, không chuyển driver sang trạng thái park.
  - Mô hình hai luồng: Echo 64 kết nối (`net/tcp_echo_multi_64`) và `net/udp_managed_64` kiểu quản lý/kinh điển đều giữ lại luồng máy chủ độc lập; với trường hợp đầu, hio hoạt động 2 luồng (1 máy khách + 1 máy chủ), `std` dùng nhóm công việc cố định, lần đầu vào thử nghiệm tạo luồng theo số tác vụ đồng thời, sau đó tái sử dụng qua các lần chạy, chỉ đo mô hình bất đồng bộ đơn nhân, không tính gộp với mô hình cùng số nhân.
  - Cấu trúc triển khai: `bench/suite/src/case/net/scene.rs` dùng `NetRt` thích ứng trait để mỗi kịch bản chỉ viết một lần, `tokio`, `smol`, `std`, `compio` (Linux thêm `monoio`) mỗi bên chỉ triển khai kiểu và bộ chuyển đổi nhận-gửi; `hio` do dùng luồng chuyên dụng và lưới nên giữ triển khai độc lập, chỉ tái sử dụng hằng số và bảng đăng ký.
  - Vòng đời: Khi đăng ký kịch bản ổn định chỉ tạo handle thời gian chạy, không mở socket cũng không tạo luồng; sau khi `prep` tạo chuỗi lần đầu thì tái sử dụng qua các lần chạy, khi hủy thì đóng kết nối và thu hồi luồng công việc.
  - Chi tiết giao thức: kết nối hio được tái sử dụng giữa các lô, tất cả socket TCP đều bật `TCP_NODELAY`, ghi toàn bộ bằng `write_all`, kiểm tra EOF bằng `got == 0`, rồi dọn dẹp và đóng.
- `fs`: đọc tuần tự 64MiB (khối 1MiB), đọc ngẫu nhiên 4KiB (page cache nóng), ghi tuần tự 64MiB (khối 1MiB), mở/đóng file, ghi vectơ hàng loạt 4×4KiB, ngoài ra phía hio còn có đọc ngẫu nhiên Direct 4KiB, ghi ngẫu nhiên Direct 4KiB và đọc Direct với độ sâu hàng đợi cao QD=16.
  - Các đối thủ: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs` được so sánh với `hio_fs` trên cùng một máy.
  - Bộ đệm và dọn dẹp: bộ đệm được cấp phát trước ngoài vòng lặp tính giờ và tái sử dụng giữa các batch, đích ghi được `truncate` tường minh. File tạm được xóa bởi guard RAII: đích ghi được giải phóng cùng test case, file dữ liệu dùng chung được xóa thống nhất khi toàn bộ lượt chạy kết thúc (kể cả khi unwind panic). `1m`, `4k` trong tên kịch bản chỉ độ dài khối; đọc tuần tự và ghi tuần tự đều chuyển 64MiB mỗi loại.
- `req`: tái sử dụng kết nối lâu dài HTTP/1.1 và HTTPS, 16 request đồng thời và body phản hồi 64KiB.
  - Client: `hio::req`, `reqwest` bất đồng bộ tầng cao (`resp.bytes().await`) và `hyper 1.x` tầng thấp; server chạy thường trực ngoài các batch tính giờ, client bất đồng bộ không fallback sang API chặn.
  - Sự công bằng: `hyper` có hai dòng: tokio single-thread (`hyper-ct`) và đa thread 4 worker (`hyper-mt`), dùng chung cùng một máy chủ loopback với `hio`/`reqwest`, cùng tái sử dụng kết nối HTTP/1.1, cùng trình cung cấp TLS (rustls + Graviola) và vô hiệu hóa session ticket; `reqwest` và `hyper` được đánh dấu riêng, không gộp. Báo cáo thời gian wall-clock mỗi request (`ns_med`) và số request mỗi giây, các dòng response body lớn thống kê theo thông lượng byte.
- `tls`: bắt tay TLS 1.3 đầy đủ (`tls/handshake_full`), bắt tay khôi phục phiên (`tls/handshake_resume`), echo 4KiB và luồng một chiều 16MiB. `hio_tls` chạy trên `hio_tcp` để so sánh với `tokio-rustls`; server dùng luồng và runtime độc lập, nhóm bắt tay đầy đủ tắt vé phiên, nhóm khôi phục do server phát hành vé và client tái sử dụng cùng một kho lưu trữ phiên; echo và luồng một chiều thiết lập kết nối ở batch đầu rồi tái sử dụng kết nối nóng giữa các batch, chỉ tính giờ truyền tải và không đưa bắt tay vào mỗi lần lấy mẫu. Mọi socket đều bật `TCP_NODELAY`.
- `dns`: truy cập trúng bản ghi tĩnh, truy vấn toàn tuyến qua UDP loopback, 64 truy vấn đồng thời cùng tên và microbenchmark thuần mã hóa/giải mã. `hio_dns` được so sánh với baseline `tokio` tối giản: kịch bản truy cập trúng dùng bảng băm trần làm cận dưới, kịch bản truy vấn tắt cache và chỉ đo chi phí thực của mã hóa, gửi/nhận và giải mã; `dns/singleflight_64` xác minh hio hợp nhất 64 đối tượng chờ thành một truy vấn đang xử lý, trong khi baseline tokio phát ra 64 datagram. `dns/codec_encode_query` và `dns/codec_decode_reply_a4` dùng cùng một tên và cùng gói tin chứa bốn bản ghi A để so sánh codec trên stack của `hio_dns` với `hickory-proto` 0.26. `hickory-resolver` sẽ đưa vào một stack DNS bất đồng bộ đầy đủ thứ hai với các giá trị mặc định về cache/truyền tải/singleflight hoàn toàn khác nên vẫn chưa được tích hợp.
- `mock`: hồi quy echo toàn chuỗi của `hio_mock` và hệ số chi phí hỗn loạn, không có đối thủ.

## Tích hợp đánh giá

Trait là bề mặt tích hợp: kịch bản đồng bộ triển khai `SyncCase`, kịch bản bất đồng bộ được viết một lần trên adapter `Drive` rồi khởi tạo cho mọi runtime, thư viện channel triển khai `ChanLib` (chặn), `MpmcLib` (nhiều đầu nhận) hoặc `RtLib` dùng chung (endpoint bất đồng bộ, ma trận chặn và `rt` dùng chung một flavour) tùy theo topology. Mỗi đối thủ được cắt riêng theo feature `bench-tên-thư-viện`, feature `bench` bao gồm tất cả; `monoio` chỉ được biên dịch với feature `bench-monoio` trên Linux và không xuất hiện trong đồ thị phụ thuộc của Darwin/Windows.

Vòng lặp nhanh trên máy cục bộ:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

Binary benchmark sử dụng profile biên dịch `bench`: Cargo sẽ bắt buộc `panic = "unwind"` cho target bench, trong khi profile `release` sử dụng `panic = "abort"`.

`--filter` lọc theo tên kịch bản, `--imp` lọc theo tên thực hiện, dạng con chuỗi, có thể chồng. Chạy riêng một thực hiện để phối hợp phân tích `sample`, `perf`. `--exact` đổi cả hai sang so khớp toàn chuỗi: một số tên kịch bản là tiền tố của kịch bạn (`chan/rt_spsc_b100` và đối chứng ép SC `chan/rt_spsc_b100_sc`), lọc con chuỗi nhất thiết chọn cả hai dòng, trong khi đếm cấp tiến trình không tách được xuống dòng, chỉ có thể dùng khớp toàn chuỗi để chọn riêng một dòng. `--sec` đặt số giây mục tiêu cho một mẫu đo, chỉ nhận giá trị từ 0.001 đến 1, vượt phạm vi thì báo lỗi thoát ngay, không cắt im lặng; sau lọc không còn use case đo được thì cũng thoát mã khác không, theo gợi ý đổi `--filter` rộng hơn để thử lại.

File báo cáo do `--out` chỉ định được ghi lại sau mỗi khi hoàn thành một test case; nếu một test case bị treo, các test case đã hoàn thành vẫn được giữ trong file và có thể hợp nhất với kết quả chạy lại theo danh mục. Chỉ khi thoát bình thường mới được xem là đã hoàn thành toàn bộ lượt chạy; bộ thu thập vẫn dựa vào mã thoát và fingerprint của registry để quyết định kết quả có thể sử dụng hay không.

Đánh giá một chạm và render tài liệu (danh sách máy chủ nằm trong mảng xuất của `~/.config/action/bench.js`; chạy riêng `--local` thì không cần cấu hình này):

```sh
./bench/suite/bench/bench.js                        # tất cả host
./bench/suite/bench/bench.js --local                # chỉ cập nhật máy cục bộ (mặc định lấy hostname)
./bench/suite/bench/bench.js --local c1             # chỉ cập nhật cache cục bộ có tên c1 (hoặc --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # chỉ chạy lại các host chỉ định và gộp cache có sẵn của các host còn lại
./bench/suite/bench/bench.js --local c1 --offline   # --offline dùng kèm bất kỳ chế độ nào, bỏ qua tải lên S3 và giữ nguyên liên kết SVG hiện có
./bench/suite/bench/bench.js --render --offline     # chỉ dựa vào cache để render lại biểu đồ và tài liệu
```

Mỗi máy chủ chạy độc lập: một máy lỗi không ảnh hưởng các máy còn lại, máy lỗi sẽ không dùng kết quả cũ đè lên báo cáo hiện tại; cập nhật cục bộ (`--local` / `--host`) mặc định giữ cache hiện có của các máy còn lại và gộp tổng hợp sau khi render xong. Máy chủ Linux mặc định dùng `glibc` native (`unknown-linux-gnu`) để biên dịch và chạy đánh giá, tránh allocator `musl` ảnh hưởng dữ liệu thông lượng. Nếu có máy lỗi, script sẽ liệt kê nguyên nhân sau khi render xong và thoát với mã khác 0.

## Bằng chứng cấp tiến trình

`./tool/perfAudit.js` thu thập bằng chứng mà trung vị trạng thái ổn định không trả lời được, output cố định vào `target/perf/<run_id>/<host>/`, dọn thư mục tạm khi thoát hoặc nhận tín hiệu:

```sh
./tool/perfAudit.js hyperfine   # khởi động lạnh: net/tcp_conn_rate và fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine` ưu tiên dùng `sync; echo 3 > /proc/sys/vm/drop_caches` làm `--prepare`, khi kernel từ chối thì giảm xuống thời gian làm nóng dài hơn; `asm` biên dịch sản phẩm `hio --bench audit_atomic` sau đó dùng `objdump` trích mã máy của ký hiệu chỉ định (có thể dùng `--package`/`--bench`/`--example` để đổi mục tiêu); `mca` chuyển cùng ký hiệu đó cho `llvm-mca` để xuất bảng điểm nghẽn; `strace` đếm số lần gọi hệ thống như `epoll_wait`/`io_uring_enter`/`read`/`write`. `--runs` xác nhận là số nguyên dương, `--warmup` xác nhận là số nguyên không âm, `--symbol` sau lọc bằng dấu phẩy phải còn lại ít nhất một ký hiệu; chỉ các lệnh con thực sự thực thi mới tạo thư mục con tương ứng. Công cụ yêu cầu biên dịch native trên máy; host từ xa hiện chưa có cơ chế định tuyến thống nhất, có thể tự thực thi bản địa qua SSH trên máy đích (các wrapper chạy như `tool/testRun.js` chưa được tích hợp vào `perfAudit.js`, sẽ kết nối sau).

## Công việc đơn vị không phụ thuộc tải

`./tool/insBench.js` dùng `perf stat` đếm một kịch bản làm bao nhiêu việc, chứ không đo nó mất bao lâu: tiến trình lân cận, tần số turbo và trần tần số có thể đẩy `ns_med` lệch mấy chục phần trăm, còn số lệnh thì không đổi. Vậy khi xác định "thay đổi có thực sự tiết kiệm hơn" thì dùng nó, khi xác định "người dùng chờ bao lâu" mới dùng `ns_med`.

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat` bao phủ toàn bộ tiến trình benchmark: khởi động, hiệu chuẩn và các mẫu tính giờ đều chạy trên cùng một dòng benchmark, vì vậy công cụ dựa vào cấu trúc lấy mẫu của `hio_bench` (`iter`, `lat_iter`, `retry_cnt`) để tái dựng số đơn vị mà tiến trình thực sự xử lý, rồi quy đổi thành số lệnh, số chu kỳ, số nhánh, số lần dự đoán nhánh sai và số lần miss L1 trên mỗi message (hoặc mỗi byte, mỗi thao tác). `--repeat` lấy trung vị và đưa ra hệ số biến thiên giữa các lần lặp; với cùng một bản build, độ biến thiên khi đo lặp lại số lệnh rất nhỏ, còn giữa các phiên sẽ có chút sai lệch hệ thống do tỷ trọng của các bậc thang hiệu chuẩn khác nhau. `--base` cho baseline và binary hiện tại luân phiên đo theo từng vòng, chống trôi tốt hơn so với chạy tuần tự trong một vòng duy nhất.

`--check` chạy phép tự kiểm tra tích hợp. Xu hướng kỳ vọng: `TypedSelect` là lớp vỏ kiểu của `Select`, số lệnh trên mỗi đơn vị của hai dòng phải khớp nhau trong phạm vi dung sai; sau khi tối ưu đường dẫn đánh thức của bộ chọn, số lệnh và số chu kỳ phải giảm cùng tỷ lệ, đồng thời biến đổi cùng chiều với `ns_med`.

Lọc benchmark mặc định là khớp con chuỗi, đếm lại là toàn tiến trình, nên mỗi lần chỉ đo được một dòng: khi va phải nhiều dòng khớp, công cụ tự đổi sang `--exact` thử lại, vẫn không chọn được mới báo lỗi, chứ không đưa ra con số sai do loãng. `perf_event_paranoid` cao quá cũng báo lỗi thoát, không im lặng trả 0.

## Chỉ số

Mỗi entry trước tiên hiệu chuẩn số lặp cho đến khi một batch lấp đầy cửa sổ lấy mẫu, rồi đo thời gian mười lăm mẫu, báo trung vị, độ sai tuyệt đối trung vị, P05, P95, cùng độ trễ đuôi P50 / P99 / P999 từ 128 lần dò thao tác đơn riêng biệt; khi thao tác đơn ngắn hơn độ hạt đồng hồ nền tảng, dò tự động đo thời gian trên một batch vài thao tác rồi quy đổi, batch ghi vào `lat_iter`, tránh thao tác cấp nanosecond bị lượng hóa thành 0. Kịch bản batch cố định (như quét cả file) không tách được thao tác đơn thì dùng đuôi trên của mẫu batch thay thế và giữ đầy đủ trường (`lat_iter` là 0). Throughput output theo đơn vị `Work`: dòng byte cho băng thông, dòng message cho msg/s, dòng thao tác không giả tốc độ byte. Khi độ sai tuyệt đối mẫu vượt 10% trung vị, hoặc P95 vượt 1,5 lần trung vị (đình chỉ ngẫu nhiên), tối đa đo lại hai nhóm và lấy nhóm có phân tán nhỏ hơn, số lần đo lại ghi theo dòng, tránh chiếm dụng tức thời trên máy dùng chung làm ô nhiễm tổng hợp. Cùng một kịch bản đăng ký nhiều triển khai hio, tổng hợp lấy cái nhanh nhất so với đối thủ tốt nhất. Tiến độ in stderr, stdout giữ JSON thuần cho bộ thu đọc.

Quyền lập lịch thread trong kịch bản kênh chặn giữa các lõi nằm trong tay hệ điều hành; cùng một bản build có thể ổn định rơi vào hai chế độ đánh thức khác nhau, khiến trung vị mỗi vòng biến đổi theo bội số. Chênh lệch dưới 2 lần không nên kết luận chỉ bằng một vòng, cần thu thập lại hoặc tăng `--sec` trước khi so sánh.

${ ./bench/detail.md }
