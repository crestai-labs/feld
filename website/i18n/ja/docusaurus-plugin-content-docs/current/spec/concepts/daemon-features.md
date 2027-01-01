# Feld daemon の機能 {#feld-daemon-features}

Feld の機能を抽象的な形で整理します。API、CLI、Web UI はこれらの機能の上に作られています。

機能は、Feld の外から Actor と Session を操作する Controller 向けのものと、Session の隣で動く Runtime 向けのものに分かれます。動詞は `<noun> <verb>` と書きます。CLI では `feld <noun> <verb>`、Control API では resource に対する method として表します。Runtime 向けの動詞は `self` を主語に取り、`self` は呼び出し元自身の current Session を指します。`delete` は `deletedAt` を記録する論理削除で、削除済みのものは、削除済みを含む `list` から参照します。検索は `list` の filter として表します。Actor と Session の機能は、対象の kind（Agent / Job）ごとに振る舞いを分けて書き、`-` はその kind が対象外であることを示します。

## 目次 {#contents}

- [Controller 向けの機能](#features-for-a-controller)
  - [Actor](#actor)
  - [Session](#session)
  - [Workspace](#workspace)
  - [Message](#message)
  - [Metrics](#metrics)
  - [Daemon](#daemon)
  - [Browser](#browser)
- [Runtime 向けの機能](#features-for-a-runtime)
  - [self](#self)

## Controller 向けの機能 {#features-for-a-controller}

### Actor

| 機能 | 動詞 | Agent | Job |
|---|---|---|---|
| 作成 | `actor create` | Feld に新しい Agent を作る。Session を持たせるかを選べる | Feld に新しい Job を作る。すぐに起動するかを選べる |
| 更新 | `actor update` | Agent の名前、（次の）起動場所、model を変える | Job の名前、起動の schedule、コマンドなどを変える。Schedule の有効化と無効化（`pause` / `resume`）を含む |
| 宣言 | `apply` / `diff` | Agent を宣言ファイルの宣言に一度だけ一致させる、または差分を示す | Job を宣言ファイルの宣言に一度だけ一致させる、または差分を示す |
| 削除 | `actor delete` | 既存の Agent を論理削除する | 既存の Job を論理削除する |
| 詳細の参照 | `actor get` | Agent の詳細を示す | Job の詳細を示す |
| 一覧（検索） | `actor list` | Agent を検索する | Job を検索する |
| label の設定 / 解除 | `actor label set` / `clear` | Agent の [label](glossary.md#labels) を設定または解除する | Job の label を設定または解除する |

### Session

| 機能 | 動詞 | Agent | Job |
|---|---|---|---|
| 起動 | `actor start` | Feld に新しい Agent Session を作る。暗黙には何も作らない。admission を通ることが必要で、spawned の record が残る | Job を起動する。暗黙には何も作らない。admission を通ることが必要で、spawned の record が残る |
| attach | `actor attach` | 動いている Runtime のプロセスに Agent Session を取り付け、Feld に登録する。Actor が無ければ作る。このとき Session token を発行（再発行）する * | - |
| 再起動 | `actor restart` | 動いている Agent Session を止め、同じ slot で次の世代を起動する | 動いている Job を止め、同じ slot で次の世代を起動する |
| 停止 | `session stop` | 動いている `owned` の Agent Session を終える。Sub Agent も対象だが、対応しないものもある | 動いている Job を終える |
| 強制終了 | `session kill` | 動いている `owned` の Agent Session を強制的に終える。Sub Agent も対象だが、対応しないものもある | 動いている Job を強制的に終える |
| 詳細の参照 | `session get` | Session の metadata（model や実行環境などの起動 parameter、spawner、stop / kill の要求元、outcome、最新の Observation）を示す | Job の Session の metadata（model や実行環境などの起動 parameter、spawner、stop / kill の要求元、outcome、最新の Observation）を示す |
| 一覧（検索） | `session list` | Agent Session を検索する | Job の Session を検索する |
| log の参照 | `session log` | Agent Session の会話の log（transcript）を見る | Job のアプリケーションの log（stdout / stderr）を見る |
| metrics の参照 | `session metrics` | Agent Session の metrics を示す | - |
| record の参照 | `record list --session` | Agent Session について Feld 自身が残した record（誰が起動を要求したか、Message の受理と既読など）を示す | Job の実行について Feld 自身が残した record（実行が見送られたか、見送りの理由、stop / kill の要求元など）を示す |
| record の一覧（検索） | `record list` | Session の record を検索する。Timeline の矢印の元になる | Job の実行の record を検索する |
| observation の再取得 | `session observe` | User -> Daemon -> Execution Provider の経路で Observation（生存など）を取り直させる | User -> Daemon -> Execution Provider の経路で Observation（生存など）を取り直させる |

\* token の再発行が意味を持つのは attached の Session だけです。token は self index に保持され、マシン上の cache のように振る舞うので、失われたときに再発行が必要です。再発行は、同じ Runtime のプロセスへの `attach` で行います。

### Workspace

| 機能 | 動詞 | 説明 |
|---|---|---|
| 作成 | `workspace create` | 新しい Workspace を作る |
| 更新 | `workspace update` | Workspace を更新する |
| 削除 | `workspace delete` | Workspace を論理削除する |
| 詳細の参照 | `workspace get` | Workspace の詳細を示す |
| 一覧（検索） | `workspace list` | Workspace を検索する |

### Message

| 機能 | 動詞 | 説明 |
|---|---|---|
| 送信 | `message send` | Actor に Message を送る |
| 削除 | `message delete` | 送信済みで、まだ Runtime に渡していない Message を削除する |
| 詳細の参照 | `message get` | Message の詳細を示す |
| 一覧（検索） | `message list` | Message を検索する（from、to など） |

### Metrics

| 機能 | 動詞 | 説明 |
|---|---|---|
| Runtime metrics の参照 | `runtime metrics` | Runtime ごとの Session metrics の集計と、account の quota（Claude Code の 5 時間 / 7 日など）を得る |

### Daemon

| 機能 | 動詞 | 説明 |
|---|---|---|
| 起動 | `daemon start` | Daemon を起動する |
| 停止 | `daemon stop` | Daemon を止める |
| 再起動 | `daemon restart` | Daemon を止めて起動し直す。追加、更新した Plugin を反映する |
| 状態の参照 | `daemon status` | Daemon の状態を示す |

### Browser

Web UI を開くブラウザの browser token を扱います。

| 機能 | 動詞 | 説明 |
|---|---|---|
| pairing code の発行 | `ui pair` | ブラウザが browser token と引き換える、短命で一回限りの code を発行する |
| 一覧 | `browser list` | 有効な browser token を一覧する |
| 失効 | `browser revoke` | browser token を失効させる |

## Runtime 向けの機能 {#features-for-a-runtime}

### self

| 機能 | 動詞 | 説明 |
|---|---|---|
| Session の取得 | `self get` | 呼び出し元自身の Session を示す（Agent / Job） |
| token の取得 | `self token` | 呼び出し元自身の Session token を示す（Agent / Job） |
| Telemetry の受信 | `self telemetry` | Telemetry を受け取る。self は telemetry header の telemetry token で決まる（Agent） |
| Runtime の特定 | `self runtime` | Claude Code や Codex の hook から、自身の session id、model 名、transcript file の場所を Feld に届ける（Agent） |
| Message の受信 | `self message recv` | 呼び出し元の mailbox から未読の Message を FIFO で取り出す。long-poll で到着を待てる（Agent / Job） |
| Message の既読 | `self message read` | 受け取った Message を既読にする（Agent / Job） |
| 状態の宣言 | `self label set` / `clear` | 呼び出し元自身の Actor の [label](glossary.md#labels) を設定または解除する（Agent / Job） |
