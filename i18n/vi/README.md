# hio

Thời gian chạy bất đồng bộ đa nền tảng, mỗi nhân một luồng, bộ nhớ thấp, được thiết kế chuyên dụng cho bộ điều khiển lưu trữ và truyền thông mạng đa đường dẫn.

Mỗi nhân thực thi chạy độc lập vòng lặp sự kiện riêng tư và hồ bộ nhớ, loại bỏ thao tác nguyên tử và tranh chấp khóa trên đường nóng, đồng thời tự động trả về bộ nhớ vật lý nhàn rỗi cho hệ điều hành sau khi đỉnh tải song song cao qua đi.

## Đánh giá hiệu năng

Biên dịch native trên 11 máy thật, so sánh đồng máy với `tokio`, `smol`, `compio`, `monoio` cùng các thư viện kênh, hàng đợi, bộ đệm byte, phủ Linux (x86_64, aarch64), macOS và Windows, tổng cộng 103 kịch bản có thể so sánh. Hệ số gia tốc trung bình hình học của toàn bộ kịch bản là ×1.4 (lớn hơn 1 nghĩa là hio nhanh hơn):

| Nền tảng | Số máy chủ | Hệ số tăng tốc trung bình hình học |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

Các nguyên ngữ đồng bộ hóa (×6.6), phân giải tên miền (×4.4), bộ định thời (×3.8), tín hiệu (×3) và tạo tác vụ con (×2.6) dẫn đầu; kênh, mạng và máy khách yêu cầu đã bắt kịp mức chuẩn (×1), chỉ có bảng khe (×0.7) vẫn còn tụt lại, các mục cải tiến được ghi trong [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo). Tổng hợp phân loại, so sánh từng kịch bản và chi tiết theo từng máy xem tại [báo cáo đánh giá](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md).

## Đặc điểm cốt lõi

- Lịch trình hóa đơn nhân: đầu nhiệm vụ đếm bù 56 byte, vòng sẵn sàng cố định 2 KB kết hợp danh sách liên kết tràn xâm nhập, bánh xe thời gian phân cấp bitmap 4 KB, bộ nhớ thường trú đơn nhân dưới 64 KB, đường dẫn nóng không chứa lệnh nguyên tử nào.
- Thu hồi linh hoạt trang vật lý: bảng khe bitmap hai lớp cho vi trang 4 KB kết hợp với `PagedGenSlab` không có điều kiện phân biệt và ngưỡng thế hệ đơn điệu để tránh trúng nhầm; bể đệm căn chỉnh trang năm mức tự động trả lại bộ nhớ vật lý theo mực nước trượt; kết hợp với mô-đun `idle` của `hio_tcp`, trên Linux 20.000 kết nối TCP nhàn rỗi mỗi kết nối chỉ chiếm 15 byte trên heap (tổng bộ nhớ heap 311,2 KiB, xem chi tiết tại [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) và [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem)).
- Driver bản địa đa nền tảng: Linux trên kernel hiện đại (5.1+) mặc định sử dụng `io_uring` và giữ offload nội nhân, trên kernel cũ hoặc container bị hạn chế tự động chuyển sang `epoll`, có thể chỉ định bằng `RuntimeBuilder::backend` / `Backend` hoặc `HIO_LINUX_BACKEND`, và truy vấn backend thực tế qua `Runtime::backend()`; macOS thích ứng với cấp độ dịch vụ nhân lớn/nhỏ và gợi ý byte sự kiện; Windows tích hợp khám phá hoạt động không byte và vòng I/O không luồng. Các nền tảng được đóng gói độc lập, biên dịch cách ly.
- Tối ưu thích ứng nền tảng: khi build, dò năng lượng thấp, hạn ngạch CPU cgroup và nút NUMA cục bộ, tự động chuyển sang chờ ngắt, tránh luồng vòng lặp nhân và phân bổ hàng đợi vòng trên nút cục bộ; luồng chặn hạ cấp theo nền tảng (cấp độ dịch vụ nền macOS, EcoQoS Windows, Linux giới hạn trên tập nhân hiệu quả năng lượng), có thể ghi đè bằng `HIO_LOW_POWER`, `HIO_CGROUP_CPU_QUOTA`, `HIO_NO_NUMA_LOCAL`.
- Phân lát khả năng trực giao: nền tảng mạng, truyền luồng, datagram, socket miền cục bộ, đọc ghi tệp, phân giải tên miền, truyền mã hóa, nén nội dung và yêu cầu siêu văn bản được tách rời khỏi nhau; bật tính năng theo nhu cầu, mô-đun không kích hoạt không gây chi phí biên dịch.
- Cho thuê sở hữu thuần túy: toàn bộ stack dựa trên mô hình cho thuê sở hữu và cửa sổ quản trị zero-copy, luồng mã hóa sử dụng giải/mã hóa tại chỗ không buffer kép và hỗ trợ offload hạt nhân, công cụ xử lý yêu cầu dùng khóa site inline và quét vector chiều rộng từ.

## Cấu trúc gói phân tầng

Vùng làm việc được phân tầng theo hướng phụ thuộc: hợp đồng, nền tảng, POSIX cơ sở, backend, lập lịch, lĩnh vực và giao thức, ứng dụng, facade, ngoài ra có bộ suite đánh giá liên runtime. Mỗi tầng chỉ phụ thuộc tầng dưới, thành viên có thể phát hành độc lập.

1. Tầng hợp đồng: `hio_trait` (giao thức phân rã buffer, topology phần cứng, đánh thức liên nhân và đặc trưng driver trực giao).
2. Tầng nền: `hio_slab` (danh sách liên kết xâm nhập và bảng slot micro-page), `hio_buf` (phân rã pointer trần, buffer slice phi nguyên tử, pool bộ nhớ năm mức và tổ hợp tử luồng phổ quát), `hio_queue` (vòng bộ nhớ chia sẻ không khóa liên tiến trình, bảng slot khóa trình tự và đồng bộ chờ địa chỉ).
3. Tầng nền tảng POSIX: `hio_posix` (lớp bao bọc POSIX dùng chung cho backend Linux và macOS), `hio_linux_sys` (các nguyên hàm hệ thống dùng chung cho hai vòng lặp sự kiện Linux), `hio_fsblock` (engine tệp blocking, sử dụng `fs_driver_impl!` để tạo cơ chế chuyển tiếp cho driver tệp), `hio_reactor` (engine readiness dùng chung cho hai vòng lặp sự kiện POSIX, sử dụng `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!` và `uds_driver_impl!` để tạo cơ chế chuyển tiếp cho driver socket).
4. Tầng backend: `hio_uring` (truy cập trực tiếp vào vòng `io_uring` không qua lớp bao bọc, các bộ chờ đa shot dùng chung máy trạng thái `multishot`), `hio_linux` (tự động thích ứng giữa `io_uring` và `epoll`), `hio_epoll`, `hio_mac`, `hio_win`, backend kiểm thử hỗn loạn có tính xác định và chạy hoàn toàn trong bộ nhớ `hio_mock`, cùng backend bare-metal `hio_bare`. Driver socket và tệp của `hio_epoll` và `hio_mac` được tạo bởi macro của tầng nền, chỉ giữ lại vòng lặp sự kiện, handle công khai và lời gọi hệ thống của nền tảng.
5. Tầng lên lịch: `hio_exec` (vòng sự kiện đơn nhân và pool chặn khởi động lười), `hio_sync` (nguyên thủy đồng bộ inline ngăn xếp, không phân bổ heap), `hio_mesh` (lưới kênh liên nhân phân bổ lười theo nhu cầu), `hio_chan` (kênh chặn và bất đồng bộ không khóa).
6. Lớp miền và giao thức: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls` và `hio_req`, cùng với `hio_http_base` dùng chung cho máy khách và máy chủ (ngữ pháp trường dùng chung cho HTTP/1.1, HTTP/2 và HTTP/3, Huffman và số nguyên tiền tố), `hio_compress` (thương lượng `Accept-Encoding` theo RFC 9110, hợp đồng mã hóa/giải mã không dùng `dyn` và các triển khai Zstandard/Brotli/gzip), `hio_h2` (HPACK, mã hóa/giải mã khung theo RFC 9113 và cổng quảng bá thế hệ đơn nhân) và `hio_http1` (quét byte điều khiển SIMD, bảng token RFC 9110, tách dòng trường, cửa sổ đọc trước và giải mã chunked).
7. Lớp ứng dụng: `hio_srv` (máy chủ HTTP/1.1, HTTP/2 và HTTP/3), `hio_srv_mw` (middleware HTTP dùng chung: IP máy khách đáng tin cậy, CORS, giới hạn kích thước thân yêu cầu và thời gian xử lý yêu cầu), `hio_restart` (bàn giao lắng nghe không ngắt và phân luồng eBPF), `hio_quic` (truyền QUIC), `hio_quic_dcid` (cấu trúc ID kết nối đích QUIC, dùng chung cho ngăn xếp người dùng và định tuyến khởi động lại eBPF), `hio_h3` (HTTP/3 và QPACK), `hio_cert` (bộ nhớ đệm chứng chỉ động đơn nhân) và `hio_cert_trait` (hợp đồng tải chứng chỉ).

8. Tầng facade: `hio_macro` (macro quy trình thuần thư viện chuẩn, không phụ thuộc) và facade lắp ráp tĩnh cấp cao nhất `hio` (tên package và tên thư viện đều là `hio`, các biểu tượng điều chỉnh và kết nối nội bộ được đóng gói bằng `#[doc(hidden)]`).
9. Bộ đánh giá: `hio_bench` (chuẩn hiệu năng đa runtime) và `hio_bench_mem` (chứng minh bộ nhớ kết nối nhàn rỗi trong tiến trình cô lập).

Nhân RPC, bộ trích xuất Cookie thiết bị và mã xác minh, trình tạo mã không macro được tách vào kho độc lập [hix](https://atomgit.com/net3/hix) (`hix`, `hix_cookie`, `hix_captcha`, `higen`); môi trường chạy trình duyệt nằm tại `@i18n.site/icode`. Khi xây dựng cả hai kho từ mã nguồn, cần checkout `hix` vào thư mục cùng cấp với kho này (`../hix`); khi chỉ sử dụng crate đã phát hành, phụ thuộc vào môi trường chạy này theo phiên bản, không cần checkout mã nguồn.

## Sử dụng và giao diện

Phân chia nhiệm vụ và diễn tiến kiến trúc xem [issue](https://atomgit.com/anydb/hio/tree/main/issue). Tên gói của gói facade là `hio`, tên thư viện là `hio`.

Giao diện mặc định bật `macro`, `epoll`, `uring`; ví dụ đơn nhân bên dưới cần bật tính năng `req` (kéo theo ngầm định `tcp`, `dns`, `tls`, `fs` và toàn bộ nén `zstd`/`br`/`gzip`), ví dụ đa nhân cần bật `tcp`.

Khi bật `srv` hoặc `req`, giao diện mặc định nối chuỗi ba thuật toán nén; nếu chỉ giữ lại một thuật toán, dùng lát `compress-zstd`, `compress-br` hoặc `compress-gzip`; nếu chỉ cần thương lượng và hợp đồng (không liên kết bất kỳ bộ mã hóa/giải mã nào), dùng `compress`.

Giao diện còn công khai bảng khe chung `hio::slab`, ngữ pháp và bộ mã hóa/giải mã định dạng tuyến `hio::http`, hợp đồng mã hóa nội dung `hio::compress` (`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` và cấu hình cho từng thuật toán), cùng backend kiểm thử xác định `hio::mock`; các triển khai giao thức và kiểm thử có thể tái sử dụng trực tiếp mà không cần kết nối trực tiếp tới các gói lớp dưới.

Ví dụ chạy tối giản đơn nhân:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // Tạo client và thực hiện yêu cầu HTTPS, đọc toàn bộ nội dung phản hồi
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### Giao diện tiện ích

Facade `hio::tcp` thêm các hàm tiện ích dựa trên core hiện tại, không cần tạo thủ công `NetCore`:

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

- `listen` / `listen_reused`: liên kết địa chỉ lắng nghe trên runtime core hiện tại; phương án sau kích hoạt tái sử dụng địa chỉ.
- `connect`: kết nối địa chỉ số.
- `connect_host` (cần đặc tính `dns`): IP literal kết nối trực tiếp; tên miền phân giải xen kẽ A/AAAA và chạy đua lệch pha cho từng địa chỉ, họ hỏng hoặc địa chỉ chết chỉ mất phần lẻ của một RTT.
- `hio::current_resolver` / `hio::try_current_resolver`: lấy bộ phân giải trong luồng của nhân hiện tại.

Giao diện tiện ích phía bộ đệm và tệp:

- `hio::buf::ReadRentExt::append(buf)`: đọc trực tiếp vào dung lượng còn lại của `Vec` và mở rộng độ dài, khi dung lượng trống bằng zero thì trả về `Ok(0)`, không phát sinh phân bổ trung gian.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: ghi định vị chuyển thành người nhận dùng chung, phía sau gửi theo offset tường minh, nhiều đoạn ghi không giao nhau có thể đồng thời đang thực thi.

Ví dụ nghe đối xứng đa nhân (không có chi phí hàng đợi liên nhân):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // Định và tái sử dụng địa chỉ lắng nghe
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // Nhận cửa sổ được quản lý, sau đó ghi lại y nguyên (`write` tự thích ứng sao chép không theo kích thước tải)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
