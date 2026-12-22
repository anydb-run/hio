# hio_bench

hio 컴포넌트의 크로스 런타임 벤치마크 평가 킷. `buf`、`slab`、`queue`、`spawn`（크로스 코어 그리드 웨이크업 및 블로킹 언로드 포함）、`timer`、`sync`、`signal`、`chan`、`net`、`fs`、`req`、`tls`、`dns`、`mock` 각 벤치마크 그룹 모두 hio 구현에 연동되어 경쟁 제품과 동일 기기에서 비교.

각 대상 호스트는 실제 하드웨어에서 네이티브로 실행되며 이기종 시뮬레이터를 사용하지 않습니다: 컴파일 가능한 호스트는 자체적으로 컴파일해 실행하고, `build: false`인 순수 실행 장치(예: `6t`)는 `build.js`가 지정한 빌드 머신에서 크로스 컴파일한 뒤 산출물을 실기기에 배포해 네이티브로 실행합니다. 결과는 호스트별로 JSON으로 수집되며, 병합 시 결정적 핑거프린트를 검증하고 최종적으로 문서의 성능 장으로 렌더링됩니다.

${ ./bench/overview.md }

## 공정성 및 메타데이터

각 결과 행에는 `meta`가 포함됩니다: 구현 라이브러리 버전, 컴파일 기능, 런타임 스레드 수, 하위 이벤트 리액터(`io_uring` / `epoll` / `kqueue` / `iocp` / `hio_exec` / `none`), Direct I/O 여부, SIMD 여부, 건너뛴 이유, 그리고 `hio` 런타임에서 실제로 적용된 하드웨어 등급 요약 `meta.profile`입니다.

Linux 호스트의 커널이 `io_uring`을 지원하지 않는 경우(예: `6t`의 Linux 4.9), 모든 `hio` 시나리오는 자동 `epoll` 폴백으로 실행됩니다. `compio`와 `monoio`는 해당 호스트에서 건너뛰며 Linux 핑거프린트에는 영향을 주지 않습니다. 건너뛴 행은 0으로 가장하지 않으며 원본 JSON에 `meta.skip_reason`이 포함됩니다. 상세 표는 실제 측정된 행만 나열하고 건너뛴 행은 집계에 참여하지 않습니다. 런타임에만 드러나는 장애도 마찬가지로 한 행만 잃습니다. 측정 스레드에서 사례가 오류를 던지면(예: 커널이 소켓 거부) 벤치마크 프레임워크가 이 panic을 포착해 해당 행 전체를 건너뜀으로 기록하고 이유를 명시하며, 나머지 행은 계속 측정을 완료합니다. 다중 호스트 수집은 한 곳의 환경 문제 때문에 무효화되지 않습니다.

Direct I/O 행은 등록 시점에 대상 디렉터리를 실제로 테스트합니다: `HIO_BENCH_DIRECT_DIR`로 지정한 디렉터리가 우선이며 독점적으로 사용되고, 설정되지 않으면 시스템 임시 디렉터리, `/var/tmp`, 현재 디렉터리를 순서대로 탐색합니다. `O_DIRECT`(Linux) / `F_NOCACHE`(macOS) / `FILE_FLAG_NO_BUFFERING`(Windows) 중 하나라도 실패하면 건너뛰며, 절대 조용히 페이지 캐시로 폴백한 뒤 `direct = true`로 표시하지 않습니다. Linux의 `compio`는 `reactor` 필드가 `io_uring`으로 기록됩니다.

`meta.profile`은 `Runtime::profile()`과 `Runtime::cap()`이 보고하는 실제 적용값을 기록하고, `preset`은 요청한 등급을 별도로 기록합니다. 필드로 `preset`(`balanced` / `latency` / `throughput` / `low_memory`), `page_byte`과 `io_align`, `perf_cpu_cnt` / `eff_cpu_cnt`, `max_blocking`, `sq_cap`, `poll_mode`과 `poll_us`, `net_busy_poll_us`, `napi`, 그리고 능력 비트 `cap_sqpoll` / `cap_iopoll` / `cap_napi`를 포함합니다. 커널이 거부하거나 다운그레이드한 `SqPoll` / `IoPoll` / NAPI는 폴백된 `interrupt`과 `napi = false`로 표시되며, 요청값을 사실처럼 기록하지 않습니다.

단일 머신 내에서는 먼저 `direct`, 스레드 수, `preset`, `page_byte`, `poll_mode` / `poll_us`, `net_busy_poll_us`, `napi`, 기능 비트, `sq_cap`, `max_blocking`이 모두 동일한 그룹 안에서 가속비를 계산하며, Direct I/O와 페이지 캐시, 단일 스레드와 다중 스레드, 또는 서로 다른 하드웨어 등급의 행을 같은 평균에 넣는 것은 금지됩니다.

호스트 간 집계는 호스트와 무관한 의도 키(시나리오, `direct`, 스레드 수, `preset`, 폴링 정책, NAPI, 기능 비트)로 다시 병합되며, `page_byte`, `sq_cap`, `max_blocking`은 로컬 공정성 키에서만 효력을 가집니다. 따라서 서로 다른 호스트의 페이지 크기나 링 깊이가 달라도 하나의 기하 평균으로 집계될 수 있으며, 서로 더해지지 않는 여러 그룹으로 쪼개지지 않습니다. `profile`이 없는 경쟁 제품 행은 동일 시나리오의 기본 `hio` 행 그룹을 따르므로 대조군이 여전히 성립합니다. `meta`가 전혀 없는 과거 캐시는 별도의 레거시 데이터 그룹으로 분류하고 어떤 측정 등급과도 섞어 계산하지 않습니다. `reqwest`와 `hyper`는 각각 독립 행으로 두고 하나의 상위/하위 클라이언트로 병합하지 않습니다. 원본 상세 자료는 모든 행과 메타데이터를 보존하여 조건별 재검토가 가능합니다.

### 하드웨어 등급 및 NAPI 대조

`net/tcp_echo_64b`는 기본 `hio` 행 외에도 명시적 프로파일 대조 3개와 NAPI 대조 1개를 별도로 등록하며, 모두 독립 구현 접미사를 사용하므로 기존 기본 행 ID와 행 의미는 변경되지 않으며 기본 평균에도 포함되지 않습니다:

- `hio-latency`: `.preset(ProfilePreset::Latency)`, 타임 휠 틱 간격을 축소하고 인플라이트 버짓을 조임; 프리셋은 폴링 모드를 파생하지 않음.
- `hio-throughput`: `.preset(ProfilePreset::Throughput)`, 링 깊이 증가와 인플라이트 예산 확장.
- `hio-lowmem`: `.preset(ProfilePreset::LowMemory)`, 링 깊이와 블로킹 풀 상한 축소.
- `hio-napi`: 프로브 런타임의 등급을 읽어 `napi = true`로 설정하고 소켓 busy-poll 예산을 제공하며, 드라이버가 실제 빌드 시 NAPI를 등록합니다. Linux이면서 커널이 등록을 허용할 때(`Runtime::profile().napi`가 참)만 측정하며, 그렇지 않으면 해당 행은 `meta.skip_reason`에 이유를 기록하고 상세 표에는 포함되지 않습니다.

상기 대조 행과 기본 `hio` 행은 상세 테이블에 나란히 표시됩니다; 개요의 기하평균은 경쟁 제품과 동일 그룹의 기본 행만 집계하며, 프로파일과 NAPI 행은 기본 평균에 혼합되지 않습니다.

개요는 먼저 모든 비교 가능한 시나리오와 분류의 기하평균 가속비를 제시하고, 시나리오별로 가장 빠른 hio 구현, 최적 경쟁 제품 및 양측 중앙 레이턴시를 나열합니다. 단일 호스트 결과인 경우 측정된 호스트를 직접 명시하며, 다중 호스트 집계로 위장하지 않습니다.

NAPI는 기본적으로 꺼져 있으며, 명시적 등급도 비교 행에만 적용됩니다. 기본 `RuntimeBuilder::new()`는 여전히 `Balanced` 등급을 사용합니다. 비교 행을 추가하면 레지스트리 핑거프린트가 바뀌므로, 결과를 병합할 때는 모든 호스트에서 동일한 빌드로 전체를 다시 실행해야 합니다.

## 시나리오

- `buf`: 할당/해제(64B~1MB 4단계), 핸들 클론, 구간 뷰, 쓰기 패딩. `hio_buf`는 `Vec`와 `bytes`와 비교. 할당, 풀 취득, 구간 뷰와 `bytes`/`hio_buf`의 핸들 클론은 바이트를 이동하지 않으며 초당 작업 수만 보고합니다; `Vec`의 전역 복사 및 쓰기 패딩만 바이트 속도로 보고합니다.
- `slab`: 슬롯 등록/해제와 핫 키 조회. `hio_slab`의 조밀 `Slab`은 세대 검증을 안 하는 `slab`과 비교; 세대 지원 `GenSlab`과 페이지형 `PagedSlab`은 동일하게 세대 검증을 하는 `slotmap`과 대조하며, 보호 레이어 자체의 오버헤드와 경쟁 제품이 세대 안전성을 위해 지불하는 비용을 각각 확인할 수 있습니다.
- `queue`: 단일 스레드 왕복, 코어 간 단일 생산자 단일 소비자 및 4생산자 4소비자 팬아웃. 용량 1024의 `SpscRing`, `MpmcRing`, `OneSpsc`는 `crossbeam-queue`의 `ArrayQueue`와 비교하고, 단일 생산자 단일 소비자 링은 추가로 `rtrb`와 대조합니다. 언바운디드 세그먼트형 `SpscSeg`, `MpmcSeg`는 `SegQueue`와 비교합니다. 코어 간 시나리오는 배치당 65536개 메시지이며 고정 배치로 시간을 측정합니다. 표의 1회 소요 시간과 꼬리 지연은 해당 배치의 소요 시간이고, 처리량은 초당 메시지 수로 환산했습니다. 코어 간 배치는 상주 작업 풀에만 작업을 제출하고 스레드를 재생성하지 않습니다.
- `spawn`: 빈 작업 생성 및 합류, 양보 왕복, 64개 작업 배치 생성, 코어 간 메시 원격 웨이크업, 단일 및 64 동시 블로킹 오프로드. `hio_exec`는 `tokio`(단일 스레드 및 다중 스레드), `smol`, `compio`와 비교하며 Linux에서는 `monoio`도 추가합니다. `spawn/remote_wake`는 `hio_mesh::Sharded`가 네 개의 상주 샤드 사이를 라운드 로빈으로 제출합니다. `spawn/blocking_round`와 `spawn/blocking_batch64`는 `hio_exec::spawn_blocking`이 `tokio::task::spawn_blocking`과 비교하며, 양쪽 모두 런타임 기본 블로킹 풀 너비를 유지합니다(hio 기본 상한 16, tokio 기본 512). 다중 스레드 `tokio` 행은 `tokio::spawn`으로 배치 작업을 실제 work-stealing 워커 스레드에 제출하며, `LocalSet`에서 헛돌지 않습니다.
- `timer`: 슬립 설정 후 취소, 천 단위 동시 슬립의 배치 만료, 이미 준비된 요청의 timeout 고속 경로. 가상 시계 시나리오(`timer/fire_batch_virtual`, hio 및 시간을 일시정지한 tokio)와 실제 벽시계 시나리오(`timer/fire_batch`, 나머지 런타임)는 서로 다른 시나리오 ID를 사용하므로, 보고서가 두 시계를 같은 비교에 넣지 않습니다. 각 시나리오의 `Work::Op` 배치 카운트(배치 × 동시성)는 모든 런타임에서 일관되게 유지됩니다.
- `sync`: 무경쟁 머뷸스락, ReadWriteLock 공유 읽기와 독점 쓰기, 시그널, oneshot, 유계 mpsc, 알림 핑퐁. `hio_sync`와 `tokio::sync`는 각자 자신의 런타임과 스택으로 비교합니다.
- `signal`: 매 라운드 자체에게 신호를 한 번 보내고 도달을 대기하며, 커널 전달과 런타임 워킹 경로를 측정. `hio_signal`은 `SIGUSR1`, `tokio::signal`은 `SIGUSR2`를 사용하며, 두 핸들러가 동일 프로세스에서 공존 가능합니다; Unix에서만 해당 시나리오를 등록.
- `chan`: 블로킹 전체 매트릭스와 동일 스택 비동기 매트릭스.
  - 블로킹 매트릭스: 용량 1, 바운디드 100, 언바운디드. `spsc`, `mpsc`(생산자 1/2/4/8/16), `mpmc`(2/4/8/16 대칭 팬아웃)를 포함하고, 추가로 `select`(폴링/랜덤/편향), 가중 멀티플렉싱(`multiplex`), 대기 그룹, 비동기 `oneshot`이 있습니다.
  - 경쟁 제품: `std`, `crossbeam-channel`, `flume`, `crossfire`, `kanal`, `async-channel`; `hio_chan`은 전부 연결되었습니다. 블로킹 배치의 생산자/소비자는 프로세스 수준 작업 풀에 상주하며, 배치 내에서는 작업만 제출합니다.
  - 비동기 매트릭스 `chan/rt_*`: `rt_spsc_b100`, `rt_mpsc4_b100`, `rt_mpmc4_b100`, `rt_select4_rr`, `rt_select4_typed_rr`, `rt_multiplex4`, `rt_oneshot`, `rt_spsc_local_b100`, `rt_mpsc4_local_b100`, 그리고 용량 1의 파킹 행 `rt_spsc_park`, `rt_mpsc4_park`와 비대칭을 강제하는 대조 행 `rt_spsc_park_asym`, `rt_mpsc4_park_asym`(구현 이름 `hio-chan-asym`), 처리량 행의 강제 SC 대조 `rt_spsc_b100_sc`, `rt_mpsc4_b100_sc`(구현 이름 `hio-chan-sc`)입니다.
  - 에지 선택 규칙: 용량 `<= 256` 일 때 `bounded_async` 는 기본으로 대칭 SC를 사용하며, 정지 라인의 `_asym` 대조로 반대쪽을 강제합니다. `./tool/benchGuard.js` 는 두 그룹의 중간값 비율로 회귀 임계값을 설정합니다. `rt_select4_typed_rr` 과 `rt_select4_rr` 는 동일한 프로토콜·매개변수를 사용하며, 선택기를 `TypedSelect`(`Select` 의 동일 형상 타입 쉘)로만 교체하여 타입 쉘이 추가 오버헤드를 유발하지 않는지 확인하는 용도입니다. `rt_*_local_b100` 은 `!Send` 로컬 엔드포인트를 사용하며 단일 스레드 `HioCore` 에만 등록됩니다.
  - 경쟁 제품 기준: `hio_chan` 비동기 엔드포인트는 `hio_exec` 위에서 실행되고, `select`는 `SelectMode::Rr`, `multiplex`는 네 개의 독립 ring을 쓰는 `Multiplex`, `oneshot`은 네이티브 구현을 사용합니다. `tokio`의 spsc/mpsc는 `tokio::sync::mpsc`를 사용하며, `rt_select4_rr`과 `rt_multiplex4`는 모두 네 개의 독립 channel 위에서 시작점을 돌아가며 선택하는 `tokio::select!`입니다(취소 안전, 메시지 손실 없음). `rt_oneshot`은 `tokio::sync::oneshot`을 사용하고, `rt_mpmc4_b100`은 mpsc 수신 측을 복제할 수 없어 건너뜁니다. `async-channel`, `kanal`, `crossfire`에는 네이티브 4방향 비동기 select/multiplex가 없으므로 해당 행은 실제로 대기 상태에 들어가는 공정한 `select`를 사용합니다. `rt_oneshot`은 독립 송신 작업이 수신 측을 대기 상태로 만들며, `async-channel`/`kanal`의 oneshot은 `bounded(1)`로 단일 핸드오프를 모사합니다.
- `net`: 루프백 TCP, UDP 및 Unix 도메인 시나리오.
  - 시나리오: 64B 에코, 64 연결 동시 에코, 4KiB L4 프록시, 64KiB 파이프 스트림, 연결 수립 속도, UDP 핑퐁, 64 패킷 UDP 배치, `net/udp_managed_64`(동일 루프백 서버에서 관리형 풀 수신과 고전적 호출자 버퍼 수신 비교), Unix 도메인 에코 및 4코어 에코 그리드.
  - 경쟁 제품: `std::net`, `tokio`, `smol`, `compio`(Linux에서는 `monoio` 추가)와 `hio_tcp`/`hio_udp`/`hio_uds`.
  - 단일 스레드 모델: 단일 연결 에코, L4 프록시, UDP 핑퐁, 64 패킷 UDP 배치, 연결 수립 속도(`net/tcp_echo_64b`, `net/tcp_proxy_4k`, `net/udp_pingpong`, `net/udp_batch_64`, `net/tcp_conn_rate`) 그리고 두 개의 파이프 스트림(`net/tcp_pipe_64k`, `net/uds_echo_64k`)은 클라이언트와 서버 작업이 동일 런타임 스레드를 공유하게 하며, `tokio`/`smol`/`compio`의 상대편 모델과 일치합니다. 스레드 간 웨이크업의 스케줄링 지연을 전송 비용에 포함하지 않도록 합니다. `net/udp_batch_64`의 hio 행은 스레드 1개만 사용하고, 양 끝은 논블로킹 배치 수신과 양보 기반 진행을 사용하며 드라이버 파킹에 들어가지 않습니다.
  - 듀얼 스레드 모델: 64 연결 에코（`net/tcp_echo_multi_64`）와 `net/udp_managed_64`의 매니지드/클래식 두 행은 독립적 서버 스레드를 유지; 전자의 hio 동작은 2스레드（클라이언트 1 + 서버 1）、`std` 행은 상주 워커 풀 사용、테스트 최초 진입 시 동시성 작업 수만큼 스레드 생성 후 반복 실행 시 재사용、단일 코어 비동기 모델만 측정하며 동일 코어 수 모델과 혼합 계산하지 않음.
  - 구현 구조: `bench/suite/src/case/net/scene.rs`에서 `NetRt` 어댑터 트레이트로 각 시나리오 본체를 한 번만 작성、`tokio`、`smol`、`std`、`compio`（Linux는 `monoio` 별도）각각 타입 및 송수신 어댑터만 구현; `hio`는 전용 스레드와 그리드로 독립 구현 유지、상수와 레지스트리만 재사용.
  - 생명주기: 안정 상태 시나리오 등록 시 런타임 핸들만 생성、소켓도 스레드도 생성하지 않음; 최초 `prep`에서 연결 구축 후 반복 실행 시 재사용、소멸 시 연결 닫고 워커 스레드 회수.
  - 프로토콜 세부 사항: `hio` 연결은 배치 간 재사용되며, 모든 TCP 소켓에 `TCP_NODELAY`를 활성화하고 전량 `write_all`을 수행하며, EOF는 `got == 0`으로 검사하여 정리 후 닫는다.
- `fs`: 64MiB 순차 읽기(1MiB 블록), 4KiB 랜덤 읽기(핫 페이지 캐시), 64MiB 순차 쓰기(1MiB 블록), 파일 열고 닫기, 4×4KiB 배치 벡터 쓰기, 추가로 hio 측 4KiB Direct 랜덤 읽기, 4KiB Direct 랜덤 쓰기, QD=16 고큐 깊이 Direct 읽기.
  - 경쟁 제품: `std::fs`, `tokio::fs`, `smol::fs`, `compio::fs`와 `hio_fs`를 동일 머신에서 비교합니다.
  - 버퍼링 및 정리: 버퍼는 타이밍 루프 밖에서 미리 할당하고 배치 간 재사용하며, 쓰기 대상은 명시적으로 `truncate`합니다. 임시 파일은 RAII 가드로 삭제합니다: 쓰기 대상은 케이스와 함께 해제되고, 공유 데이터 파일은 전체 실행이 끝날 때(panic unwind 포함) 일괄 삭제됩니다. 시나리오 이름의 `1m`, `4k`는 블록 길이를 의미하며; 순차 읽기와 순차 쓰기는 각각 64MiB를 이동합니다.
- `req`: HTTP/1.1 및 HTTPS 지속 연결 재사용, 16 동시 요청, 64KiB 응답 본문.
  - 클라이언트: `hio::req`, 고수준 비동기 `reqwest`(`resp.bytes().await`), 저수준 `hyper 1.x`; 서버는 타이밍 배치 밖에서 상주하며, 비동기 클라이언트는 블로킹 인터페이스로 폴백하지 않습니다.
  - 공정성: `hyper`에는 tokio 싱글스레드(`hyper-ct`)와 4개 워커 멀티스레드(`hyper-mt`) 두 행이 있으며, `hio`/`reqwest`와 동일한 루프백 서버, 동일한 HTTP/1.1 연결 재사용, 동일한 TLS 제공자(rustls + Graviola)를 사용하고 세션 티켓을 비활성화합니다. `reqwest`와 `hyper`는 각각 별도 표시하며 병합하지 않습니다. 요청당 벽시계 소요 시간(`ns_med`)과 초당 요청 수를 보고하며, 대용량 응답 본문 행은 바이트 처리량 기준으로 통계합니다.
- `tls`: TLS 1.3 전체 핸드셰이크(`tls/handshake_full`), 세션 재개 핸드셰이크(`tls/handshake_resume`), 4KiB 에코, 16MiB 단방향 스트림. `hio_tls`는 `hio_tcp` 위에서 `tokio-rustls`와 비교합니다. 서버는 독립 스레드와 런타임을 사용하고, 전체 핸드셰이크 그룹은 세션 티켓을 비활성화하며, 재개 그룹은 서버가 티켓을 발급하고 클라이언트가 동일 세션 저장소를 재사용합니다. 에코와 단방향 스트림은 첫 배치에서 연결을 맺은 뒤 배치 간에 핫 연결을 재사용하며 전송만 시간을 측정하고, 각 샘플에 핸드셰이크를 섞지 않습니다. 모든 소켓에 `TCP_NODELAY`를 활성화합니다.
- `dns`: 정적 레코드 히트, 루프백 UDP 전체 경로 질의, 64 동시 동일 이름 질의, 순수 코덱 마이크로벤치마크. `hio_dns`는 최소한의 `tokio` 베이스라인과 비교합니다: 히트 시나리오는 베어 해시 테이블을 하한으로 사용하고, 질의 시나리오는 캐시를 끄고 인코딩, 송수신, 디코딩의 실제 비용만 측정합니다. `dns/singleflight_64`는 hio가 64개의 대기자를 하나의 인플라이트 질의로 병합하는지 검증하고, tokio 베이스라인은 64개의 데이터그램을 보냅니다. `dns/codec_encode_query`와 `dns/codec_decode_reply_a4`는 동일한 이름과 동일한 4개의 A 레코드로 구성된 메시지를 사용해 `hio_dns`의 스택 상 인코딩/디코딩과 `hickory-proto` 0.26을 비교합니다. `hickory-resolver`는 캐시/전송/싱글플라이트 기본값이 완전히 다른 두 번째 전체 비동기 DNS 스택을 도입하므로 여전히 연결하지 않습니다.
- `mock`: `hio_mock` 풀-링크 에코 회귀와 카오스 오버헤드 배수, 경쟁 제품 없음.

## 통합 벤치마크

trait는 통합 접점입니다: 동기 시나리오는 `SyncCase`를 구현하고, 비동기 시나리오는 `Drive` 어댑터 위에서 한 번 작성하면 모든 런타임에서 인스턴스화됩니다. 채널 라이브러리는 토폴로지에 따라 `ChanLib`(블로킹), `MpmcLib`(다중 소비자) 또는 공용 `RtLib`(비동기 엔드포인트, 블로킹과 `rt` 매트릭스가 같은 flavour를 공유)를 구현합니다. 경쟁 제품은 `bench-라이브러리명` 기능별로 개별 트리밍되며, `bench` 기능은 전체를 포함합니다. `monoio`는 Linux의 `bench-monoio` 기능에서만 컴파일되고 Darwin/Windows 의존성 그래프에는 들어가지 않습니다.

로컬 빠른 반복:

```sh
cargo run --profile bench -p hio_bench --example bench -- --filter slab
cargo run --profile bench -p hio_bench --example bench -- --filter chan/mpsc8 --imp hio
cargo run --profile bench -p hio_bench --example bench -- --list
```

벤치마크 바이너리는 `bench` 컴파일 프로파일을 사용합니다: Cargo는 bench 대상에 `panic = "unwind"`를 강제하고, `release` 프로파일은 `panic = "abort"`를 사용합니다.

`--filter`는 시나리오명, `--imp`는 구현명으로 서브스트링 필터링하며 중첩 가능. 단일 구현만 실행하면 `sample`, `perf` 프로파일링과 결합하기 용이. `--exact`는 두 가지를 전체 문자열 동등 비교로 변경: 일부 시나리오명은 동반 시나리오의 접두사(`chan/rt_spsc_b100`와 그 강제 SC 대조 `chan/rt_spsc_b100_sc`)로, 서브스트링 필터는 반드시 두 행을 동시에 선택하며 프로세스 레벨 카운트는 행으로 분해할 수 없어 전체 문자열 매칭으로만 단일 행을 선택할 수 있습니다. `--sec`는 단일 타이밍 샘플의 목표 초를 설정하며 0.001~1 사이 값만 허용하고, 범위를 벗어나면 즉시 오류 종료, 조용한 절단 없음; 필터 후 측정 가능한 케이스가 없으면 동일한 방식으로 논비제로드 코드로 종료하고 더 넓은 `--filter`를 사용하도록 안내합니다.

`--out`으로 지정한 보고서 파일은 케이스가 하나 완료될 때마다 다시 작성되므로, 단일 케이스가 멈춰도 이미 완료된 케이스는 파일에 남아 있으며 카테고리별 재실행 결과와 병합할 수 있습니다. 정상 종료만이 전체 라운드가 완전했다는 것을 의미하며, 수집기는 여전히 종료 코드와 레지스트리 핑거프린트로 결과의 사용 가능 여부를 판정합니다.

원클릭 평가 및 문서 렌더링(호스트 목록은 `~/.config/action/bench.js` 의 내보내기 배열에 있습니다. 단독 실행 시 `--local` 은 해당 구성이 불필요합니다):

```sh
./bench/suite/bench/bench.js                        # 모든 호스트
./bench/suite/bench/bench.js --local                # 로컬만 업데이트(기본값 hostname 사용)
./bench/suite/bench/bench.js --local c1             # c1 이름의 로컬 캐시만 업데이트(또는 --local --name c1)
./bench/suite/bench/bench.js --host n1,sea          # 지정 호스트만 다시 실행하고 나머지 호스트의 기존 캐시 병합
./bench/suite/bench/bench.js --local c1 --offline   # --offline은 모든 모드와 함께 사용 가능하며, S3 업로드를 생략하고 기존 SVG 링크를 유지합니다
./bench/suite/bench/bench.js --render --offline     # 캐시 기반으로 차트와 문서만 재렌더링
```

각 호스트는 독립적으로 실행됩니다: 한 호스트의 실패는 다른 호스트에 영향을 주지 않으며, 실패한 호스트가 기존 결과로 현재 보고서를 덮어쓰지 않습니다. 로컬 업데이트(`--local` / `--host`)는 기본적으로 나머지 호스트의 기존 캐시를 유지하고 렌더링 완료 후 병합·요약을 생성합니다. Linux 호스트는 기본적으로 네이티브 `glibc`(`unknown-linux-gnu`)로 컴파일하여 평가를 실행하며, `musl` 할당기가 스루풋 데이터에 영향을 주지 않도록 합니다. 실패한 호스트가 존재하면 스크립트는 렌더링 완료 후 실패 원인을 나열하고 0이 아닌 종료 코드로 종료합니다.

## 프로세스 레벨 증거

`./tool/perfAudit.js`는 정상 중위값으로 답할 수 없는 증거를 수집하고, 출력은 `target/perf/<run_id>/<host>/`에 고정되며, 종료 또는 시그널 수신 시 임시 디렉터리를 정리합니다:

```sh
./tool/perfAudit.js hyperfine   # 콜드 스타트: net/tcp_conn_rate 및 fs/open_close
./tool/perfAudit.js asm --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js mca --symbol bench::main --package hio_bench --example bench
./tool/perfAudit.js strace --scene net/tcp_conn_rate --imp hio
```

`hyperfine`은 `sync; echo 3 > /proc/sys/vm/drop_caches`를 `--prepare`로 우선 사용하며, 커널이 거부하면 더 긴 워밍업으로 대체합니다. `asm`은 `hio --bench audit_atomic` 산출물을 빌드한 뒤 `objdump`로 지정 심볼의 기계 코드를 추출합니다(`--package`/`--bench`/`--example`로 대상 변경 가능). `mca`는 동일한 심볼을 `llvm-mca`에 전달해 병목 테이블을 출력합니다. `strace`는 `epoll_wait`/`io_uring_enter`/`read`/`write` 등 시스템 콜 횟수를 집계합니다. `--runs`는 양의 정수, `--warmup`은 음이 아닌 정수로 검증되며, `--symbol`은 쉼표 필터링 후 최소 한 개의 심볼이 남아야 합니다. 실제 실행된 서브커맨드만 해당 출력 서브디렉토리를 생성합니다. 도구는 로컬 네이티브 컴파일을 요구하며, 원격 호스트에는 현재 통합 라우팅이 없으므로 SSH로 대상 머신에서 이 스크립트를 직접 네이티브 실행할 수 있습니다(`tool/testRun.js` 등 런타임 래퍼는 `perfAudit.js`에 아직 미연결이며 추후 도입 예정).

## 부하 무관 단일 단위 작업량

`./tool/insBench.js`는 `perf stat`으로 한 시나리오가 얼마나 많은 일을 하는지 세지, 얼마나 걸렸는지를 재지 않습니다: 이웃 프로세스, 터보 부스트 및 주파수 상한이 `ns_med`를 수십 %포인트 변동시킬 수 있으나 명령어 수는 변하지 않습니다. 따라서 "변경이 실제로 더 절약되는지" 판단할 때는 이 도구를 사용하고, "사용자가 얼마나 대기하는지" 판단할 때 `ns_med`를 사용합니다.

```sh
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --repeat 3
./tool/insBench.js --scene chan/rt_select4_rr --imp hio-chan --base ./target/release/examples/bench
./tool/insBench.js --check
```

`perf stat`은 전체 벤치마크 프로세스를 포괄합니다: 워밍업, 캘리브레이션, 타이밍 샘플이 모두 동일한 명령 행에서 실행되므로, 도구는 `hio_bench`의 샘플링 구조(`iter`, `lat_iter`, `retry_cnt`)에 따라 프로세스가 실제로 처리한 단위 수를 재구성한 뒤 메시지당(또는 바이트당, 작업당) 명령어 수, 사이클 수, 분기 수, 분기 오예측, L1 미스로 환산합니다. `--repeat`는 중위값을 구하고 반복 간 변동 계수를 제공합니다. 동일 빌드에서 명령어 수의 반복 측정 변동은 매우 작으며, 세션 간에는 캘리브레이션 사다리 비중이 달라 약간의 계통 편향이 생길 수 있습니다. `--base`는 베이스라인과 현재 바이너리를 회차마다 교대로 측정하게 하므로 단일 순차 실행보다 드리프트에 더 강합니다.

`--check`로 내장 자체 검증을 실행한다. 방향: `TypedSelect`는 `Select`의 타입 쉘로, 두 행의 단위당 명령 수는 허용 오차 내에서 일치해야 한다. 선택기 웨이크업 경로 최적화 후 명령 수와 사이클 수가 동일하게 하락해야 하며, `ns_med`의 변화와도 동일한 방향이어야 한다.

벤치의 필터 기본은 서브스트링 매칭, 카운팅은 전체 프로세스이므로 한 번에 한 행만 측정할 수 있습니다: 여러 행에 매칭되면 도구는 자동으로 `--exact`로 재시도하고, 여전히 선택되지 않으면 오류를 보고하며 희석된 잘못된 수를 제시하지 않습니다. `perf_event_paranoid`이 지나치게 높으면 동일한 방식으로 오류 종료하며, 조용히 0을 반환하지 않습니다.

## 지표

각 항목은 먼저 한 배치가 샘플링 윈도우를 가득 채울 때까지 반복 횟수를 교정한 다음 15개 샘플을 측정하고, 중앙값, 중앙값 절대 편차, P05, P95, 그리고 별도의 128회 단일 작업 프로브로 얻은 P50 / P99 / P999 테일 레이턴시를 보고한다; 단일 작업이 플랫폼 클록 입자보다 짧으면 프로브는 자동으로 여러 작업의 배치에 대해 시간을 측정한 뒤 환산하고, 배치를 `lat_iter`에 기록하여 나노초 수준 작업이 0으로 양자화되는 것을 피한다. 고정 배치 시나리오(예: 전체 파일 스캔)는 단일 작업으로 분리할 수 없으므로 전체 배치 샘플의 상위 테일로 대체하고 필드는 완전하게 유지한다(`lat_iter`는 0). 처리량은 `Work` 단위로 출력한다: 바이트 라인은 대역폭, 메시지 라인은 msg/s, 작업 라인은 바이트 속도를 위조하지 않는다. 샘플의 절대 편차가 중앙값의 10%를 초과하거나 P95가 중앙값의 1.5배를 초과하면(간헐적 정지), 최대 두 그룹을 재측정하고 분산이 더 작은 그룹을 선택하며, 재측정 횟수를 라인별로 기록하여 공유 머신의 일시적 점유가 요약을 오염시키는 것을 피한다. 동일 시나리오에 여러 hio 구현이 등록된 경우, 요약은 그중 가장 빠른 하나를 취해 최적 경쟁자와 비교한다. 진행 상황은 표준 에러로 보내고, 표준 출력은 수집기가 읽을 수 있도록 순수 JSON으로 유지한다.

코어 간 블로킹 채널 시나리오에서는 스레드 스케줄링 권한이 운영체제에 있으며, 동일 빌드가 서로 다른 두 가지 웨이크업 패턴에 안정적으로 떨어질 수 있고 이에 따라 1라운드 중앙값이 배 단위로 달라질 수 있습니다. 2배 미만의 격차는 1라운드만으로 판정하기 어려운 만큼, 반복 수집하거나 `--sec`를 높인 뒤에 비교해야 합니다.

${ ./bench/detail.md }
