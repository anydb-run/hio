# hio

크로스 플랫폼 코어당 싱글스레드 저메모리 비동기 런타임으로, 저장 엔진과 다중 경로 네트워크 전송을 위해 특별히 설계되었습니다.

각 실행 코어는 독립된 사설 이벤트 루프와 메모리 풀을 실행하며, 핫패스에서 원자 연산과 잠금 경쟁을 제거하고, 고동시성 피크가 지나면 운영 체제로 유휴 물리 메모리를 자동으로 반환합니다.

## 성능 평가

11대의 실제 기기에서 네이티브 컴파일하여 `tokio`, `smol`, `compio`, `monoio` 및 다양한 채널, 큐, 바이트 버퍼 라이브러리와 동일 환경에서 비교하며 Linux(x86_64, aarch64), macOS, Windows를 지원하고 총 103개의 비교 가능한 시나리오를 포함합니다. 전체 시나리오의 기하 평균 가속비는 ×1.4(1보다 크면 hio가 더 빠름)입니다:

| 플랫폼 | 호스트 수 | 기하평균 가속비 |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

동기화 원시 연산(×6.6), 도메인 이름 해석(×4.4), 타이머(×3.8), 시그널(×3) 및 태스크 파생(×2.6)에서 앞서고 있으며, 채널·네트워크·요청 클라이언트는 기준치(×1)에 도달했고, 슬롯 테이블(×0.7)만 여전히 뒤처져 있습니다. 개선 항목은 [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo)에 기록되어 있습니다. 분류별 요약, 시나리오별 비교 및 세부 내역은 [평가 보고서](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md)를 참조하세요.

## 핵심 특징

- 싱글코어 스케줄링: 56바이트 바이어스드 카운팅 태스크 헤더, 2KB 고정 레디 링과 인트루시브 오버플로 연결 리스트의 조합, 4KB 비트맵 계층형 타이머 휠을 사용하며, 싱글코어 상주 메모리는 64KB 미만이고 핫 패스에는 원자 명령이 전혀 없습니다.
- 물리 페이지 탄력적 회수: 4 KB 마이크로 페이지 2계층 비트맵 슬롯 테이블과 판별식이 없는 `PagedGenSlab`이 단조 증가 세대 하한과 결합하여 잘못된 히트를 방지하고, 5단계 페이지 정렬 버퍼 풀은 슬라이딩 수위에 따라 물리 메모리를 자동으로 반환합니다. `hio_tcp`의 `idle` 모듈과 함께 사용하면 Linux에서 20,000개 유휴 TCP 연결의 연결별 힙 사용량이 15바이트에 불과합니다(총 힙 메모리 311.2 KiB, 자세한 내용은 [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) 및 [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem) 참조).
- 네이티브 풀플랫폼 드라이버：Linux는 최신 커널（5.1+）에서 기본적으로 `io_uring`을 사용하며 커널 오프로드를 유지하고，구형 커널 또는 제한된 컨테이너에서는 자동으로 `epoll`로 폴백합니다。`RuntimeBuilder::backend` / `Backend` 또는 `HIO_LINUX_BACKEND`로 지정할 수 있고，`Runtime::backend()`로 실제 백엔드를 조회합니다；macOS는 빅/리틀 코어 서비스 레벨 및 이벤트 바이트 힌트를 적용하며；Windows는 제로바이트 프로브와 스레드 없는 입출력 링을 통합합니다。각 플랫폼은 독립 패키지화로 격리 컴파일됩니다。
- 플랫폼 적응형 튜닝：빌드 시 저전력、cgroup CPU 쿼터 및 NUMA 로컬 노드를 탐지하여 자동으로 인터럽트 대기 방식으로 전환하고、커널 폴링 스레드를 피하며 로컬 노드에 링 큐를 할당합니다；블로킹 스레드는 플랫폼에 따라 격하됩니다（macOS 백그라운드 서비스 레벨、Windows EcoQoS、Linux 에너지 효율 코어 세트로 제한），`HIO_LOW_POWER`、`HIO_CGROUP_CPU_QUOTA`、`HIO_NO_NUMA_LOCAL`로 오버라이드할 수 있습니다。
- 기능 직교 슬라이싱: 네트워크 기반, 스트리밍 전송, 데이터그램, 로컬 도메인 소켓, 파일 읽기/쓰기, 도메인 이름 해석, 암호화 전송, 콘텐츠 압축 및 하이퍼텍스트 요청이 서로 분리되어 필요에 따라 기능을 활성화할 수 있으며, 비활성화 모듈은 컴파일 오버헤드가 없습니다.
- 순수 소유권 대여: 전체 스택이 소유권 대여 및 매니지드 윈도우 제로카피 모델 기반, 암호화 스트림은 이중 버퍼링 없는 인플레이스 암호화/복호화 및 커널 오프로드 지원, 요청 엔진은 인라인 사이트 키와 워드 폭 벡터 스캔 사용.

## 계층별 패키지 구조

워크스페이스는 의존 방향에 따라 계층화되어 있습니다: 계약, 베이스, POSIX 기반, 백엔드, 스케줄링, 도메인 및 프로토콜, 앱, 파사드, 그리고 크로스 런타임 평가 키트. 각 계층은 하위 계층에만 의존하며, 멤버는 독립적으로 릴리스할 수 있습니다.

1. 컨트랙트 레이어：`hio_trait`（버퍼 분해 프로토콜、하드웨어 토폴로지、코어 간 웨이크업 및 직교 드라이버 트레이트）。
2. 베이스 레이어：`hio_slab`（침범형 링크드 리스트 및 마이크로 페이지 슬롯 테이블）、`hio_buf`（생 포인터 분해、비원자 슬라이스 버퍼、5단계 메모리 풀 및 범용 스트림 조합자）、`hio_queue`（프로세스 간 무잠금 공유 메모리 링、시퀀스 로크 슬롯 테이블 및 주소 대기 동기화）。
3. POSIX 기반 계층: `hio_posix`(Linux 및 macOS 백엔드가 공유하는 POSIX 래퍼), `hio_linux_sys`(두 Linux 이벤트 루프가 공유하는 시스템 프리미티브), `hio_fsblock`(블로킹 파일 엔진으로, `fs_driver_impl!`을 사용해 파일 드라이버 포워딩을 생성), `hio_reactor`(두 POSIX 이벤트 루프가 공용으로 사용하는 레디니스 엔진으로, `tcp_driver_impl!`, `udp_driver_impl!`, `net_driver_impl!`, `uds_driver_impl!`을 사용해 소켓 드라이버 포워딩을 생성).
4. 백엔드 계층: `hio_uring`(추가 래퍼 없이 `io_uring` 링에 직접 연결하며, 멀티 shot 대기기가 `multishot` 상태 머신을 공유), `hio_linux`(`io_uring`과 `epoll`에 자동 적응), `hio_epoll`, `hio_mac`, `hio_win`, 순수 메모리 기반의 결정론적 카오스 테스트 백엔드 `hio_mock`, 베어메탈 백엔드 `hio_bare`. `hio_epoll`과 `hio_mac`의 소켓 및 파일 드라이버는 기반 계층 매크로로 생성되며, 이벤트 루프, 공개 핸들, 플랫폼 시스템 콜만 유지합니다.
5. 스케줄링 레이어：`hio_exec`（단일 코어 이벤트 루프 및 지연 시작 블로킹 풀）、`hio_sync`（스택 인라인 제로 힙 할당 동기화 프림이티브）、`hio_mesh`（필요 시 지연 할당 코어 간 채널 메시）、`hio_chan`（블로킹 및 비동기 무잠금 채널）。
6. 도메인 및 프로토콜 계층: `hio_signal`, `hio_net`, `hio_tcp`, `hio_udp`, `hio_uds`, `hio_fs`, `hio_dns`, `hio_tls`, `hio_req` 및 클라이언트와 서버가 공유하는 `hio_http_base`(HTTP/1.1, HTTP/2, HTTP/3 공통 필드 문법, Huffman 및 접두사 정수), `hio_compress`(RFC 9110 `Accept-Encoding` 협상, `dyn`이 없는 인코딩/디코딩 계약 및 Zstandard/Brotli/gzip 구현), `hio_h2`(HPACK, RFC 9113 프레임 인코딩/디코딩 및 단일 코어 세대 브로드캐스트 게이트), `hio_http1`(SIMD 제어 바이트 스캔, RFC 9110 토큰 테이블, 필드 행 분할, 프리로드 창 및 chunked 디코딩).
7. 애플리케이션 계층: `hio_srv`(HTTP/1.1, HTTP/2, HTTP/3 서버), `hio_srv_mw`(범용 HTTP 미들웨어: 신뢰할 수 있는 클라이언트 IP, CORS, 요청 본문 크기 제한 및 요청 처리 시간), `hio_restart`(중단 없는 리스너 인수인계 및 eBPF 분기), `hio_quic`(QUIC 전송), `hio_quic_dcid`(QUIC 대상 연결 ID 레이아웃, 사용자 모드 스택 및 eBPF 재시작 라우팅 공유용), `hio_h3`(HTTP/3 및 QPACK), `hio_cert`(단일 코어 동적 인증서 캐시) 및 `hio_cert_trait`(인증서 로드 계약).

8. 파사드 계층: `hio_macro`(순수 표준 라이브러리 제로 의존성 절차 매크로) 및 최상위 정적 조립 파사드 `hio`(패키지명과 라이브러리명 모두 `hio`, 내부 튜닝 및 와이어링 심볼은 `#[doc(hidden)]`로 마감).
9. 평가 스위트: `hio_bench`(크로스 런타임 성능 벤치마크)와 `hio_bench_mem`(격리 프로세스 유휴 연결 메모리 증명).

RPC 커널, 장치 쿠키 및 인증 코드 추출기, 매크로 없는 코드 생성기는 독립 저장소 [hix](https://atomgit.com/net3/hix)(`hix`, `hix_cookie`, `hix_captcha`, `higen`)로 분리되었으며, 브라우저 런타임은 `@i18n.site/icode`에 위치합니다. 두 저장소를 소스에서 함께 빌드할 경우 `hix`를 현재 저장소의 상위 디렉터리(`../hix`)에 체크아웃해야 합니다. 이미 게시된 crate만 사용하는 경우 해당 런타임을 버전별로 의존성으로 지정하면 되므로 소스를 체크아웃할 필요가 없습니다.

## 사용 및 인터페이스

태스크 분할 및 아키텍처 진화는 [issue](https://atomgit.com/anydb/hio/tree/main/issue)에서 확인하세요. 패사드 패키지의 패키지명은 `hio`이고, 라이브러리명은 `hio`입니다.

페사이드는 기본적으로 `macro`, `epoll`, `uring`이 활성화되어 있습니다. 아래 단일 코어 예제는 `req` 기능을 활성화해야 하며(이로써 `tcp`, `dns`, `tls`, `fs` 및 완전한 `zstd`/`br`/`gzip` 압축이 암시적으로 포함됨), 다중 코어 예제는 `tcp`를 활성화해야 합니다.

`srv` 또는 `req`를 활성화하면 페사이드는 기본적으로 세 가지 알고리즘 압축을 연쇄적으로 사용합니다. 단일 알고리즘만 유지하려면 `compress-zstd`, `compress-br` 또는 `compress-gzip` 슬라이스를 사용할 수 있으며, 협상과 계약만 필요하고(어떤 인코더/디코더도 연결하지 않음) `compress`를 사용하면 됩니다.

페사이드는 또한 `hio::slab` 범용 슬롯 테이블, `hio::http` 라인 포맷 문법 및 인코딩/디코딩, `hio::compress` 콘텐츠 인코딩 계약(`Encoding`, `Codec`, `CodecChain`, `DecodeLimit` 및 각 알고리즘 구성), `hio::mock` 결정론적 테스트 백엔드를 공개합니다. 프로토콜 구현 및 테스트는 하위 패키지에 직접 연결할 필요 없이 바로 재사용할 수 있습니다.

싱글코어 극간소 실행 예:

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // 클라이언트를 생성하고 HTTPS 요청을 보내며, 응답 본문 전체를 읽습니다
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### 간편 인터페이스

`hio::tcp` 파사드에 현재 코어를 기반으로 하는 편의 함수가 추가되어 `NetCore`를 직접 생성할 필요가 없습니다:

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

- `listen` / `listen_reused`: 현재 런타임 코어에서 리스닝 주소를 바인딩하며, 후자는 주소 재사용을 활성화합니다.
- `connect`: 숫자 형식 주소에 연결합니다.
- `connect_host`(`dns` 특성 필요): IP 리터럴은 직접 연결; 도메인 이름은 A/AAAA 교차 해석 후 각 주소에 대해 시간차를 두고 경쟁하며, 잘못된 패밀리나 죽은 주소는 RTT의 일부만 손실합니다.
- `hio::current_resolver` / `hio::try_current_resolver`: 현재 코어의 스레드 내 리졸버를 가져옵니다.

버퍼 및 파일 측 간편 인터페이스:

- `hio::buf::ReadRentExt::append(buf)`: `Vec`의 남은 용량에 직접 읽어 들여 길이를 늘리며, 남은 용량이 0이면 `Ok(0)`을 반환하고 중간 할당이 발생하지 않습니다.
- `AsyncWriteAtRent::write_at(&self, buf, off)`: 위치 지정 쓰기가 공유 리시버로 변경되었으며, 백엔드는 명시적 오프셋에 따라 작업을 제출하고 서로 겹치지 않는 여러 구간에 대한 쓰기를 동시에 진행할 수 있습니다.

멀티코어 대칭 리스닝 예(크로스 코어 큐 오버헤드 제로):

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // 리스닝 주소를 바인딩하고 재사용
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // 관리된 윈도우로 수신한 뒤 원본 그대로 회실횾 (`write`는 페이로드 크기에 따라 적응형 제로 코피 수행)
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
