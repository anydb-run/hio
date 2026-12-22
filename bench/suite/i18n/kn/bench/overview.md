## ಕಾರ್ಯಕ್ಷಮತೆ ಮೌಲ್ಯಮಾಪನ

11 ಹೋಸ್ಟ್‌ಗಳ ನೈಜ ಯಂತ್ರಗಳಲ್ಲಿ ನೇಟಿವ್ ಕಂಪೈಲೇಷನ್ ಮೌಲ್ಯಮಾಪನ; ಹೋಲಿಕೆಗೆ ಸೇರಿಸಲಾದ ಲೈಬ್ರರಿಗಳು ಮತ್ತು ರನ್‌ಟೈಮ್‌ಗಳ ವಿವರಗಳನ್ನು ಸಂಬಂಧಿತ ಅಧ್ಯಾಯದಲ್ಲಿ ನೋಡಿ. ಹೋಲಿಸಬಹುದಾದ ಒಟ್ಟು 107 ಸನ್ನಿವೇಶಗಳ ಜ್ಯಾಮಿತೀಯ ಸರಾಸರಿ ವೇಗವರ್ಧನೆ ×1.4 ಆಗಿದ್ದು, ವರ್ಗಗಳ ಪ್ರಕಾರ ಸಂಕ್ಷಿಪ್ತವಾಗಿ ಹೀಗಿದೆ; ಹೆಚ್ಚಿನ ಸನ್ನಿವೇಶಗಳನ್ನು ಹೊಂದಿರುವ ವರ್ಗಗಳು ಇತರ ವರ್ಗಗಳ ಮೇಲೆ ಪ್ರಭಾವ ಬೀರದಂತೆ ಪ್ರತಿ ಸನ್ನಿವೇಶವನ್ನು ಒಮ್ಮೆ ಮಾತ್ರ ಲೆಕ್ಕಿಸಲಾಗಿದೆ.

### ಜ್ಯಾಮಿತೀಯ ಸರಾಸರಿ ಸಾರಾಂಶ

| ವರ್ಗ | ಸಂದರ್ಭಗಳ ಸಂಖ್ಯೆ | ಜ್ಯಾಮಿತೀಯ ಸರಾಸರಿ ವೇಗೋತ್ಕರ್ಷ |
| --- | ---: | ---: |
| ಎಲ್ಲವೂ | 107 | 1.4 |
| sync | 7 | 6.5 |
| dns | 5 | 4.3 |
| signal | 2 | 3.1 |
| spawn | 7 | 2.6 |
| timer | 4 | 2 |
| buf | 7 | 1.4 |
| queue | 9 | 1.4 |
| fs | 5 | 1.2 |
| chan | 36 | 1 |
| tls | 4 | 1 |
| net | 9 | 0.9 |
| req | 4 | 0.9 |
| slab | 8 | 0.6 |

### ಪ್ಲಾಟ್ಫಾರ್ಮ್ ಹಂತಗಳು

#### Linux x86_64（5 ಹೋಸ್ಟ್‌ಗಳು）

| ವರ್ಗ | ಸಂದರ್ಭಗಳ ಸಂಖ್ಯೆ | ಜ್ಯಾಮಿತೀಯ ಸರಾಸರಿ ವೇಗೋತ್ಕರ್ಷ |
| --- | ---: | ---: |
| ಎಲ್ಲವೂ | 107 | 1.2 |
| sync | 7 | 4.4 |
| dns | 5 | 3.4 |
| signal | 2 | 2.4 |
| spawn | 7 | 2.3 |
| timer | 4 | 1.8 |
| buf | 7 | 1.5 |
| queue | 9 | 1.5 |
| fs | 5 | 1.1 |
| tls | 4 | 0.9 |
| chan | 36 | 0.9 |
| req | 4 | 0.8 |
| net | 9 | 0.7 |
| slab | 8 | 0.6 |

#### Linux aarch64 (2 ಹೋಸ್ಟ್‌ಗಳು)

| ವರ್ಗ | ಸಂದರ್ಭಗಳ ಸಂಖ್ಯೆ | ಜ್ಯಾಮಿತೀಯ ಸರಾಸರಿ ವೇಗೋತ್ಕರ್ಷ |
| --- | ---: | ---: |
| ಎಲ್ಲವೂ | 103 | 1.3 |
| sync | 7 | 5.2 |
| dns | 5 | 3.3 |
| spawn | 5 | 2.7 |
| signal | 1 | 2.7 |
| timer | 4 | 2.7 |
| fs | 5 | 2 |
| buf | 7 | 1.5 |
| queue | 9 | 1.1 |
| chan | 36 | 1.1 |
| net | 8 | 0.8 |
| req | 4 | 0.8 |
| tls | 4 | 0.7 |
| slab | 8 | 0.6 |

#### macOS aarch64（2 ಹೋಸ್ಟ್‌ಗಳು）

| ವರ್ಗ | ಸಂದರ್ಭಗಳ ಸಂಖ್ಯೆ | ಜ್ಯಾಮಿತೀಯ ಸರಾಸರಿ ವೇಗೋತ್ಕರ್ಷ |
| --- | ---: | ---: |
| ಎಲ್ಲವೂ | 107 | 1.6 |
| sync | 7 | 24.5 |
| signal | 2 | 6.2 |
| dns | 5 | 5.4 |
| spawn | 7 | 3.4 |
| timer | 4 | 2.2 |
| queue | 9 | 1.3 |
| chan | 36 | 1.2 |
| net | 9 | 1.1 |
| buf | 7 | 1 |
| fs | 5 | 1 |
| req | 4 | 1 |
| tls | 4 | 0.9 |
| slab | 8 | 0.5 |

#### Windows x86_64 (1 ಹೋಸ್ಟ್)

| ವರ್ಗ | ಸಂದರ್ಭಗಳ ಸಂಖ್ಯೆ | ಜ್ಯಾಮಿತೀಯ ಸರಾಸರಿ ವೇಗೋತ್ಕರ್ಷ |
| --- | ---: | ---: |
| ಎಲ್ಲವೂ | 101 | 1.6 |
| dns | 5 | 8 |
| sync | 7 | 6.3 |
| tls | 4 | 4.2 |
| spawn | 5 | 2.5 |
| timer | 4 | 2 |
| queue | 9 | 1.8 |
| buf | 7 | 1.7 |
| chan | 36 | 1.2 |
| fs | 5 | 1.2 |
| net | 7 | 1 |
| req | 4 | 0.9 |
| slab | 8 | 0.6 |

#### Windows aarch64 (1 ಹೋಸ್ಟ್)

| ವರ್ಗ | ಸಂದರ್ಭಗಳ ಸಂಖ್ಯೆ | ಜ್ಯಾಮಿತೀಯ ಸರಾಸರಿ ವೇಗೋತ್ಕರ್ಷ |
| --- | ---: | ---: |
| ಎಲ್ಲವೂ | 101 | 1.5 |
| dns | 5 | 7.1 |
| sync | 7 | 5.3 |
| spawn | 5 | 4 |
| queue | 9 | 1.6 |
| timer | 4 | 1.6 |
| buf | 7 | 1.5 |
| fs | 5 | 1.5 |
| net | 7 | 1.2 |
| chan | 36 | 1.2 |
| req | 4 | 1.2 |
| tls | 4 | 1 |
| slab | 8 | 0.6 |

### ಸಂದರ್ಭ ಸಾರಾಂಶ

ಕೆಳಗಿನ ಕೋಷ್ಟಕವು ಪ್ರತಿ ಸಂದರ್ಭದಲ್ಲಿ ಅತ್ಯಂತ ವೇಗವಾದ hio ಕಾರ್ಯಗತೀಕರಣ ಮತ್ತು ಅತ್ಯುತ್ತಮ ಸ್ಪರ್ಧಿಯನ್ನು ನೀಡಿವೆಯಾಗಿಲ್ಲ. ವೇಗೋತ್ಕರ್ಷವನ್ನು ನ್ಯಾಯಸಮ್ಮತ ಗುಂಪುಗಳ ಪ್ರಕಾರ ಲೆಕ್ಕಿಸಲಾಗಿದೆ: ಪುಟ ಕ್ಯಾಶ್ ಮೋಡ್ (buffered / direct), ರನ್ನಟೈಮ್ ಥ್ರೆಡ್‌ಗಳ ಸಂಖ್ಯೆ ಮತ್ತು ಹಾರ್ಡ್ವೇರ್ ಹಂತ (preset, ಪುಟ ಗಾತ್ರ, ಪೊಲಿಂಗ್ ನಿಯಮ, NAPI, ರಿಂಗ್ ಆಳ, ತಡೆ ಪೂಲ್) ಎಲ್ಲವೂ ಒಂದೇ ಆದ ಕೋಡಿಗಳು ಮಾತ್ರ ಒಂದೇ ಗುಂಪಿಗೆ ಸೇರುತ್ತವೆ; ಗುಂಪುಗಳ ನಡುವೆ ಸರಾಸರಿ ಕಿಣ್ಣವಿಲ್ಲ. ಹೋಸ್ಟ್‌ಗಳ ನಡುವೆ ಸಂಯೋಜಿಸುವಾಗ, ಕಾಲವ್ಯಯವು ಪ್ರತಿ ಹೋಸ್ಟ್‌ನ ಮಧ್ಯಮಾಂಕಗಳ ಜ್ಯಾಮಿತೀಯ ಸರಾಸರಿಯಾಗಿದೆ; ಕಾರ್ಯಗತೀಕರಣದ ಹೆಸರು ಪ್ರತಿ ಹೋಸ್ಟ್‌ನಲ್ಲಿ ನಿಜವಾಗಿಯೂ ಗೆದ್ದ ಲೈಬ್ರರಿಯನ್ನೇ ಹೊಂದಿದೆ; ಕಾಲವ್ಯಯ ಮತ್ತು ವೇಗೋತ್ಕರ್ಷದ ಏಕೆಗಳು ಮೇಲಿನ ಕೋಷ್ಟಕದಂತೆಯೇ.

| ಸಂದರ್ಭ | ಗುಂಪು | hio ಕಾರ್ಯಗತೀಕರಣ | ಅತ್ಯುತ್ತಮ ಸ್ಪರ್ಧಿ | hio ಮಧ್ಯಮ ಕಾಲವ್ಯಯ | ಸ್ಪರ್ಧಿ ಮಧ್ಯಮ ಕಾಲವ್ಯಯ | ವೇಗೋತ್ಕರ್ಷ |
| --- | --- | --- | --- | ---: | ---: | ---: |
| dns/singleflight_64 | buffered / t1 / p:balanced interrupt | hio | tokio-udp | 224,515.3 | 3,678,248.6 | 16.4 |
| dns/codec_encode_query | buffered / t0 / p:legacy | hio | hickory | 48.3 | 703.6 | 14.6 |
| sync/mutex_lock | buffered / t1 / p:legacy | hio | tokio-ct | 7.4 | 83.7 | 11.2 |
| sync/rwlock_write | buffered / t1 / p:legacy | hio | tokio-ct | 7.1 | 79 | 11.1 |
| timer/fire_batch_virtual | buffered / t1 / p:legacy | hio | tokio-ct | 70,834.1 | 760,035.8 | 10.7 |
| sync/rwlock_read | buffered / t1 / p:legacy | hio | tokio-ct | 7.8 | 77.1 | 9.8 |
| sync/sem_round | buffered / t1 / p:legacy | hio | tokio-ct | 10.6 | 82.4 | 7.8 |
| queue/spsc_seg_round | buffered / t0 / p:legacy | hio-spsc-seg | crossbeam-seg | 7.1 | 42.5 | 6 |
| sync/mpsc_pair | buffered / t1 / p:legacy | hio | tokio-ct | 23.8 | 143.2 | 6 |
| dns/codec_decode_reply_a4 | buffered / t0 / p:legacy | hio | hickory | 199.3 | 944.9 | 4.7 |
| spawn/blocking_batch64 | buffered / t1 / p:balanced interrupt | hio | tokio | 294,839.2 | 1,246,627.4 | 4.2 |
| queue/one_round | buffered / t0 / p:legacy | hio-one | crossbeam | 5 | 20.7 | 4.1 |
| sync/notify_pingpong | buffered / t1 / p:legacy | hio | tokio-ct | 99.5 | 398.2 | 4 |
| buf/split_view | buffered / t0 / p:legacy | hio-local | bytes | 5.5 | 21.7 | 4 |
| spawn/blocking_batch64 | buffered / t1 / p:legacy | hio | tokio | 126,064.4 | 463,424 | 3.7 |
| spawn/done | buffered / t1 / p:legacy | hio | tokio-ct/monoio/compio/smol | 87.7 | 314.7 | 3.6 |
| buf/clone_handle | buffered / t0 / p:legacy | hio-local | bytes | 5.9 | 20.5 | 3.5 |
| signal/recv_one | buffered / t1 / p:legacy | hio | tokio | 1,194.4 | 3,766.2 | 3.2 |
| timer/arm_cancel | buffered / t1 / p:legacy | hio | compio/smol | 47.9 | 145.6 | 3 |
| signal/recv_one | buffered / t1 / p:balanced interrupt | hio | tokio | 2,504.3 | 7,560.7 | 3 |
| queue/spsc_seg_xthread | buffered / t0 / p:legacy | hio-spsc-seg | crossbeam-seg | 1,148,157.7 | 3,241,273.4 | 2.8 |
| chan/rt_oneshot | buffered / t1 / p:legacy | hio-chan | tokio | 182.6 | 503.4 | 2.8 |
| spawn/yield_rt | buffered / t1 / p:legacy | hio | smol/compio | 33.8 | 78.1 | 2.3 |
| spawn/many_batch | buffered / t1 / p:legacy | hio | monoio/compio/smol | 4,306.9 | 9,705.2 | 2.3 |
| sync/oneshot_rt | buffered / t1 / p:legacy | hio | tokio-ct | 47.6 | 104.2 | 2.2 |
| chan/rt_multiplex4 | buffered / t1 / p:legacy | hio-chan | kanal/tokio | 40.1 | 83.7 | 2.1 |
| fs/writev_batch | buffered / t1 / p:balanced interrupt | hio | compio | 15,181.3 | 30,763 | 2 |
| spawn/blocking_round | buffered / t1 / p:balanced interrupt | hio | tokio | 25,914.5 | 51,077 | 2 |
| chan/spsc_unbounded | buffered / t0 / p:legacy | hio-chan | kanal/crossfire/crossbeam/std | 16.4 | 29.4 | 1.8 |
| dns/local_udp_query | buffered / t1 / p:balanced interrupt | hio | tokio-udp | 81,166.2 | 134,199.4 | 1.7 |
| net/tcp_echo_multi_64 | buffered / t1 / p:balanced interrupt | hio | tokio | 341,455.7 | 544,495.2 | 1.6 |
| spawn/blocking_round | buffered / t1 / p:legacy | hio | tokio | 11,407.3 | 17,928.3 | 1.6 |
| chan/mpsc8_unbounded | buffered / t0 / p:legacy | hio-chan | kanal/crossfire/crossbeam | 24.4 | 33.9 | 1.4 |
| chan/mpsc16_unbounded | buffered / t0 / p:legacy | hio-chan | kanal/crossbeam/crossfire | 25.1 | 34.3 | 1.4 |
| tls/handshake_full | buffered / t1 / p:balanced interrupt | hio | tokio-rustls | 1,029,024.3 | 1,381,095.8 | 1.3 |
| fs/open_close | buffered / t1 / p:balanced interrupt | hio | compio/smol | 7,008.4 | 9,201.1 | 1.3 |
| chan/mpsc4_unbounded | buffered / t0 / p:legacy | hio-chan | kanal/crossfire/crossbeam | 22.7 | 29.1 | 1.3 |
| tls/handshake_resume | buffered / t1 / p:balanced interrupt | hio | tokio-rustls | 919,094 | 1,137,669 | 1.2 |
| chan/rt_spsc_b100 | buffered / t1 / p:legacy | hio-chan | crossfire | 28.6 | 35.1 | 1.2 |
| chan/rt_mpsc4_b100 | buffered / t1 / p:legacy | hio-chan | kanal/crossfire | 36.7 | 45 | 1.2 |
| chan/multiplex4 | buffered / t0 / p:legacy | hio-chan | crossfire | 42.8 | 51.5 | 1.2 |
| chan/rt_mpmc4_b100 | buffered / t1 / p:legacy | hio-chan | kanal | 43.8 | 51.6 | 1.2 |
| net/udp_batch_64 | buffered / t1 / p:balanced interrupt | hio | tokio/smol | 831,932.9 | 978,259.5 | 1.2 |
| fs/rand_read_4k | buffered / t1 / p:balanced interrupt | hio | compio/tokio | 4,534.2 | 5,232.4 | 1.2 |
| net/uds_echo_64k | buffered / t1 / p:balanced interrupt | hio | monoio/smol/tokio | 15,608,059.7 | 17,924,559.5 | 1.1 |
| chan/wg10k | buffered / t0 / p:legacy | hio-chan-inline | crossfire-inline | 71,341.5 | 81,899.2 | 1.1 |
| chan/mpsc2_unbounded | buffered / t0 / p:legacy | hio-chan | kanal/crossfire/crossbeam | 27.6 | 31.5 | 1.1 |
| queue/spsc_round_b1024 | buffered / t0 / p:legacy | hio-spsc | rtrb | 6.9 | 7.8 | 1.1 |
| timer/timeout_ready | buffered / t1 / p:legacy | hio | compio/tokio-ct | 6.6 | 7.5 | 1.1 |
| chan/select4_bias | buffered / t0 / p:legacy | hio-chan | crossfire | 118.9 | 131.6 | 1.1 |
| queue/mpmc_seg_round | buffered / t0 / p:legacy | hio-mpmc-seg | crossbeam-seg | 38.7 | 42.4 | 1.1 |
| chan/spsc_b100 | buffered / t0 / p:legacy | hio-chan | crossfire/std/crossbeam | 59.5 | 64.2 | 1.1 |
| chan/async_spsc_b100 | buffered / t1 / p:legacy | hio-chan | crossfire | 32.9 | 35.3 | 1.1 |
| req/http_keepalive | buffered / t1 / p:balanced interrupt | hio-req | hyper-ct | 84,596.7 | 88,983.1 | 1.1 |
| chan/rt_select4_rr | buffered / t1 / p:legacy | hio-chan | kanal/tokio | 79.2 | 82.4 | 1 |
| net/idle_wake | buffered / t1 / p:balanced interrupt | hio | tokio | 46,491.8 | 47,425.8 | 1 |
| buf/alloc_free_1m | buffered / t0 / p:legacy | hio-local/hio-aligned | vec/bytes | 210.2 | 209.1 | 1 |
| buf/alloc_free_4k | buffered / t0 / p:legacy | hio-local | bytes/vec | 62.3 | 61.9 | 1 |
| buf/alloc_free_64b | buffered / t0 / p:legacy | hio-local/hio-aligned | vec/bytes | 25.3 | 24.9 | 1 |
| queue/mpmc_seg_xthread4 | buffered / t0 / p:legacy | hio-mpmc-seg | crossbeam-seg | 3,307,696 | 3,247,331.5 | 1 |
| chan/oneshot_rt | buffered / t1 / p:legacy | hio-chan | crossfire/tokio | 484.4 | 475 | 1 |
| chan/mpmc4_b100 | buffered / t0 / p:legacy | hio-chan | crossbeam/crossfire/kanal | 94.7 | 92.9 | 1 |
| slab/dense_lookup_hot | buffered / t0 / p:legacy | hio-dense | slab | 1.7 | 1.6 | 1 |
| chan/mpmc16_unbounded | buffered / t0 / p:legacy | hio-chan | crossbeam/kanal/crossfire/flume | 41.5 | 40.1 | 1 |
| fs/seq_write_1m | buffered / t1 / p:balanced interrupt | hio | smol/compio/tokio | 43,552,037.6 | 42,020,357.6 | 1 |
| buf/alloc_free_64k | buffered / t0 / p:legacy | hio-local/hio-aligned | bytes/vec | 180.1 | 173.6 | 1 |
| buf/fill | buffered / t0 / p:legacy | hio-local | vec/bytes | 70.6 | 67.8 | 1 |
| net/tcp_pipe_64k | buffered / t1 / p:balanced interrupt | hio | compio/monoio/smol/tokio | 34,566,973.7 | 32,974,563.9 | 1 |
| fs/seq_read_1m | buffered / t1 / p:balanced interrupt | hio | compio/tokio | 15,991,542.8 | 15,202,179.2 | 1 |
| queue/mpmc_round_b1024 | buffered / t0 / p:legacy | hio-mpmc | crossbeam | 20.7 | 19.6 | 0.9 |
| chan/mpsc1_b100 | buffered / t0 / p:legacy | hio-chan | crossfire/crossbeam/std/kanal | 86.2 | 79.5 | 0.9 |
| net/tcp_conn_rate | buffered / t1 / p:balanced interrupt | hio | monoio/tokio/compio/smol | 168,848.8 | 155,367.6 | 0.9 |
| chan/mpmc4_unbounded | buffered / t0 / p:legacy | hio-chan | kanal/crossbeam/crossfire/flume | 36.2 | 33.1 | 0.9 |
| chan/mpmc8_unbounded | buffered / t0 / p:legacy | hio-chan | kanal/crossbeam/crossfire/flume | 40.2 | 36.5 | 0.9 |
| chan/mpmc2_b100 | buffered / t0 / p:legacy | hio-chan | crossbeam/crossfire/kanal | 82.7 | 72.3 | 0.9 |
| chan/mpsc2_b100 | buffered / t0 / p:legacy | hio-chan | crossfire/crossbeam/kanal | 103.1 | 89.4 | 0.9 |
| chan/mpmc16_b100 | buffered / t0 / p:legacy | hio-chan | crossfire/kanal/crossbeam/flume | 135.5 | 115.7 | 0.9 |
| tls/pipe_64k | buffered / t1 / p:balanced interrupt | hio | tokio-rustls | 30,617,094.7 | 25,877,774.1 | 0.8 |
| chan/mpmc8_b100 | buffered / t0 / p:legacy | hio-chan | crossbeam/crossfire/kanal | 114.6 | 96.4 | 0.8 |
| req/https_keepalive | buffered / t1 / p:balanced interrupt | hio-req | hyper-ct | 105,020.2 | 88,275.9 | 0.8 |
| chan/mpsc1_unbounded | buffered / t0 / p:legacy | hio-chan | kanal/crossfire/crossbeam | 35.9 | 29.9 | 0.8 |
| chan/mpsc8_b100 | buffered / t0 / p:legacy | hio-chan | crossfire/crossbeam/kanal | 205.9 | 171.5 | 0.8 |
| chan/spsc_one | buffered / t0 / p:legacy | hio-chan | crossbeam/kanal/crossfire | 446.8 | 371.7 | 0.8 |
| slab/gen_lookup_hot | buffered / t0 / p:legacy | hio-gen | slotmap/slab | 2 | 1.6 | 0.8 |
| chan/mpsc4_b100 | buffered / t0 / p:legacy | hio-chan | crossfire/crossbeam/kanal | 138.2 | 112.9 | 0.8 |
| req/http_body_64k | buffered / t1 / p:balanced interrupt | hio-req | hyper-ct | 167,892.1 | 135,981.6 | 0.8 |
| chan/select4_rr | buffered / t0 / p:legacy | hio-chan | crossfire | 158.1 | 126.1 | 0.8 |
| chan/rt_spsc_park | buffered / t1 / p:legacy | hio-chan | kanal | 205.8 | 163.9 | 0.8 |
| chan/mpsc16_b100 | buffered / t0 / p:legacy | hio-chan | crossfire/crossbeam/kanal | 255.9 | 198.3 | 0.8 |
| slab/dense_insert_remove | buffered / t0 / p:legacy | hio-dense | slab | 4.5 | 3.5 | 0.8 |
| req/http_concurrent_16 | buffered / t1 / p:balanced interrupt | hio-req | hyper-ct | 41,579.6 | 31,827 | 0.8 |
| dns/cache_hit | buffered / t1 / p:balanced interrupt | hio | tokio-table | 23.7 | 17.6 | 0.7 |
| tls/echo_4k | buffered / t1 / p:balanced interrupt | hio | tokio-rustls | 122,339.8 | 90,212.1 | 0.7 |
| net/udp_pingpong | buffered / t1 / p:balanced interrupt | hio | monoio/compio/smol/tokio | 32,282.9 | 23,305.9 | 0.7 |
| net/tcp_echo_64b | buffered / t1 / p:balanced interrupt | hio | compio/tokio/smol/monoio | 35,068.5 | 25,160.8 | 0.7 |
| chan/select4_rand | buffered / t0 / p:legacy | hio-chan | crossfire | 169.5 | 116.9 | 0.7 |
| chan/rt_mpsc4_park | buffered / t1 / p:legacy | hio-chan | kanal | 275.5 | 189.6 | 0.7 |
| chan/mpmc2_unbounded | buffered / t0 / p:legacy | hio-chan | kanal/crossfire/flume/crossbeam | 46.8 | 30.9 | 0.7 |
| slab/gen_insert_remove | buffered / t0 / p:legacy | hio-gen | slotmap/slab | 5.3 | 3.4 | 0.6 |
| slab/paged_gen_lookup_hot | buffered / t0 / p:legacy | hio-paged-gen | slotmap/slab | 3.8 | 2.1 | 0.5 |
| queue/spsc_xthread_b1024 | buffered / t0 / p:legacy | hio-spsc | rtrb/crossbeam | 1,487,637.3 | 781,505.3 | 0.5 |
| queue/mpmc_xthread4_b1024 | buffered / t0 / p:legacy | hio-mpmc | crossbeam | 6,140,074.8 | 3,209,120.9 | 0.5 |
| slab/lookup_hot | buffered / t0 / p:legacy | hio-slab | slotmap/slab | 3 | 1.5 | 0.5 |
| timer/fire_sub_tick | buffered / t1 / p:legacy | hio | smol/tokio-ct | 1,058,830.4 | 421,963.9 | 0.4 |
| net/tcp_proxy_4k | buffered / t1 / p:balanced interrupt | hio | monoio/tokio/compio | 143,046.7 | 55,676.7 | 0.4 |
| slab/insert_remove | buffered / t0 / p:legacy | hio-slab | slotmap/slab | 10 | 3.4 | 0.3 |
| slab/paged_gen_insert_remove | buffered / t0 / p:legacy | hio-paged-gen | slab/slotmap | 17.2 | 4.2 | 0.2 |

![hio ನ ಅತ್ಯುತ್ತಮ ಪ್ರತಿಸ್ಪರ್ಧಿಯ ಜ್ಯಾಮಿತೀಯ ಸರಾಸರಿ ವೇಗವರ್ಧನೆ](https://x-0.kdns.fr/z0pSeNmS37_kPjxkQtgcfVs7mDWEIZdTKJ6-T1nGnpY)


ಡೇಟಾವನ್ನು `./bench/suite/bench/bench.js` ಮೂಲಕ ಪ್ರತಿಯೊಂದು ಹೋಸ್ಟ್‌ನಲ್ಲಿಯೂ ನೇಟಿವ್‌ವಾಗಿ ಕಂಪೈಲ್ ಮಾಡಿ ಸಂಗ್ರಹಿಸಲಾಗಿದ್ದು, ಮಾದರಿಗಳ ಮಧ್ಯಮ ಮೌಲ್ಯವನ್ನು ತೆಗೆದುಕೊಳ್ಳಲಾಗಿದೆ; ಮಾದರಿಯ ನಿರಪೇಕ್ಷ ವಿಚಲನವು ಮಧ್ಯಮ ಮೌಲ್ಯದ 10% ಅನ್ನು ಮೀರಿದರೆ ಅಥವಾ P95 ಮಧ್ಯಮ ಮೌಲ್ಯದ 1.5 ಪಟ್ಟು ಮೀರಿದರೆ ಮರುಪರೀಕ್ಷೆ ನಡೆಸಲಾಗುತ್ತದೆ. ವಿಚಲನ ಕಡಿಮೆಯಿರುವ ಗುಂಪನ್ನು ಆಯ್ಕೆಮಾಡಿ, ಮರುಪರೀಕ್ಷೆಯ ಸಂಖ್ಯೆಯನ್ನು ದಾಖಲಿಸಲಾಗುತ್ತದೆ. ಉಳಿದ ಸಾಲುಗಳ ಸಂಪೂರ್ಣ ಮೂಲ ಡೇಟಾವನ್ನು `bench/suite/bench/data/*.json` ನಲ್ಲಿ ಸಂರಕ್ಷಿಸಲಾಗಿದ್ದು, ಯಾವುದೇ ಸರಾಸರಿ ಲೆಕ್ಕಾಚಾರದಲ್ಲಿ ಭಾಗವಹಿಸುವುದಿಲ್ಲ.