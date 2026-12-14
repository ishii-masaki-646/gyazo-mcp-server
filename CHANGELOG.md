# Changelog

## 0.9.1 - 2026-12-14

Linux の `service install` が書く systemd の unit の `EnvironmentFile=` を直しました。tool の定義と設定ファイルの形式は変わりません。

### 修正

- `service install` が書く unit の `EnvironmentFile=-"<.env のパス>"` から、パスを囲むダブルクォートを外しました（`EnvironmentFile=-<.env のパス>`）。systemd は、`-` のあとのダブルクォートを含む指定を `path is not absolute, ignoring` として無視するため、サービスから `.env`（OAuth クライアントの設定）が読まれていませんでした。`ExecStart=` は、空白入りのパスを 1 つの引数にするため、これまでどおりパス全体を囲みます。

### 移行時の注意

- 0.9.0 以前に `service install` で登録した Linux のサービスは、unit にダブルクォートが残っています。`.env` で OAuth クライアントの設定を渡している場合は、`gyazo-mcp-server service uninstall` のあとに `gyazo-mcp-server service install` を実行して、unit を作り直してください。

### 変更内容

- `rmcp` を 3.12.1 から 3.13.0 に、`serde` を 1.0.229 から 1.0.230 に、`serde_json` を 1.0.154 から 1.0.157 に更新しました。いずれも `Cargo.lock` のみの更新で、設定ファイルの形式や tool の定義は変わりません。

## 0.9.0 - 2026-12-09

画像の内容を AI に確認させるための、`gyazo_download_image` と `gyazo_get_image` の `include_image` 引数を追加しました。既存のツールの戻り値や設定は変わりません。

### 追加

- 画像 ID または Gyazo URL を指定して、画像本体をローカルのファイルとして保存する `gyazo_download_image` を追加しました。画像本体 (base64) をレスポンスに含めないため、トークン消費を抑えられます。MCP の resource を読み出せないクライアントでも、保存したファイルをファイル読み取り機能 (Claude Code の `Read` など) で開くと、画像の内容を確認できます。`directory` (存在するディレクトリの絶対パス) は必須で、`file_name` を省略すると `{image_id}.{拡張子}` で保存します。ファイル名にパス区切り文字 (`/` `\` `:`) や `..` は指定できません。既存のファイルは、`overwrite` に `true` を指定しない限り上書きせずエラーになります。保存先は MCP サーバーが動作しているマシンのため、HTTP transport や Docker で利用する場合はクライアントの手元に保存されません。
- `gyazo_get_image` に、画像本体も返す `include_image` 引数を追加しました。既定は `false` で、省略時の戻り値は従来どおりメタデータのみです。`true` を指定すると、`gyazo_get_latest_image` と同様に、画像本体 (image content) とメタデータを返します。Claude Desktop の通常チャットのように、ローカルファイルも MCP resource も読めないクライアントで、画像の内容を確認するための引数です。画像本体の分だけトークンを消費するため、必要なときだけ指定してください。

### 変更内容

- `rmcp` を 3.12.0 から 3.12.1 に、`sha2` を 0.11.1 から 0.11.3 に更新しました。いずれも `Cargo.lock` のみの更新で、設定ファイルの形式や tool の定義は変わりません。

## 0.8.0 - 2026-12-02

MCP SDK (`rmcp`) を 0.8.5 から 3.12.0 に更新し、あわせて依存クレートを更新しました。後方互換のない変更を含むため、利用環境によっては下記の「移行時の注意」を確認してください。

### 移行時の注意

- `/mcp` が `Host` ヘッダーを検証するようになりました。`rmcp` 3 系が DNS リバインディング対策として、許可リストにないホストを 403 (`Forbidden: Host header is not allowed`) で拒否します。許可されるホストは、`localhost` / `127.0.0.1` / `::1`、`bind_address` (`0.0.0.0` と `::` を除く)、`base_url` のホストです。ローカル HTTP、Docker (`0.0.0.0` バインド)、`base_url` を明示した LAN 公開は、そのまま利用できます。`base_url` と異なる名前でアクセスする構成 (リバースプロキシが別のホスト名を転送する場合など) は、403 になります。
- ソースからビルドする場合 (`cargo install` を含む) は、Rust 1.89 以上が必要です。依存クレートの要求バージョンが上がったためです。`Cargo.toml` に `rust-version = "1.89"` を宣言したため、それより古い Rust では、ビルドの前にバージョン不足のエラーで停止します。Docker イメージ、Homebrew、winget、GitHub Releases のバイナリを利用する場合は影響ありません。
- tool の `inputSchema` の記述形式が、JSON Schema draft-07 から 2020-12 に変わりました。省略可能な引数は `nullable: true` ではなく `type: ["string", "null"]` のように表現され、`title` は出力されません。意味は同じで、tool 名、説明文、引数、戻り値は変わりません。
- クライアントが MCP のプロトコルバージョン 2025-06-18 を要求した場合、これまでは 2025-03-26 を返していましたが、2025-06-18 を返すようになりました。

### 変更内容

- `rmcp` を 0.8.5 から 3.12.0 に更新し、API の変更に合わせて `server.rs` と `tools/gyazo.rs` を修正しました。
- `sha2` を 0.10 から 0.11、`hmac` を 0.12 から 0.13、`base64` を 0.22 から 0.23、`dirs` を 6 から 7、`toml` を 0.8 から 1.2 に更新しました。`sha2` と `hmac` は、`digest` のバージョンが揃っている必要があるため、同時に更新しています。設定ディレクトリの場所や、保存済みの `config.toml` / `token.toml` の形式は変わりません。
- `anyhow`、`arboard`、`axum`、`clap`、`inquire`、`open`、`schemars`、`serde`、`serde_json`、`tokio`、`unicode-width`、`uuid` を、それぞれ最新のマイナー・パッチバージョンに更新しました。
- Dependabot の更新対象に Cargo の依存を追加しました。

## 0.7.1 - 2026-09-16

- 保存済み OAuth token の `access_token` が空文字になっている場合に有効なトークンとして読み込んでしまい、Gyazo API (`users/me`) への疎通確認が常に 401 Unauthorized で失敗する不具合を修正しました。`load_token` で空文字を未認証として扱うようにしました。
- `/token` エンドポイントの失敗レスポンスを RFC 6749 準拠の JSON エラー形式 (`{"error": "...", "error_description": "..."}`) に変更しました。従来はプレーンテキストで返していたため、クライアント側の OAuth エラーパーサーが JSON パースに失敗し、本来の失敗理由が埋もれてしまう問題がありました。

## 0.7.0 - 2026-08-07

- `gyazo_upload_image_from_file` tool を追加しました。ローカルファイルパスを指定して Gyazo に画像をアップロードできます。既存の `gyazo_upload_image` は呼び出し側で画像を base64 文字列に変換してチャット経由で渡す必要があり、大きな画像では転記時の欠落・破損が起きやすい問題がありました。新しい tool はディスク上のファイルを直接読み込むため、この問題を回避できます。
- `upload_image` と `upload_image_from_file` で共通の、画像本体以外のアップロードメタデータ（access_policy / title / description 等）を multipart フォームへ積む処理を `apply_upload_metadata_fields` として共通化しました。

## 0.6.3 - 2026-04-14

- 0.6.2 で導入した Claude Code 向けワークアラウンド (anthropics/claude-code#46879) が tool 呼び出し時に `MCP error -32602: request context に authorized session が含まれていません` エラーで失敗する不具合を修正しました。ワークアラウンド用の `require_mcp_bearer_token` ミドルウェアは検証済みの `AuthorizedSession` を `request.extensions_mut()` に挿入していましたが、`rmcp` の `StreamableHttpService` は HTTP リクエストの `Parts` のみを tool handler の `RequestContext::extensions` に転送し、任意の拡張は転送しません。そのため Authorization ヘッダ無しで届いた呼び出しでは tool handler 側でセッションを取り戻せずエラーになっていました。`authorized_session_from_context` を async 化し、`Parts` 経由でも取れず fallback session も無い場合に `get_verified_session` を最終フォールバックとして呼ぶように変更しました。キャッシュにヒットする限り Gyazo API への追加問い合わせは発生しません。

## 0.6.2 - 2026-04-12

- Claude Code が Streamable HTTP MCP サーバーの `/.well-known/oauth-authorization-server` エンドポイントの存在だけで "needs authentication" と判定してしまう不具合 (anthropics/claude-code#46879) に対するワークアラウンドを追加しました。保存済みの OAuth トークン、ワンショット認証トークン (`stdio --auth`)、または個人アクセストークン (PAT) が Gyazo API に対して有効な間は、well-known メタデータエンドポイントが 404 を返し、MCP リクエストを Bearer token なしでも受け付けるようになります。トークンの有効性は Gyazo API (`users/me`) への疎通確認で検証し、結果を 5 分間キャッシュします。トークンが失効するとキャッシュ期限後に well-known が復活し、通常の OAuth フローが利用可能になります。
- トークンの更新時 (`save_oauth_token` / `issue_access_token`) にキャッシュを即時無効化するようにしました。ログイン成功直後にワークアラウンドが反映されない問題を防ぎます。
- Bearer token の fallback 判定を、Authorization ヘッダが未指定の場合に限定しました。無効な Bearer token を送った場合は保存済みトークンへの fallback を行わず 401 を返します。
- dev-dependencies に `tower` (util feature) を追加しました。ミドルウェアの integration test に使用しています。

## 0.6.1 - 2026-04-09

- `gyazo_get_image` で metadata が非公開もしくは存在しない画像 (`metadata_is_public: false` でアップロードされた画像、メタデータを含まない画像、`access_policy: anyone` の他人画像など) を取得しようとすると `Gyazo image detail のレスポンスを解析できませんでした` エラーで失敗する不具合を修正しました。Gyazo API はこの種のレスポンスから `metadata` フィールドを丸ごと省略してくることがあり、`GyazoImageDetail.metadata` が Non-Optional だったため serde が `missing field metadata` でパース失敗していました (本不具合は 0.6.0 で混入したものではなく、初期実装から存在していたバグです)。`GyazoImageDetail.metadata` および `GyazoImageSummary.metadata` を `Option<GyazoImageMetadata>` に変更し、`GyazoImageMetadata` の各フィールド (`app` / `title` / `url` / `desc`) もすべて `#[serde(default)]` 付きの `Option<String>` に揃えて、フィールド欠落 / 明示 null どちらでもパースできるようにしました。再発防止テストとして「metadata 丸ごと欠落」「metadata あり + 各フィールド部分欠落」「metadata あり + 各フィールド明示 null」の 3 ケースを追加しています。

## 0.6.0 - 2026-04-09

- `service` サブコマンドに `start` / `stop` / `restart` を追加しました。Linux は `systemctl --user start/stop/restart`、macOS は `launchctl load`/`unload` を経由してサービスを操作します。Windows は `schtasks /Run` で起動し、停止は `Get-NetTCPConnection -LocalPort <tcp_port> -State Listen` から OwningProcess の PID を取得し、その PID が `gyazo-mcp-server` であることを確認したうえで `Stop-Process -Id` で停止します。タスクスケジューラから `Start-Process` で本体を切り離して起動しているため `schtasks /End` ではラッパー PowerShell しか止められず、また `Get-Process -Name` ではサービス対象でない stdio モード等まで巻き込むため、`tcp_port` を listen しているプロセスを起点に厳密に特定する方式にしています。
- Windows の `service install` / `service uninstall` / `service status` で日本語等の非 ASCII 出力が文字化けする不具合を修正しました。生成する `.ps1` の先頭で `[Console]::OutputEncoding` と `$OutputEncoding` を UTF-8 に固定し、`service status` の `schtasks.exe` 呼び出しも PowerShell 経由で UTF-8 化してから受け取るようにしました。Windows PowerShell 5.x の標準出力が既定で OEM コードページ (日本語環境では CP932) になるため、Rust 側で UTF-8 として読むと文字化けしていました。
- Windows の `service uninstall` で、タスク登録を解除したあとに実行中の `gyazo-mcp-server.exe` (HTTP transport) を検出して警告を表示するようにしました。タスクスケジューラから `Start-Process` で本体を切り離して起動しているため、`Unregister-ScheduledTask` だけでは本体プロセスが停止せず、サービス登録を解除しても動き続ける問題に気付けるようにすることが目的です。検出は `Get-NetTCPConnection -State Listen` から OwningProcess を辿り、`ProcessName` が `gyazo-mcp-server` のものに限定するため、`stdio` モードで動いているインスタンスは巻き込みません。本体プロセスを自動で停止することはしません (別ポートで手動起動した HTTP インスタンス等、サービス管理対象でないプロセスを巻き込まないため)。検出されたプロセスの停止は `Stop-Process -Id <PID> -Force` を手動で実行してください。詳細は README の Windows uninstall 注意事項を参照してください。
- Windows / macOS で `cargo build` / `cargo install` 時に `constant SERVICE_NAME is never used` の dead_code 警告が出ていた問題を修正しました。`SERVICE_NAME` 定数は Linux の systemd unit 名 / `systemctl` 引数でしか使っていないため、`#[cfg(target_os = "linux")]` でガードして他 OS では存在しないようにしました。
- CI の clippy ジョブを `ubuntu-latest` / `macos-latest` / `windows-latest` の matrix 構成に変更しました。これまで clippy ジョブが ubuntu-latest 限定だったため、Windows / macOS でだけ発生する dead_code 警告が CI で検出できず手元検証まで気付けない問題がありました (上記 SERVICE_NAME の警告がまさに該当)。再発防止として OS matrix 化します。あわせて CI のトリガーに `test/*` ブランチへの push を追加しました。リリース前に他 OS の CI 結果を実機なしで確認するためのリハーサル用ブランチとして使えます。
- Windows ビルドで `service::tests::uninstall_ps1_warns_about_running_listener_processes_without_stopping_them` テストが失敗していた問題を修正しました。生成 ps1 内のヒント表示用 `Write-Host '停止例: Stop-Process -Id <PID> -Force'` 文字列リテラルにテスト assertion `!ps1.contains("Stop-Process")` が誤マッチしていたため、`Stop-Process` を含む行は `Write-Host` (= ヒント表示) で始まることだけを確認する形に厳密化しました。あわせて main.rs の test mod で import していた `service_runtime_port_hint` が Windows ビルドで unused 警告になっていた問題も修正しました (Windows では参照する回帰テストが `#[cfg(not(target_os = "windows"))]` で除外されるため、import 自体も同じ cfg ガードで条件付きにしました)。
- CI / リリースワークフローで使っている GitHub Actions の major バージョンを最新に更新しました: `actions/checkout` v5 → v6、`actions/upload-artifact` v6 → v7、`actions/download-artifact` v6 → v8、`docker/setup-qemu-action` v3 → v4、`docker/setup-buildx-action` v3 → v4、`docker/login-action` v3 → v4、`docker/build-push-action` v6 → v7。各 release notes を確認し、本リポジトリの呼び出しに影響する破壊的変更が含まれていないこと (廃止された input/env を未使用、Node.js 24 ランタイム要件は GitHub-hosted runner で自動充足される等) を確認したうえで一括更新しました。
- `service install` / `service uninstall` を冪等にしました。`service install` は既に登録されている場合に登録処理をスキップして案内メッセージのみ表示し、`service uninstall` は登録されていない場合に解除処理をスキップして案内メッセージのみ表示します。これまでは状態を確認せずに OS のインストール / アンインストール処理を実行していたため、二重登録や存在しないタスクの解除エラーが起きる場合がありました。
- `service start` / `service stop` / `service restart` を冪等にしました。`is_running()` を OS 別に追加し、`start` は既に起動中の場合に起動処理をスキップして案内メッセージのみ表示し、`stop` は既に停止中の場合に停止処理をスキップして案内メッセージのみ表示し、`restart` は停止中の場合に「起動のみ実行します」と表示してから起動します。検出は Linux で `systemctl --user is-active --quiet` の終了コード、macOS で `launchctl list` の PID 列、Windows で設定 TCP ポートを listen している `gyazo-mcp-server` プロセスの有無で行います。判定不能 (`Unknown`) の場合は OS 別ロジックへ流して本来のエラーを返します。これにより、`schtasks /Run` の二重発火による多重起動や、`launchctl unload` の「未ロード状態でのエラー」、`stop` の「未起動エラー」が起きなくなります。
- README に独立した `Uninstall` 節を追加しました。これまで `Install` 節と `Service` 節に分散していたアンインストール関連の記述を 1 か所に集約し、(1) 事前クリーニング (OS 別: Linux / macOS / Windows / Docker) と (2) パッケージのアンインストール (エコシステム別: Homebrew / winget / cargo / Docker) の 2 段階構成で案内するようにしました。設定ファイル (config.toml / .env / token.toml / mcp_sessions.toml) の保存先一覧と任意削除手順、Windows で `access denied` が出たときのリカバリ手順も同節に含めています。サービス登録を残したままバイナリを削除すると再ログイン時にタスクスケジューラ等が存在しないバイナリを起動しようとすること、Windows では実行中バイナリを削除できないためプロセスが残っているとアンインストール自体が失敗することも理由として明示しました。
- `gyazo_get_image` / `gyazo_list_images` / `gyazo_get_latest_image` / `gyazo_search` の戻り JSON に `resource_uri` フィールドを追加しました。値は MCP resource として登録済みの `gyazo-mcp:///{image_id}` 形式で、MCP `read_resource` に渡すと画像本体のバイナリを取得できます。
- 上記 4 ツールの `tool/list` description を、戻り値の `resource_uri` を MCP `read_resource` に渡すと画像本体のバイナリを取得できることが分かるよう拡張しました。エージェントが説明文だけから resource_uri の使い方に気付けるようにすることが目的です。
- `gyazo_get_oembed_metadata` の戻り JSON に `oembed_discovery_link` フィールドを追加しました。oEmbed spec 第 4 章で定義された discovery 用の `<link rel="alternate" type="application/json+oembed" href="https://api.gyazo.com/api/oembed?url=..." title="Image shared with Gyazo" />` 形式の HTML タグで、HTML ページの `<head>` に埋め込むと oEmbed 対応クライアント (クローラ等) が画像の埋め込み情報を発見できます。`href` の URL クエリ値は RFC 3986 unreserved 文字以外を percent encode するため、HTML 属性内に直接埋め込んでも安全です。
- 同ツールの戻り JSON に `img_tag_html` フィールドを追加しました。これは oEmbed spec の構造ではなく便利機能で、`url` / `width` / `height` と `alt` から組み立て済みの `<img src="..." width="..." height="..." alt="..." />` を返します。markdown / HTML にそのまま貼り付けて画像埋め込みに使えます。oEmbed spec の予約フィールド名 `html` との混同を避けるため `img_tag_html` という名前にしています。
- 同ツールに引数 `alt` を追加しました。`img_tag_html` の `alt` 属性に使われ、省略時は `"Gyazo image"` です。`alt` と `src` は HTML 属性向けに `&` / `<` / `>` / `"` を最小限エスケープします。
- 同ツールの description を更新し、`oembed_discovery_link` が oEmbed spec 準拠の discovery タグであることと、`img_tag_html` が spec 外の便利機能であること、title 等のリッチメタデータが必要な場合は `gyazo_get_image` を併用すべきことを明示しました。

## 0.5.1 - 2026-04-06

- 動的に登録された OAuth クライアント情報 (`registered_clients`) を `mcp_sessions.toml` に永続化するようにしました。サーバー再起動後に MCP クライアント側が OAuth 再検証フローに入ると `client_id` が未登録扱いになり、再認証ループに陥っていた不具合を解消しました。既存の `mcp_sessions.toml` は `#[serde(default)]` により後方互換のまま読み込めます。
- Windows の `service install` で生成する `.ps1` を UTF-8 BOM 付きで書き出すようにしました。Windows PowerShell 5.x が BOM なし UTF-8 を ANSI コードページとして解釈し、日本語等が文字化けまたはパースエラーになる問題を解消しました。
- Windows の `service install` で生成するタスクを `powershell.exe -WindowStyle Hidden -Command "Start-Process -WindowStyle Hidden ..."` 経由で起動するようにしました。タスクスケジューラから直接 EXE を起動するとフォアグラウンドのコンソールウィンドウが残ってしまう不具合を解消しました。
- CI の test ジョブを `ubuntu-latest` / `macos-latest` / `windows-latest` の matrix 構成に変更しました。これにより `service.rs` の OS 専用テストが CI で実行されるようになりました。
- リリース CI に winget 自動更新ジョブを追加しました。タグ push 時に `vedantmgoyal9/winget-releaser` 経由で `microsoft/winget-pkgs` に更新 PR を自動投稿します。
- リリース CI のビルド matrix に `aarch64-pc-windows-msvc` を追加しました。Snapdragon X 等の Windows on ARM 向けバイナリ (`gyazo-mcp-server-aarch64-pc-windows-msvc.zip`) も GitHub Release にアタッチされます。
- リリース CI に crates.io 自動 publish ジョブを追加しました。タグ push 時に `cargo publish` を自動実行します (`CARGO_REGISTRY_TOKEN` Repository secret が必要)。
- リリース CI に `verify` ジョブを最前段に追加しました。`v<VERSION>` タグと `Cargo.toml` の `version` が一致しない場合、build / release / docker / homebrew / winget / crates-io をすべて止めます。配信チャネル間の不整合を構造的に防ぐためのガードです。

## 0.5.0 - 2026-04-04

- Docker イメージを追加しました。コンテナ内では `/.dockerenv` 検出により自動的に `0.0.0.0` にバインドします。
- `bind_address` 設定を追加しました (`config.toml` / `GYAZO_MCP_BIND_ADDRESS`)。
- `base_url` 設定を追加しました (`config.toml` / `GYAZO_MCP_BASE_URL`)。OAuth metadata 等でクライアントに返す URL を明示指定できます。
- `docker-compose.yml` を追加しました。
- リリース CI で ghcr.io と Docker Hub にマルチアーキイメージ (amd64 + arm64) を自動 push するようにしました。
- CI に Docker ビルド・起動テストを追加しました。
- Docker MCP Catalog への登録用メタデータ (`mcp-registry/`) を追加しました。
- Homebrew tap (`brew tap ishii-masaki-646/tap`) を追加しました。macOS / Linux で `brew install gyazo-mcp-server` が利用可能です。
- リリース CI で Homebrew formula のバージョンとチェックサムを自動更新するようにしました。
- winget パッケージ manifest を追加しました。Windows で `winget install ishiimasaki646.gyazo-mcp-server` が利用可能です (microsoft/winget-pkgs への PR 承認後)。

## 0.4.0 - 2026-04-04

- `service` サブコマンド (`install` / `uninstall` / `status`) を追加しました。HTTP サーバーを OS サービスとして常駐させることができます。
  - Linux: systemd user service
  - macOS: launchd LaunchAgent
  - Windows: タスクスケジューラ (ログオン時に実行)
- `env init` 完了時にサービスが未登録の場合、`service install` のヒントを表示するようにしました。
- `--config-dir` が未永続化または永続化値と不一致の状態で `service install` を実行する場合、警告と確認を表示するようにしました。
- Linux の systemd user manager の検出を `systemctl --user daemon-reload` に改善し、user manager が動作していない環境での誤登録を防止しました。
- systemd unit ファイルのパスをダブルクォートで囲み、空白を含むパスに対応しました。

## 0.3.0 - 2026-04-03

- `config` サブコマンド (`init` / `show` / `get` / `set` / `unset` / `path`) を追加しました。
- `env` サブコマンド (`init` / `show` / `get` / `set` / `unset` / `path`) を追加しました。
- `config init` で対話形式の初期設定を追加しました。OAuth アプリケーション登録のガイド、コールバック URL のクリップボードコピー、ブラウザでの登録ページ表示を含みます。
- `--config-dir` グローバルオプションと `config set config_dir` による設定ディレクトリの変更を追加しました。
- 設定ディレクトリのパスを `dirs` クレートに切り替え、Linux / macOS / Windows のクロスプラットフォームに対応しました。
- `env show` / `env get` でシークレット値を TTY ではマスク、パイプでは生値で出力するようにしました。
- `config` / `env` コマンドを `RuntimeConfig::load()` より前にディスパッチし、壊れた設定ファイルでも復旧可能にしました。

## 0.2.0 - 2026-04-03

- `stdio` transport を追加し、HTTP transport なしでも MCP client から利用できるようにしました。
- `gyazo-mcp-server stdio --auth` を追加し、MCP login 非対応 client 向けの OAuth 認証準備を可能にしました。
- 実行時設定を `config.toml`、認証情報を `.env` へ分離しました。
- `stdio --auth` の完了処理を修正し、callback 後に終了しない不具合を解消しました。
- README と運用ガイドに `stdio` 利用手順、PAT の制約、client 設定例を追記しました。
