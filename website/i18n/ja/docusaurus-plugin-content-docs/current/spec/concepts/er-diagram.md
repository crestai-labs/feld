# Feld の概念の ER 図 {#feld-concept-er-diagram}

Feld が永続化する中核のオブジェクトと、その関係を示します。各項目の意味は [`glossary.md`](glossary.md) に従い、ここには識別子と関係を決める項目だけを載せます。

```mermaid
erDiagram
  Workspace ||--o{ Actor : "名前空間"
  Actor ||--o| LaunchSpec : "起動の定義"
  Actor ||--o| Schedule : "Job の実行予定"
  Actor ||--o{ Session : "実行（世代）"
  Session ||--o| Placement : "配置"
  Session |o..o{ Session : "Sub Agent (parentSession)"
  Session ||--|{ SessionToken : "発行"
  Session ||--o{ Telemetry : "届いた telemetry"
  Actor ||--o{ Message : "宛先の mailbox (to)"
  Actor |o..o{ Message : "送り手 (from)"
  Actor ||--o{ Record : "主語"
  Session |o..o{ Record : "関わる Session"

  Workspace {
    string id PK
    string key "削除されていない Workspace の中で一意"
    datetime deletedAt
  }
  Actor {
    string id PK
    string workspaceId FK
    string name "Workspace の削除されていない Actor の中で一意"
    string kind "agent | job"
    string declaredIn "宣言ファイルの name"
    datetime deletedAt
  }
  LaunchSpec {
    string runtime "インストール済みの Runtime の名前"
    string command "argv"
    string workdir
    string provider "インストール済みの Execution Provider の名前"
    string node
  }
  Schedule {
    string cron
    string timezone
    boolean enabled
  }
  Session {
    string id PK
    string actorId FK
    int generation "Actor の中の連番"
    string parentSession FK "Sub Agent Session だけが持つ"
    string startKind "start | replacement | attach | schedule | sub-agent"
    string ownership "owned | attached"
    string endKind "running | stopped | exited | unknown"
    int exitCode
    datetime start
    datetime end "無ければ current Session"
    json execution "起動時の LaunchSpec の写し"
    json lifecycle "startSettled / startFailed / stop / kill"
    json observation "最新の observation"
  }
  Placement {
    string provider
    string node
    string workdir
  }
  SessionToken {
    string token UK
  }
  Telemetry {
    string sessionId FK
    string signal "metrics | logs"
    datetime receivedAt
  }
  Message {
    string id PK
    string from FK "Actor の id または Admin"
    string fromSessionId FK
    string to FK
    string toSessionId FK
    int fifo "mailbox の中の位置"
    datetime accepted
    json read "sessionId / at / readId"
    datetime deletedAt
  }
  Record {
    int sequence PK "全体の順序"
    string kind
    datetime at
    string actorId FK
    string sessionId FK
    json data "kind ごとの項目"
  }
  TokenSecret {
    string kind "local | internal"
    string secret UK
    datetime createdAt
  }
```

## 関係についての補足 {#notes-on-relationships}

- 各 Actor が持つ `end` の無い Session は最大 1 つで、これが current Session の slot です。次の世代の Session は同じ slot に入ります
- Schedule を持つのは kind が `job` の Actor だけです。launchSpec の無い Actor は、必ず `attach` だけで作られた Agent です
- Sub Agent Session は `parentSession` で親を指し、Placement、token、Telemetry を持ちません。lifecycle と observation は親の Session に属します
- Session token は `attach` のたびに再発行されるので、1 つの Session が複数持つことがあります
- Session metrics、Runtime metrics、account の quota は、どれも読み取り時に Telemetry から導く値で、entity としては現れません
- TokenSecret は daemon の token（local token、internal token）の secret で、Session token とは分けて、中核のオブジェクトから独立して保持します。browser token も、中核のオブジェクトから独立した hash として保持します
- Message の `from` が `Admin` のとき、送り手の Actor や Session への参照はありません。`toSessionId` と `read` の中の `sessionId` は、宛先の Actor の Session を指します
- `spawned` の record は、`data` に `spawner`（Actor の `id` または `Admin`）と `spawnerSessionId` を持ちます
- Admin、Runtime、Execution Provider は永続化するオブジェクトではありません。Runtime と Execution Provider は launchSpec と Placement から名前で参照され、Admin は `from` と `spawner` の値として現れます
