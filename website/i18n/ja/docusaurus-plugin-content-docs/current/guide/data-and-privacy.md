# Data & Privacy

Feld は利用者のデータを外部に送りません。Feld が読むもの、書くもの、その消し方を以下に示します。

Runtime の config root とは、Claude Code では `CLAUDE_CONFIG_DIR`（未設定なら `~/.claude`）、Codex では `CODEX_HOME`（未設定なら `~/.codex`）を指します。

## Feld が送らないもの {#what-feld-does-not-send}

- daemon は loopback（`127.0.0.1` と、IPv6 のある環境では `[::1]`）で待ち受け、外部のサーバーと通信しません。CLI と OpenTelemetry Collector は同じマシンの daemon に接続し、Plugin が送る metrics（Claude Code の status line の値など）は同じマシンの Collector に届きます。
- Runtime の hook と mailbox の helper（Claude Code の Plugin Monitor と Codex の queue helper）は、Feld home の socket を通して、同じマシンの daemon に Session token 付きの request を送り、Runtime identity を届け、Message を受け取ります。
- Feld は利用統計（開発者が利用状況について集めるデータ）を送りません。Feld の Collector は、metrics を表示するために Runtime（Claude Code、Codex）の telemetry を利用者のマシンの中で受け取るもので、利用統計とは別のものです。
- 利用統計を導入する場合は opt-in（利用者が有効にしたときだけ送る）とし、[Release notes](https://github.com/crestai-labs/feld/releases) で `### Breaking` と同じ目立ち方で知らせます。
- 利用者が `tailscale serve` と `feld daemon start --allow-host` を設定すると、Web UI を別のデバイスから開けます（[CLI リファレンス](cli.md#feld-daemon-start)）。`--anonymous-read` を付けると、proxy が通した人は誰でも、Sign in せずに、transcript を含めて Admin が読めるものをすべて読めます。
- マシンの外との通信は、インストール時の `install.sh`（GitHub の Release を取得する）、[`feld doctor`](cli.md#feld-doctor)、Runtime 自身の通信（それぞれの Runtime の設定に従う）で発生します。
- `feld doctor`（と、失敗した `feld init` が示す確認）は、`https://github.com/crestai-labs/feld/releases/latest` に GET を 1 回送り、redirect から最新の Release の tag を読みます。request に載るのは User-Agent の `feld` だけで、利用者、マシン、インストール済みの版についての情報は載りません。版の比較はマシンの中で行います。daemon はこの request を送りません。

## Feld が読むもの {#what-feld-reads}

| 対象 | 場所 | 読む項目 |
|---|---|---|
| Claude Code の transcript | `<config root>/projects/<project>/<session id>.jsonl`。Sub Agent は `<session id>/subagents/agent-<id>.jsonl` と `.meta.json` | 会話（prompt、応答、thinking、tool call とその結果）と model。Web UI の Console が表示するときにその場で読む |
| Codex の rollout | `<config root>/sessions/<YYYY>/<MM>/<DD>/rollout-<start>-<thread id>.jsonl` | 会話（prompt、応答、reasoning、tool call とその結果）、context window と token の数、rate limit |
| Claude Code の account | `CLAUDE_CONFIG_DIR/.claude.json`（未設定なら `~/.claude.json`） | ファイル全体を読み、`oauthAccount.accountUuid` と `oauthAccount.emailAddress` を使う |
| Codex の account | `<config root>/auth.json` | ファイル全体を読み、`tokens.account_id`（無ければ `tokens.id_token` の中の account id）と `id_token` の中の email を使う。ほかの項目（access token、refresh token、API key など）は保存も送信もしない |
| OpenTelemetry | Runtime が daemon の Collector に送る metrics と logs | 受け取ったまま store に保存する。Session ごとに 64 MiB まで。閉じた Session のデータは 30 日後に消す。`user.email` など、Runtime が付ける属性を含む。prompt を含める設定（`OTEL_LOG_USER_PROMPTS` など）は利用者が選ぶ |
| hook の入力 | Runtime が hook に渡す JSON | `session_id`、`transcript_path`、`model`、`hook_event_name` |
| Claude Code の status line の入力 | Claude Code が status line に渡す JSON | context window と rate limit。入力全体を、利用者自身の status line のコマンドにそのまま渡す |
| Runtime の設定 | Claude Code は `<config root>/settings.json`、Codex は `<config root>/hooks.json` と `<config root>/config.toml` | `feld init` と `feld uninstall` が書き換える項目（[Feld が書くもの](#what-feld-writes)） |
| プロセス | `ps` と、attach する Claude Code のプロセスの環境変数 | 開始時刻、コマンド、親プロセス。環境変数は、`OTEL_EXPORTER_OTLP_ENDPOINT` が Feld の Collector を指しているかを確かめる |

## Feld が書くもの {#what-feld-writes}

### Feld home

`~/.feld`（`FELD_HOME`）は、所有者だけが開けるディレクトリ（`0700`）です。`admin/` には Admin だけが読むファイルを置き、それ以外は Session の中のプロセスも読みます。

| 場所 | 内容 |
|---|---|
| `admin/feld.db`（と `-wal`、`-shm`） | store。Workspace、Actor と launchSpec、Session、Message、Telemetry |
| `admin/api-token`、`admin/collector.json`、`admin/ui-pair/` | local token、Collector の設定、`feld ui` の Sign in ページ |
| `sessions/<id>/` | Session ごとのファイル。Job の出力（`console/output.jsonl`）と、Runtime Adapter が Session に渡すファイル（owned の Claude Code では `runtime/settings.json`） |
| `daemon.log`（と `.1`–`.4`） | daemon の log。10 MB ごとに切り替え、5 世代を残す |
| `plugins/` | `feld init` が置いた Plugin |
| `prepared/` | `feld init` が置き換えた Runtime の設定の元の値 |
| `tokens/`、`self-index/`、`daemon.json`、`daemon.sock`、`spool/` など | Session token、daemon と Collector の記録、Runtime の hook と helper が daemon に接続する socket（Feld home の path が socket には長すぎる場合は、一時ディレクトリの `feld-<uid>/` に置く）、spool、lock |

### Runtime の config root {#runtime-config-roots}

`feld init` が Runtime Adapter を通して次のものを書きます。利用者の既存の値を置き換える項目や既存の値につなぐ項目と、Runtime の sandbox を広げる項目では、書く値を示して同意を求めます（`--yes` は同意を与えます）。

- Claude Code：`skills/feld/`（skill、hook、Plugin Monitor、helper を収めた Claude Code の plugin）と、`settings.json` の `otelHeadersHelper` と `statusLine`
- Codex：`skills/feld/`（skill と helper）、`hooks.json` の Feld の hook、`config.toml` の `[sandbox_workspace_write]` の `writable_roots` に加える spool（`<Feld home>/spool/shared`）。hook の信頼は Codex が `config.toml` に記録する

### shell の設定ファイル {#shell-config-files}

`eval "$(feld env)"` は、利用者が shell の設定ファイル（zsh なら `~/.zshrc`、bash なら `~/.bashrc` など）に置く 1 行です。その shell から起動した Runtime は、Feld の Collector に telemetry を送ります。

### 記録の中の秘密情報 {#secrets-in-records}

- 会話の記録（Claude Code の transcript と Codex の rollout）と Job の出力は、手を加えずに保存し、Web UI の Console にそのまま表示します。Feld が伏せるのは Feld 自身の token だけです。
- launchSpec の引数（`command`）、`env`、`runtimeSettings`（環境変数を含む）には秘密情報を書かないでください。launchSpec は store に保存され、API と Web UI から読めます。秘密情報は `envFile`（`--env-file`）に置きます。launchSpec に残るのはその path だけで、値は daemon が起動のたびに読みます。
- 別のデバイスからのアクセス（`tailscale serve`）を設定したときや画面を共有したときは、記録の中の秘密情報が画面に現れます。

## データを消す {#removing-data}

| 手段 | 消えるもの | 残るもの |
|---|---|---|
| `feld uninstall` | Runtime の config root に書いたもの（元の値に戻す。`feld init` の後に利用者が変えた値は残す）と、Feld home の設定（Plugin、token、daemon の記録と log、spool） | `sessions/` と store |
| `feld uninstall --purge` | 上に加えて、`sessions/` と store | — |

- Telemetry は、上限と保存期間に従って daemon が消します（[Feld が読むもの](#what-feld-reads)）。それ以外の記録を実際に消す手段は `feld uninstall --purge`（履歴をすべて消す）です。`feld actor delete`、`feld workspace delete`、`feld message delete` は一覧から隠すだけで、記録は store に残ります。
- Claude Code の transcript と Codex の rollout は Runtime が管理し、それぞれの Runtime の config root に残ります。
- shell の設定ファイルの行は手で取り除きます。`feld uninstall` の `next:` の出力が、その行のあるファイルを示します。
