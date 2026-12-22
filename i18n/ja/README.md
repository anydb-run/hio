# hio

ストレージエンジンとマルチパスネットワーク転送向けに設計された、コア単位のシングルスレッドで動作するクロスプラットフォームの低メモリ非同期ランタイム。

各実行コアが専用のイベントループとメモリプールを独立して動作させ、ホットパスではアトミック操作とロック競合を排除します。また、高同時実行のピークが過ぎると、空き物理メモリを自動的にOSへ返却します。

## パフォーマンス評価

11台の実機でネイティブコンパイルし、`tokio`、`smol`、`compio`、`monoio` 及び各種チャネル、キュー、バイトバッファライブラリと同一マシンで比較。Linux（x86_64、aarch64）、macOS、Windows をカバーし、比較可能なシナリオは計 103 件。全シナリオの幾何平均速度比は ×1.4（1 以上は hio が高速であることを示す）：

| プラットフォーム | ホスト数 | 幾何平均加速比 |
|---|---:|---:|
| Linux x86_64 | 5 | 1.3 |
| Linux aarch64 | 2 | 1.4 |
| macOS aarch64 | 2 | 1.7 |
| Windows x86_64 | 1 | 1.7 |
| Windows aarch64 | 1 | 1.6 |

同期原語（×6.6）、DNS 解決（×4.4）、タイマー（×3.8）、シグナル（×3）、タスク派生（×2.6）がリード、チャネル・ネットワーク・リクエストクライアントはベースライン（×1）に追いつき、スロットテーブル（×0.7）のみが未だ後れ。改善事項は [issue](https://atomgit.com/anydb/hio/tree/main/issue/todo) に記録。カテゴリ別集計、シナリオ別比較、各マシン詳細は [評価レポート](https://atomgit.com/anydb/hio/blob/main/bench/suite/i18n/zh/README.md) を参照。

## 主な特長

- 単一コアスケジューリング：56 バイトのバイアス付きカウントタスクヘッダ、2 KB の固定レディリングと侵入型オーバーフローリスト、4 KB のビットマップ階層タイマホイール。単一コアのリサイディングメモリは 64 KB 未満、ホットパスではアトミック命令を一切使用しない。
- 物理ページの弾性回収：4 KB マイクロページ二層ビットマップスロットテーブルとゼロディスクリミナント `PagedGenSlab` に単調世代下界を組み合わせて誤ヒットを防止、5 段階ページアラインバッファプールのスライディングウォーターマークにより物理メモリを自動返却。`hio_tcp` の `idle` モジュールと組み合わせ、Linux 上で 20,000 本のアイドル TCP コネクションの 1 コネクションあたりヒープ占用はわずか 15 バイト（総ヒープメモリ 311.2 KiB、詳細は [hio_tcp::idle](https://atomgit.com/anydb/hio-net/blob/main/tcp/src/idle.rs) と [hio_bench_mem](https://atomgit.com/anydb/hio/tree/main/bench/mem) を参照）。
- ネイティブ全プラットフォーム対応ドライバ：Linux は現代的カーネル（5.1+）でデフォルトとして `io_uring` を使用しカーネルのオフロードを維持、旧カーネルや制限付きコンテナでは自動的に `epoll` にフォールバック。`RuntimeBuilder::backend` / `Backend` または `HIO_LINUX_BACKEND` で指定でき、`Runtime::backend()` で実際のバックエンドを照会可能。macOS は大小コアのサービスレベルとイベントバイトヒントに対応、Windows はゼロバイトの死活確認とスレッドレスな I/O リングを統合。各プラットフォームは独立したパッケージでコンパイルを分離。
- プラットフォーム適応型チューニング：ビルド時に低電力モード、cgroup の CPU クォータ、NUMA ローカルノードを検出し、自動的に割り込み待機へ切替え、カーネルポーリングスレッドを回避しローカルノードでリングキューを割り当て。ブロッキングスレッドはプラットフォームごとに降格（macOS はバックグラウンドサービスレベル、Windows は EcoQoS、Linux は省電力コア集合に制限）、`HIO_LOW_POWER`、`HIO_CGROUP_CPU_QUOTA`、`HIO_NO_NUMA_LOCAL` でオーバーライド可能。
- 能力の直交スライス：ネットワーク基盤、ストリーミング転送、データグラム、ローカルドメインソケット、ファイル入出力、DNS 解決、暗号化転送、コンテンツ圧縮、ハイパーテキストリクエストが互いにデカップリングされており、必要に応じて feature を有効化すればよく、未有効モジュールのコンパイルオーバーヘッドはゼロ。
- 純粋な所有権の借用：スタック全体が所有権の借用とマネージドウィンドウに基づくゼロコピーモデルを採用し、暗号化ストリームでは二重バッファリングなしのインプレース暗号化・復号とカーネルオフロードに対応、リクエストエンジンではインラインサイトキーとワード幅のベクトルスキャンを使用します。

## 階層化されたパッケージ構成

ワークスペースは依存方向で階層化：コントラクト、基盤、POSIX 基盤、バックエンド、スケジューリング、ドメインとプロトコル、アプリケーション、ファサード、さらにランタイム横断評価スイート。各層は下層のみを依存し、メンバーは独立して公開可能。

1. 契約層：`hio_trait`（バッファ分解プロトコル、ハードウェアトポロジー、クロスコアウェイクアップおよび直交ドライバ特性）。
2. 基盤層：`hio_slab`（侵入型リンクリストと微小ページスロットテーブル）、`hio_buf`（生ポインタ分解、非原子スライスバッファ、5 段階メモリプールと汎用ストリームコンビネータ）、`hio_queue`（クロスプロセスロックフリー共有メモリリング、シーケンスロックスロットテーブルとアドレス待機同期）。
3. POSIX 基盤層：`hio_posix`（Linux と macOS のバックエンドで共有される POSIX ラッパー）、`hio_linux_sys`（2 つの Linux イベントループで共有されるシステム原語）、`hio_fsblock`（ブロッキングファイルエンジン、`fs_driver_impl!` によりファイルドライバフォワードを生成）、`hio_reactor`（2 つの POSIX イベントループで共用されるレディエンジン、`tcp_driver_impl!`、`udp_driver_impl!`、`net_driver_impl!`、`uds_driver_impl!` によりソケットドライバフォワードを生成）。
4. バックエンド層：`hio_uring`（ラッパーなしで `io_uring` リングに直接接続、マルチショットウェーターが `multishot` ステートマシンを共有）、`hio_linux`（`io_uring` と `epoll` の自動アダプテーション）、`hio_epoll`、`hio_mac`、`hio_win`、メモリ専用の確定的カオステストバックエンド `hio_mock`、ベアメタルバックエンド `hio_bare`。`hio_epoll` と `hio_mac` のソケット・ファイルドライバは基盤層のマクロで生成され、イベントループ、公開ハンドル、プラットフォームシステムコールのみを保持する。
5. スケジューラ層：`hio_exec`（シングルコアイベントループと遅延起動ブロッキングプール）、`hio_sync`（スタックインラインのゼロヒープ割り当て同期プリミティブ）、`hio_mesh`（オンデマンド遅延割り当てクロスコアチャネルメッシュ）、`hio_chan`（ブロッキングおよび非同期ロックフリーチャネル）。
6. ドメイン層およびプロトコル層：`hio_signal`、`hio_net`、`hio_tcp`、`hio_udp`、`hio_uds`、`hio_fs`、`hio_dns`、`hio_tls`、`hio_req`、クライアントとサーバーで共有する `hio_http_base`（HTTP/1.1・HTTP/2・HTTP/3 共通のフィールド文法、Huffman、プレフィックス整数）、`hio_compress`（RFC 9110 `Accept-Encoding` 交渉、ゼロ `dyn` 符号化/復号化コントラクト、Zstandard/Brotli/gzip 実装）、`hio_h2`（HPACK、RFC 9113 フレーム符号化/復号化、単一コア世代ブロードキャストゲート）、`hio_http1`（SIMD コントロールバイトスキャン、RFC 9110 token テーブル、フィールド行分割、プリードウィンドウ、chunked 復号化）。
7. アプリケーション層：`hio_srv`（HTTP/1.1・HTTP/2・HTTP/3 サーバー）、`hio_srv_mw`（汎用 HTTP ミドルウェア：信頼クライアント IP、CORS、リクエストボディサイズ制限、リクエスト応答時間）、`hio_restart`（ゼロダウンタイムリスニング引き継ぎと eBPF によるトラフィック振り分け）、`hio_quic`（QUIC 転送）、`hio_quic_dcid`（QUIC 目的接続 ID レイアウト、ユーザーモードスタックと eBPF リスタートルーティングで共有）、`hio_h3`（HTTP/3 と QPACK）、`hio_cert`（単一コア動的証明書キャッシュ）、`hio_cert_trait`（証明書ロードコントラクト）。

8. ファサード層：`hio_macro`（純標準ライブラリ・ゼロ依存のプロシージャマクロ）およびトップレベル静的アセンブラジ・ファサード `hio`（パッケージ名とライブラリ名とも `hio`、内部チューニングと配線シンボルは `#[doc(hidden)]` でシール）。
9. 評価スイート：`hio_bench`（ランタイム横断の性能ベンチマーク）および `hio_bench_mem`（隔離プロセスにおけるアイドル接続メモリの検証）。

RPC カーネル、デバイス Cookie と認証コード抽出器、ゼロマクロコードジェネレーターは独立リポジトリ [hix](https://atomgit.com/net3/hix)（`hix`、`hix_cookie`、`hix_captcha`、`higen`）に分離、ブラウザランタイムは `@i18n.site/icode` に配置。ソースから両リポジトリをビルドする場合は `hix` を本リポジトリの同一階層ディレクトリ（`../hix`）にチェックアウトする必要がある。公開済み crate を利用するみの場合はバージョン指定で本ランタイムに依存すればよく、ソースのチェックアウトは不要。

## 使用方法とインターフェイス

タスクの分割とアーキテクチャの変遷については、[issue](https://atomgit.com/anydb/hio/tree/main/issue) を参照してください。ファサードパッケージのパッケージ名は `hio`、ライブラリ名は `hio` です。

ファサードはデフォルトで `macro`、`epoll`、`uring` を有効化。以下の一核サンプルでは `req` feature の有効化が必要（暗黙的に `tcp`、`dns`、`tls`、`fs` および完全な `zstd`/`br`/`gzip` 圧縮を含む）。多核サンプルでは `tcp` の有効化が必要。

`srv` または `req` を有効化した場合、ファサードはデフォルトで 3 アルゴリズム圧縮をカスケード。単一アルゴリズムのみを保持するには `compress-zstd`、`compress-br`、`compress-gzip` スライスを使用、交渉とコントラクトのみが必要（符号化/復号化器をリンクしない）場合は `compress` を使用。

ファサードはさらに `hio::slab` 汎用スロットテーブル、`hio::http` ワイヤーフォーマット文法と符号化/復号化、`hio::compress` コンテンツエンコーディングコントラクト（`Encoding`、`Codec`、`CodecChain`、`DecodeLimit` 及各アルゴリズム設定）、`hio::mock` 決定論的テストバックエンドを公開。プロトコル実装とテストを直接再利用でき、下位パッケージへの直接依存は不要。

シングルコアでの最小実行例：

```rust
#[hio::main]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    // クライアントを作成して HTTPS リクエストを送信し、レスポンスボディ全体を読み取る
    let client = hio::req::Client::new(std::rc::Rc::clone(ctx.driver()))?;
    let body = client.get("https://example.com").send().await?.into_buf().await?;
    println!("received {} bytes", body.len());
    Ok(())
}
```

### 簡便インターフェース

`hio::tcp` ファサードに、現在のコアに基づく利便関数を追加し、`NetCore` の手動作成が不要になりました：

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

- `listen` / `listen_reused`：現在のランタイムコア上でリッスンアドレスをバインドします。後者はアドレス再利用を有効にします。
- `connect`：数値アドレスに接続します。
- `connect_host`（`dns` 特性が必要）：IP リテラルは直接接続；ドメイン名は A/AAAA 交錯解決し各アドレスでオフセット競合、不良ファミリやデッドアドレスは 1 RTT の端数しか損失しない。
- `hio::current_resolver` / `hio::try_current_resolver`：カレントコアのスレッド内リゾルバを取得。

バッファとファイル側の簡便インターフェース：

- `hio::buf::ReadRentExt::append(buf)`：`Vec` の残容量に直接読み込み、長さを拡張します。空き容量が0の場合は `Ok(0)` を返し、中間アロケーションを発生させません。
- `AsyncWriteAtRent::write_at(&self, buf, off)`：位置付き書き込みが共有レシーバに変わり、バックエンドは明示オフセットで送信します。複数の重複しない区間への書き込みを同時にインフライトにできます。

マルチコア対称リスニングの例（コア間キューのオーバーヘッドゼロ）：

```rust
#[hio::main(core_cnt = 4, mode = "each")]
async fn main(ctx: hio::CoreCtx) -> std::io::Result<()> {
    use hio::buf::AsyncWriteRent;
    // リッスンアドレスをバインドして再利用する
    let core = hio::net::NetCore::new(std::rc::Rc::clone(ctx.driver()));
    let listener = hio::tcp::TcpListener::bind_reused(core, "0.0.0.0:8080")?;
    listener
        .serve(async |mut stream, _peer| {
            // 管理ウィンドウ受信、そのまま書き戻し（`write` はペイロードサイズに応じてゼロコピーをアダプティブ適用）
            let buf = stream.recv_managed().await?;
            let (res, _) = stream.write(buf).await;
            res.map(|_| ())
        })
        .await?;
    Ok(())
}
```
