# Feld 概念用語集 {#feld-concept-glossary}

Feld はドイツ語で「場」を意味し、Agent が動き、互いに作用し合う「場」を表します。

この文書は、Feld を構成する概念とその意味をまとめます。動作する主体と token、API、中核のオブジェクト、導出値、対応製品の抽象の順に定義します。中核のオブジェクトへの操作は [Feld daemon の機能](daemon-features.md)に、中核のオブジェクトの関係は [ER 図](er-diagram.md)にあります。

## 目次 {#contents}

- [全体像](#overview)
  - [動作する主体](#active-principals)
  - [Admin](#admin)
  - [daemon](#daemon)
- [token](#token)
  - [local token](#local-token)
  - [Session token](#session-token)
  - [internal token](#internal-token)
  - [browser token](#browser-token)
- [API](#api)
  - [Control API](#control-api)
  - [Runtime API](#runtime-api)
- [中核のオブジェクト](#core-objects)
  - [Workspace](#workspace)
  - [Actor](#actor)
    - [kind](#kind)
    - [launchSpec](#launchspec)
    - [Schedule](#schedule)
    - [宣言ファイル](#declaration-file)
  - [Session](#session)
    - [ownership](#ownership)
    - [Placement](#placement)
    - [Sub Agent Session](#sub-agent-session)
    - [observation](#observation)
    - [log](#log)
      - [transcript](#transcript)
    - [Telemetry](#telemetry)
  - [Message](#message)
    - [mailbox](#mailbox)
  - [record](#record)
    - [spawned](#spawned)
- [導出値と印](#derived-values-and-marks)
  - [outcome](#outcome)
  - [attention](#attention)
  - [turn](#turn)
  - [waiting の件数](#waiting-count)
  - [未読の印](#unread-mail-mark)
  - [skip の印](#skip-mark)
  - [overdue の印](#overdue-mark)
  - [unlinked の印](#unlinked-mark)
  - [Session metrics](#session-metrics)
  - [Runtime metrics](#runtime-metrics)
- [対応製品](#supported-products)
  - [Runtime Adapter](#runtime-adapter)
    - [Runtime](#runtime)
  - [Execution Provider](#execution-provider)

## 全体像 {#overview}

### 動作する主体 {#active-principals}

daemon が Feld の中心にあり、その周りで次の主体が動きます。

```mermaid
flowchart LR
  subgraph outside["Feld の外"]
    Human["人"]
    Script["script"]
  end
  Human --> CLI["feld CLI"]
  Human --> WebUI["Web UI"]
  Script --> CLI
  CLI -- "Control API / local token" --> Daemon
  WebUI -- "Control API / browser token" --> Daemon
  subgraph feld["Feld"]
    Daemon["daemon（store、Schedule、観測）"]
    Collector["Collector"]
  end
  Daemon -- "起動 / 観測 / 停止" --> Provider["Execution Provider"]
  Provider --> Session
  subgraph Session["Session（Runtime のプロセス）"]
    Runtime["Runtime または program"]
    Helper["Runtime Adapter の helper"]
    InnerCLI["feld CLI（Session の中）"]
  end
  Helper -- "Runtime API / Session token（Feld home の socket）" --> Daemon
  InnerCLI -- "Control API、Runtime API / Session token" --> Daemon
  Runtime -- "telemetry + telemetry token" --> Collector
  Collector -- "Runtime API / internal token" --> Daemon
```

| 主体 | 役割 | 呼ぶ API | token |
|---|---|---|---|
| 人 | 端末の CLI と Web UI から Feld を操作する | Control API | local token、browser token |
| script | Feld の外から CLI を呼び、Agent Loop を回す | Control API | local token |
| feld CLI | daemon の API を呼ぶ薄い client。外からは人と script が、Session の中からは Actor が使う | Control API、Runtime API | local token、Session token |
| Web UI | daemon が提供する、読み取り中心の画面。daemon のマシンで、または HTTPS の proxy を通して別のマシンで開く | Control API | browser token |
| [daemon](#daemon) | Feld の中核。中核のオブジェクトを保存し、Session を起動して観測し、API を提供する | | |
| Collector | Runtime の telemetry を受け取り、daemon に転送するプロセス | Runtime API | internal token |
| [Execution Provider](#execution-provider) | daemon の指示で、Session の実体を起動、特定、観測、停止する部品 | | |
| Session | Actor の一回の実行。Runtime か program のプロセス | | |
| [Runtime](#runtime) | Session の中で動く Coding Agent の製品 | | telemetry token（telemetry header に載せる） |
| [Runtime Adapter](#runtime-adapter) の helper | Runtime の子プロセスとして動き、Runtime と daemon の間を取り持つ | Runtime API | Session token |

### Admin

[local token](#local-token) か [browser token](#browser-token) を持ち、Runtime API と spool の経路を除く daemon の操作を許された呼び出し元です（pairing の管理は local token に、Sign out は browser token に限ります）。`--anonymous-read` で起動した daemon は、token の無い `GET` と `HEAD` にも Admin として応えます（[auth.md](../design/auth.md#authorization-decisions)）。これらの token で呼び出した主体は `Admin` と記録され、`Admin` は [spawned](#spawned) の `spawner` と [Message](#message) の `from` に現れます。外の端末で人が打つ `feld actor start` や `feld message send`、Web UI での操作がその例です。Actor を作り Message を送って Agent Loop を回す script は、CLI を Admin として使う一例です。Admin は Actor の外にいる主体で、Message の宛先になるのは mailbox を持つ Actor だけです。

### daemon

Feld の中核となるプロセスです。中核のオブジェクトを保存し、Session を起動して観測し、[Control API](#control-api) と [Runtime API](#runtime-api) の 2 つの面で API を提供します。Schedule の tick と定期的な観測も daemon が行います。

## token

daemon の呼び出し元は、4 種類の token で区別します。呼び出し元の identity の根拠は request に付いた token であり、request body や環境変数は identity に関わりません。発行、配布、失効の詳細は [auth.md](../design/auth.md) にあります。

| token | 使うもの | 記録される呼び出し元 |
|---|---|---|
| [local token](#local-token) | 人、script、CLI | `Admin` |
| [Session token](#session-token) | Session の中の Actor、Runtime Adapter の helper | その Session の Actor |
| [internal token](#internal-token) | Collector | |
| [browser token](#browser-token) | Web UI を開くブラウザ | `Admin` |

### local token

CLI と script が使います。daemon が発行し（時期は [`auth.md`](../design/auth.md#local-token)）、所有者だけが読める形で `$FELD_HOME/admin/` に保存します。Runtime API、spool の経路、Sign out を除く daemon の操作を許し、呼び出し元は [Admin](#admin) と記録されます。

### Session token

1 つの Session を一意に識別する token です。daemon が Session の `start` か `attach` のときに発行します。`owned` の Session には起動時に環境変数で渡し、`attach` では応答で返します。Session の中から呼ぶ操作はすべてこの token を使い、呼び出し元はその Session の Actor と記録されます。有効なのは、Session に `end` が無く、その Session に最後に発行された token である間だけです。

Runtime の telemetry header には、Session token から一方向に導いた telemetry token を載せます。telemetry token は telemetry の帰属だけに使い、daemon の API は受け付けません。

### internal token

Collector が telemetry を転送するために使います。daemon が起動のたびに発行し、Collector の設定にだけ置きます。開けるのは telemetry の endpoint だけで、telemetry の帰属は telemetry header の telemetry token で決まります。

### browser token

Web UI を開くブラウザが使います。local token の呼び出し元が daemon のマシンで発行する、短命で一回限りの pairing code との引き換えでだけ発行し、HttpOnly の cookie と、Web UI の origin に閉じた storage に置く key の組としてだけ運びます。ブラウザはそれぞれ名前を持ちます。token は daemon の起動と停止をまたいで、最後の使用から 7 日間（発行から最長 30 日間）有効です。pairing の管理を除いて local token と同じ操作を許し、加えて Sign out を許します。呼び出し元は [Admin](#admin) と記録されます。browser token と pairing code を発行し失効させるのは local token だけです。

## API

| 面 | 呼び出し元 | 対象 | token |
|---|---|---|---|
| [Control API](#control-api) | CLI、Web UI、Session の中の Actor | Feld の中核のオブジェクト | local token、browser token、Session token |
| [Runtime API](#runtime-api) | Session の隣で動く Runtime Adapter の helper、Collector | 呼び出し元自身の current Session（self） | Session token（Collector は internal token） |

### Control API

Feld の中核のオブジェクトを読み書きする面です。呼び出し元が使った token が、[spawned](#spawned) の `spawner`、[Message](#message) の `from`、stop / kill の要求元の値になります。Session token で呼べばその Session の Actor、local token か browser token で呼べば `Admin` です。

### Runtime API

Runtime の隣から daemon に事実を届け、Message を受け取る面です。telemetry、Runtime identity、Message の受信（`recv`）、既読の記録（`read`）を扱います。対象は常に呼び出し元の current Session で、これを self と呼び、主語に使います。self は、呼び出し元が提示した Session token（telemetry では telemetry token）から決まり、token の Session が閉じていれば self はありません。

## 中核のオブジェクト {#core-objects}

Feld が永続的に持つものです。

### Workspace

Actor の名前の名前空間です。すべての Actor はちょうど 1 つの Workspace に属し、`name` は Workspace の中で一意です。Workspace の key は Actor の `name` と同じ文法に従います。別の Workspace の Actor は、修飾名 `workspace/actor` で指します。新しい Actor は、指定が無ければ default の Workspace に作られます。

Workspace は `acceptFrom` を持ちます。自分の Actor が Message を受け取る、別の Workspace の Actor の一覧です。それぞれ `workspace/actor` の形で、Workspace の key の pattern と Actor の `name` の pattern を書き、`*` は任意の文字の並びを表します（`default/leader`、`*-team/*-leader`、`*/*`）。pattern は送信のたびに照合するので、後から作られた Workspace と Actor にも当てはまります。既定は空で、同じ Workspace の Actor だけがその Actor に送れます。項目を加え、取り除くのは [Admin](#admin) だけです。

default の Workspace は常に存在します。Workspace の `delete` は、default 以外で、削除されていない Actor が無い Workspace にだけ受け付けます。削除した Workspace の key は一意性の制約から外れ、同じ key での `create` は別の Workspace を作ります。削除した Workspace とその履歴は残ります。

### Actor

Feld が扱う恒久的な identity です。`id`、`name`、`kind`、任意の `launchSpec`、Job では任意の [Schedule](#schedule)、[grants](#grants)、任意の [acceptFrom](#acceptfrom)、任意の `declaredIn` を持ち、実行状態は持ちません。

- `id`：Feld が割り当てる、不透明で不変の ID。Session、Message、record は Actor を `id` で参照し、表示のときに `name` に解決する
- `name`：Workspace の削除されていない Actor の中で一意な名前。`^[a-z0-9][a-z0-9-]*$` に一致する。`update` で変えられ、`id` で参照される履歴と mailbox は新しい名前の下に現れる
- `declaredIn`：この Actor を宣言する[宣言ファイル](#declaration-file)の `name`
- `deletedAt`：論理削除の時刻

実際の実行は [Session](#session) が担い、Actor はそれらを束ねる恒久的な主体です。すべての Actor は [mailbox](#mailbox) と、ちょうど 1 つの current Session の slot を持ちます。

削除されていない同名の Actor に対する `create` は、`id` を保ったまま宣言を置き換えます。grants は保ち、acceptFrom と `declaredIn` も指定が無ければ保ちます。`declare` は同じ宣言を受け取り、Actor を一度だけ宣言に一致させます。Actor が無ければ作り、異なる Actor は `id` を保ったまま一致させ、一致している Actor はそのままにし、どの項目を変えたかを答えます。dry run として求められたときは、同じ答えを返し、何も書きません。Actor の `name` の変更と `delete` は、current Session が動いていないときだけ受け付けます。削除した Actor は `start` の対象と Message の宛先から外れ、`name` の一意性の制約からも外れます。同じ `name` での `create` は新しい `id` を持つ別の Actor を作り、削除した Actor の履歴は、その `id` での `get` からたどります。

#### kind

Actor の種類です。`create` で宣言し、以後は変わりません。

- `agent`：Agent Loop を実行の中心とする Actor。Session はループで、stop / kill の要求まで続く。Admin やほかの Session が `start` したもののほか、人が自分のために起動した Runtime を後から `attach` したものも `agent` である
- `job`：終わりのある program を実行する Actor。Session は自ら終わる有限の実行で、exit code が結果になる。[Schedule](#schedule) を持つ Job は Feld が cron で起動する。Schedule の無い Job は、Admin か別の Session の要求で Session を起動する

共通の lifecycle の中で kind によって変わる中心の規則は、「`owned` の Session が要求なしに終わったことをどう解釈するか」です。`job` は正常な完了と読み、exit code を outcome とします。`agent` は異常な終了と読みます。kind によって変わるほかの点は次のとおりです。launchSpec は `agent` では `runtime` を、`job` では `command` を持つこと。Schedule を持てるのは `job` だけであること。`attach` できるのは `agent` だけであること。そして `create` の既定の起動の振る舞い（`agent` は作成時に `start` し、`job` は作成だけを行う）です。mailbox の有無、current Session の slot の数、admission、fence、token、Provider は kind によりません。

#### launchSpec

Feld がこの Actor の Session を起動するための定義です。`runtime`（と `runtimeSettings`、`trustWorkdir`）または `command` の argv、`workdir`、`env`（Session の起動環境に加える環境変数）、`envFile`（`KEY=VALUE` の行からなるファイルの絶対 path。Feld は起動のたびにその変数を読み、`env` の下に敷く。保持するのは path だけなので、値は launchSpec にも Session の `execution` にも入らない）、`provider`、`node`、`providerOptions`（provider 固有のオプション）を持ちます。`runtime` はインストール済みの [Runtime](#runtime) の名前、`provider` はインストール済みの [Execution Provider](#execution-provider) の名前で、それぞれ `runtimeSettings` と `providerOptions` をそのまま受け取ります。`trustWorkdir`（既定は false）は、workdir が Runtime に持ち込む設定が確認なしに効くことを認める、Admin の宣言です。その扱いは Runtime Adapter ごとに決まります。launchSpec は `create` が与え、`update` は最上位の項目ごとに変え、`create` の再実行は全体を置き換えます。一回の起動の要求ではなく、Actor に恒久的に結び付いた起動の定義であり、`start`、`restart`、Schedule の tick はどれもこれを読んで Session を起動します。Session の `execution` は起動時の launchSpec の写しで、Session の [Placement](#placement) は、launchSpec の provider、node、オプションから Feld が起動時に決めた binding です。後から launchSpec を変えても、過去の Session は変わりません。

Feld が起動できるのは launchSpec を持つ Actor だけです。`attach` は Session の `execution` だけを決め、Actor の launchSpec には触れません。launchSpec の無い Actor は、`attach` だけで作られた Agent に限られます。Job は必ず launchSpec を持ちます。

#### Schedule

Job の定義のうち、実行の予定を表す部分です。launchSpec と並んで Actor に属し、`create` で宣言し、`update` で変えます。`cron`、`timezone`、`enabled`、`createdAt`、`pausedAt` / `enabledAt` を持ちます。`timezone` は IANA 名で、必須です。省いたときは、作成時に daemon が自身の local timezone に解決して保存します。`enabled` の切り替えが `pause` / `resume` です。

`enabled` な Schedule を持つ Job では、cron が発火したときに Feld が [launchSpec](#launchspec) から Session を起動します。この起動は admission に従い、拒まれた tick は `schedule.skipped` として [record](#record) に残ります。実行された tick は、`startKind` が `schedule` の Session として残ります。次の実行は導出値です。daemon が動いている間に予定時刻が過ぎたのに、Session も `schedule.skipped` も `schedule.missed` も残していない tick を overdue の tick と呼び、これも導出値です。daemon の Scheduler は、待っている tick の予定時刻を過ぎても起きないとき、または shutdown 以外で終わったとき、理由を daemon の log に記録して再起動します。再起動より前に予定時刻が来た tick と、host のスリープなどで予定時刻から 2 分以上過ぎて起きた tick は、発火させず、`schedule.missed` として record に残します。

#### grants

[Admin](#admin) が Actor の Session に許す、同じ Workspace のほかの Actor への操作の集合です。`read`、`control`、`manage-agent`、`manage-job` からなります。launchSpec と並んで Actor の宣言に属し、Admin だけが `create` と `update` で設定します。`update` は全体を置き換えます。

#### acceptFrom

Actor が Message を受け付ける相手の Actor の一覧です。同じ Workspace の Actor は `name`、別の Workspace の Actor は修飾名で書きます。[Admin](#admin) からの Message は常に受け付けます。省いた Actor は、同じ Workspace のすべての Actor と、自分の [Workspace](#workspace) が受け付けるすべての Actor から受け付けます。別の Workspace からの Message には、Workspace の acceptFrom と Actor の acceptFrom の両方が必要です。launchSpec と並んで Actor の宣言に属し、Admin と、その Actor を管理できる Session（[grants](#grants) の `manage-agent` / `manage-job`）が `create` と `update` で設定します。`update` は全体を置き換えるか、省いた状態に戻します。

#### 宣言ファイル {#declaration-file}

Workspace の Actor（launchSpec、Schedule、grants、acceptFrom）を宣言するファイルです。Admin が `feld diff` で比べ、`feld apply` で適用します。適用のたびに、ファイルの Actor を順に `declare` して Workspace を一度だけファイルに一致させ、Session の起動も停止も行いません。ファイルが Actor について省いた項目（`grants`、`acceptFrom`、Schedule の `timezone` と `enabled`）は、既存の Actor ではそのまま保たれ、新しい Actor では既定値になります。そのため、一時停止した Schedule のように人が手で設定したものは、ファイルが明示するまで残ります。ファイルの `name` は、宣言した各 Actor の `declaredIn` に記録され、prune の範囲になります。適用は、ファイルが宣言していない Actor をそのままにし、`--prune` を付けたときだけ、`declaredIn` がその `name` で、ファイルがもう宣言していない Actor を、`delete` と同じように削除します。1 つのファイルは 1 つの Workspace を扱います。形式は [CLI リファレンス](../../guide/cli.md#declaration-file)にあります。

#### labels

Actor が、自分を読む相手（Harness の dispatcher や Web UI など）に向けて、自分について宣言する状態です。ある時刻まで意図して待っていること、何を待っているか、作業の段階などを表します。各 label は `key`、任意の `until`（失効する時刻）、任意の `reason`、`by`（`admin`、または Actor の Session による場合は `actor`）、`setAt` を持ちます。`key` は `name` の文法に従い、Actor が持つ label は key ごとに最大 1 つです。key の意味は読む相手が決めます。Feld は label を保持し、`until` を過ぎたものを取り除き、設定、解除、失効をそれぞれ記録します。

Session は自分の Actor の label を、Admin は任意の Actor の label を設定し、解除します。Actor がすでに持つ key を設定すると、その label を置き換えます。持たない key を解除しても、何も変わりません。label は、解除されるか `until` を過ぎるまで、Session をまたいで残ります。daemon は `until` を過ぎてから数秒以内に label を取り除き、`label.expired` として記録し、Actor の resource event で読む相手に知らせます。

### Session

Actor の一回の実行です。Actor の current Session の slot を占め、次の世代の Session は同じ slot に入ります。Session に関わる記録は 3 つの系統に分かれます。

```
Session
├─ record          Feld が書いた事実。Actor に属し、Session で絞って読む
├─ log             Session が出したもの。session log で読む
│   ├─ transcript  agent-runtime の Session。Runtime Adapter が transcript file を transcript entry の並びに写す
│   └─ output      program の Session。stdout / stderr
└─ Telemetry       Runtime が出した計測値。Session metrics を導く
```

項目は次のとおりです。

- `start` / `end`：開始時刻と終了時刻。`end` が無ければ実行中。`endKind` が `unknown` のとき、`end` は Feld が追跡をやめた時刻
- `startKind`：どう始まったか
  - `start`：`start` の要求で、Feld が最初の世代を起動した
  - `replacement`：前の世代がある Actor に、Feld が次の世代を起動した。`start` と `restart` の要求で起きる
  - `attach`：すでに動いていた実行に Feld が取り付いた
  - `schedule`：Schedule の cron の発火で Feld が起動した
  - `sub-agent`：Runtime の中で Sub Agent として始まった。[Sub Agent Session](#sub-agent-session) を参照
- `ownership`：Feld が実行に対して持つ権限。[ownership](#ownership) を参照
- `endKind`：どう終わったか。終了の前に Feld が stop / kill の要求を記録したかどうかで区別する
  - `running`：終わっていない
  - `stopped`：要求のある終了。`end` の前に `lifecycle.stop` か `lifecycle.kill` が受理され、Provider が終了を確認した
  - `exited`：要求の無い終了。自然な終了、Runtime の停止入力、crash を Feld は区別しない
  - `unknown`：終わったことを証明できないまま閉じた。observation が `lost` / `mismatched` の Session は、次の起動要求が admission を通ったとき、または `owned` なら stop / kill が受理されたときに閉じる。`exitCode` は null
- `exitCode`：Provider が報告した exit code。Provider が報告できなかったときは null で、非ゼロとは区別する。`stopped` でも記録するが、結果としては読まない
- `planned`：`startKind` が `schedule` のとき、その tick の予定時刻
- `execution`：何が動いているか。`owned` では起動時の launchSpec の写し。`attached` では attach のときに宣言した `runtime` から導き、常に `agent-runtime`
  - `type`：実行の形
    - `agent-runtime`：[Runtime Adapter](#runtime-adapter) のある Coding Agent Runtime。Adapter が model、transcript、metrics を届ける
    - `program`：Runtime Adapter の無い任意の argv
  - `label`：表示名
  - `command`：起動した `program` の argv。Adapter が起動を管理する `agent-runtime` では null
  - `ai`：実行が model を呼ぶかどうか
- `model`：Runtime 名と model 名の組。`execution.type` が `agent-runtime` のときにある
- `placement`：実行を置いた場所。[Placement](#placement) を参照
- `lifecycle`：開始と停止についての Control Plane の記録
  - `startSettled`：Provider が `running` を観測し、開始が確定した時刻
  - `startFailed`：Session が開始しなかったことが確定した時刻。Provider が実体を作らずに起動を終えたか、Provider に起動を求める前に止まったことによる。この Session は `startSettled` を持たず、結果は開始の失敗（start failed）と表示する
  - `stop` / `kill`：stop / kill の要求と、その経過。どちらも同じ形の任意の記録で、`accepted`（要求を受理した時刻）、`requesterSessionId`（要求した Session。Admin の要求では null）、`attempt`（Provider が試みたこと）、`observed`（Provider が確認したこと）を持つ。stop を受理した後に `end` が無ければ、kill を受理する。observation が `lost` / `mismatched` の Session への要求は、`attempt` を `nothing to kill`、`observed` をその kind と記録し、Session を閉じる。それ以外の Session は、Provider が `gone` を観測したときに閉じる（`lost` / `mismatched` を観測したときは `unknown` として閉じる）。Provider が答えられなかった要求は、`attempt` を null、`observed` を `unknown` と記録し、同じ種類の次の要求で再び試みる
- log：Session が出したもの。[log](#log) を参照
- Telemetry：Session に帰属する telemetry。[Telemetry](#telemetry) を参照
- metrics：Telemetry から導く時系列。[Session metrics](#session-metrics) を参照
- observation：Execution Provider による観測。[observation](#observation) を参照

#### ownership

Feld が実行に対して持つ権限です。起動時に Session の永続的な事実として記録し、以後は変わりません。`startKind` が `attach` なら `attached`、`start` / `replacement` / `schedule` なら `owned` です。Sub Agent Session は、Feld が起動も停止もしないので、ownership を持ちません。

- `owned`：Feld が起動し、止める権限を持つ
- `attached`：既存の実行に取り付いた。Feld は起動も停止もしない

ownership は次の 2 か所で効きます。

- 操作を許すかどうか：stop / kill と `restart` は `owned` の Session にだけ受け付ける。Feld は、取り付いた実行を止めない
- 終了の解釈：`owned` の Session が stop / kill の要求なしに終わったときは、kind の規則に従って `succeeded` / `failed` / `exited` を導き、[attention](#attention) の対象になりうる。`attached` の Session では、Feld に止める権限が無いので「要求なし」の区別が成り立たず、kind によらず `ended` になる。[outcome](#outcome) を参照

ownership と [Placement](#placement) は別の軸です。Placement は Session が動く場所の binding、ownership は Feld と実行の関係です。Placement が resource ごとに持つ `created`（Feld が作った）/ `existing`（以前からあった）の区別は resource の由来で、Session の ownership とは別の項目です。

#### Placement

Session が動く場所を表す Execution Binding です。持つのは Session だけで、Actor は持ちません。`owned` の Session では、起動要求を受理したときに Feld が [launchSpec](#launchspec) から決め、実体を識別する項目（incarnation）は、Provider が resource を作った後、最初の observation と同じ transaction で記録します。`attached` の Session では、attach のときに受け取ります。

- `provider`：[Execution Provider](#execution-provider) の名前
- `node`：動かしている Node
- `workdir`：作業ディレクトリ

provider ごとの追加の項目は Provider が定め、Feld はそのまま保存します。resource ごとの `created` / `existing` の由来と incarnation もここに含まれます。

#### Sub Agent Session

Runtime の中で起動した Sub Agent の Session です。`parentSession` は親の Session を指し、`startKind` は `sub-agent` です。`start` / `end` / `parentSession` は transcript から導き、`end` は、親の Session の transcript entry が Sub Agent の完了を示した時刻です。親の Session の Placement の中で動き（`placement` は null）、lifecycle、observation、ownership は親の Session に属します。

#### observation

Execution Provider が、Session の実体について外から観測した事実です。`kind`、記録した時刻、Provider が kind とともに述べた `detail` を持ちます。Session の lifecycle とは独立で、起動要求の admission に使います。

- `running`：記録した incarnation が動いている
- `relocated`：動いているが、記録した場所から移っている
- `gone`：終わった
- `lost`：実体を見失った。終わったかどうかは分からない
- `mismatched`：記録した場所に別の実体がある
- `unknown`：観測できなかった

daemon は定期的に観測し、`observe` はいま観測させます。[record](#record) の `observation` は、最初の `running`（`startSettled`）を含め、kind が前回から変わったときだけ書きます。最新の観測時刻は `observation.at`、現在の kind を記録した時刻は `observation.since` に保ちます。`detail` は Provider の言葉で、kind と並べてそのまま表示します。

起動要求（`start`、`restart` の次の世代、Schedule の tick、同名の Actor への `attach`）の admission は、current Session の最新の observation で決まります。current Session が無ければ許します。

- `running` / `relocated`：拒む。実体が動いている
- `gone`：許す
- `lost` / `mismatched`：許す。起動の前に、前の Session を `endKind` = `unknown` で閉じる
- `unknown`、または `startSettled` より前で observation が無い：拒む。`observe` を促す

`attach` が `attached` の current Session と同じ Runtime のプロセスを指すときは、admission の対象になりません。Session は作らず、その Session の token を再発行します。

閉じた Session は再び観測せず、同じ incarnation が動き続けていても閉じたままです。

#### log

Session が出したものです。agent-runtime の Session では [transcript](#transcript)、program の Session では output（stdout / stderr の行の並び）です。`session log` は、Session の `execution.type` を見てどちらかを読みます。

##### transcript

agent-runtime の Session の log です。Runtime 自身が書く対話履歴のファイルを transcript file、Runtime Adapter が読み取りのたびに共通の形に写す各行を transcript entry、その並びを transcript と呼びます。Feld は Runtime identity を通して transcript file の場所だけを知り、内容は保存しません。Console の表示、[turn](#turn)、[Sub Agent Session](#sub-agent-session) は、どれも transcript entry から導きます。共通の形は [plugin.md](../design/plugin.md#common-shape-of-a-transcript-entry) にあります。

#### Telemetry

Runtime が出し、[telemetry token](#session-token) によって Session に帰属させた telemetry です。Runtime の OTLP exporter が出す metrics と logs も、Runtime Adapter の部品が作る gauge も Collector を通って届き、Session に結び付けて、受け取ったまま保存します。token の無い telemetry と、閉じた Session の telemetry token が付いた telemetry は保存しません。[Session metrics](#session-metrics)、[Runtime metrics](#runtime-metrics)、account の quota は、どれも読み取り時に Telemetry から導き、集計した値は保存しません。Sub Agent Session は Telemetry を持たず、その telemetry は親の Session の Telemetry に含まれます。経路と帰属の決定は [otel.md](../design/otel.md)、導出の規則は [metrics.md](../design/metrics.md) にあります。

### Message

Actor の間、または Admin から Actor に送る伝言です。次の項目を持ちます。

- `from`：送り手。Actor の `id`、または `Admin`。表示では、宛先と別の Workspace の Actor を修飾名に解決する
- `fromSessionId`：受理時点の送り手の Session。`Admin` では null
- `to`：宛先の Actor の `id`
- `toSessionId`：受理時点の宛先の current Session。無ければ null
- `accepted`：Feld が受理した時刻
- `label`：送り手が Message の種類に付ける名前。Actor の `name` と同じ文法に従う。任意で、無ければ null。一覧の絞り込みに使う
- `queued`：Runtime が本文を自身の queue に持ち、後の入力で model に渡すという事実。`read` より前に記録する。`sessionId`、`at`。`read` の無いまま Session が `endKind` の `stopped` か `exited` で閉じると取り除かれ、Message は次の Session を待つ。`unknown` で閉じた Session の Runtime は動き続けている可能性があるので、その `queued` は `read` まで残る
- `read`：既読の記録。Session の Runtime が本文を受け取ったという事実で、受け取りを確認した後に記録する。Message ごとに 1 つ。`sessionId`、`at`、`readId`（記録ごとの ID）、`fifo`（mailbox の中の位置の番号。整数）
- `preview`：本文の抜粋
- `anchor`：transcript entry が引用する Feld の ID

`from` と `fromSessionId` は `send` の token で決まります。宛先の Session は、`recv` で mailbox から `read` の無い Message を FIFO で取り出し、本文を受け取った後に `read` で既読を記録します。Runtime Adapter の helper が受け取っても、model が `feld self message recv` で受け取っても、記録は同じです。`waiting`（未読）は「受理済みで read が無い」ことから導きます。`delete` は、read も queued も無い Message にだけ受け付けます。

#### mailbox

Actor 宛ての Message の集まりです。すべての Actor が 1 つ持ち、current Session の有無によらず Message を受け付けます。Control API は宛先で絞った Message の一覧として読み、Runtime API は self の Actor の mailbox から `waiting` の Message を FIFO で取り出します。

### record

Feld 自身が残した事実です。Runtime が書く対話履歴（[transcript](#transcript)）とは別の系統で、Feld の store にあるものだけを record と呼びます。

record は Agent にも Job にも残り、`kind`、時刻、Workspace、Actor の `id` と、関わる Session があればそれを持ちます。すべての record は時間軸に沿った全体の順序を持ち、位置を指す cursor から続きを読めます。Workspace、Actor、Session、kind、時間の範囲で絞る 1 つの検索で読み、Session ごとの履歴も、見送られた tick の一覧も、この検索の結果です。

kind は 16 あります。

- `session.started`、`session.ended`
- `spawned`：[spawned](#spawned) を参照
- `message.accepted`（read が無い間は waiting と表示する）、`message.sent`、`message.read`。Message の ID と `from` / `to` を持ち、本文は [Message](#message) が持つ
- `stop.requested`、`kill.requested`
- `observation`：[observation](#observation) の kind が変わったときだけ
- `schedule.skipped`：admission に拒まれた [Schedule](#schedule) の tick
- `schedule.missed`：Scheduler が止まったか、予定時刻から 2 分以上過ぎて起きたために発火しなかった [Schedule](#schedule) の tick。理由を持つ。Session は無い
- `schedule.paused`、`schedule.resumed`：[Schedule](#schedule) の `enabled` を切り替えた `pause` / `resume`。`requesterSessionId`（要求した Session。Admin の要求では null）を持つ。Session は無い
- `label.set`、`label.cleared`、`label.expired`：設定、解除、または `until` の後に取り除かれた [label](#labels)。key を持つ。Session が設定または解除した label は、その Session を持つ

#### spawned

要求によって Session が始まったという事実の record です。`start` と `restart` の要求ごとに 1 つ残ります。次の項目を持ちます。

- `spawner`：要求した Actor の `id`、または `Admin`
- `spawnerSessionId`：要求を受理した時点の spawner の Session。`Admin` では null
- `target`：起動した Actor の `id`
- `session`：作られた Session
- `at`：時刻

`spawner` と `spawnerSessionId` は要求の token で決まります。

## 導出値と印 {#derived-values-and-marks}

中核のオブジェクトの事実から、表示のときに導く値です。導出値は元になった事実（`endKind`、`exitCode`、observation、record）と混ぜず、常にその事実と並べて表示します。

### outcome

Session の結果を表す導出値です。`endKind`、`exitCode`、ownership、kind の規則から導きます。

- `running`：実行中
- `stopped`：stop / kill の要求の後に終わった。kind によらず正常な終了
- `succeeded`：`owned` の Job が要求なしに exit 0 で終わった
- `failed`：`owned` の Job が要求なしに非ゼロの exit code で終わった
- `exited`：`owned` の Agent が要求なしに終わった
- `ended`：`attached` の Session か Sub Agent が、`endKind: unknown` 以外で終わった。Feld に止める権限が無いので「要求なし」の区別が成り立たず、kind によらずこの値になる
- `unknown`：結果を決められない。2 つの場合がある。`endKind` が `unknown` で終了を証明できない場合（ownership によらない）と、`owned` の Job が要求なしに終わったが、exit code を得られず `exitCode` が null の場合である。どちらかは、並べて表示する `endKind` と `exitCode` から読む。このうち `startFailed` のある Session は、開始の失敗（start failed）と表示し、理由として observation の `detail` を添える

### attention

Actor に対応が必要であることを示す導出値です。Actor の並べ替えに使います。Actor の最新の Session（Sub Agent Session を除く。current Session があればそれ）を評価し、次の理由のどれかが当てはまれば、その Actor は attention です。

- outcome による理由：[outcome](#outcome) が `failed`、`exited`、`unknown` のどれかである
- observation による理由：Session が current で、最新の [observation](#observation) が `lost` か `mismatched` である

[未読の印](#unread-mail-mark)、[skip の印](#skip-mark)、[unlinked の印](#unlinked-mark)は、attention とは別の印です。

### turn

current Session の Runtime が応答の途中か、入力待ちかを示す導出値です。`execution.type` が `agent-runtime` の current Session が持ち、Runtime Adapter が写した [transcript](#transcript) の最後の entry から導きます。数えるのは入力、model の応答、tool call、tool の結果の entry で、snapshot、mode の変更、Runtime が挿し込む meta entry などは飛ばします。

- `responding`：最後の entry が、入力（人の prompt、Runtime の通知）、tool call、tool の結果、または、tool call に続く応答か thinking だけの応答である
- `waiting-input`：最後の entry が、tool call で止まっていない model の応答である
- `unavailable`：transcript file を読めない。理由は [transcript の状態](../design/plugin.md#transcript-states)が示す

turn は、transcript file に書かれた事実だけから導きます。Session の読み取りは、導出に使った entry の時刻（最後の活動時刻）とともに、turn を Session に添えて返します。経過時間はこの時刻から読み、進み具合は Admin が判断します。turn は attention の理由に含まれません。

### waiting の件数 {#waiting-count}

Actor の [mailbox](#mailbox) にある `waiting` の Message の数です。current Session の有無によらず Actor に添えるので、止まっている Job に届いた報告もここで分かります。

### 未読の印 {#unread-mail-mark}

current Session がまだ読んでいない Message があることを示す、導出した印です。current Session があり、`waiting` の Message があるときだけ表示します。waiting の件数が「mailbox に未読の Message がある」ことを示すのに対し、この印は「動いている Session がそれを読んでいない」ことを示します。

### skip の印 {#skip-mark}

Schedule の tick が見送られたことを示す、導出した印です。current Session があり、その開始後に tick が見送られたときだけ表示します。

### overdue の印 {#overdue-mark}

Schedule に [overdue の tick](#schedule) があることを示す、導出した印です。Scheduler が tick を発火できていないことを外から知らせます。

### unlinked の印 {#unlinked-mark}

current Session がまだ Runtime と結び付いていないことを示す、導出した印です。current Session が `owned` の `agent-runtime` で、Runtime identity（[Runtime Adapter](#runtime-adapter) が届ける、Runtime 側の session id と transcript file の場所）がまだ届いていないときだけ表示します。起動直後の短い時間を過ぎても残るなら、Runtime は Feld と結び付く前に人の応答（workdir を信頼するかの確認など）を待っており、Message も Runtime に届きません。対応の方法は、各 Runtime Adapter の設計にあります（[Claude Code](../design/adapter/claude-code.md#workdir-trust)、[Codex](../design/adapter/codex.md#workdir-trust)）。

### Session metrics

Session の [Telemetry](#telemetry) を、読み取り時に metric ごとの時系列に写した導出値です。Session 自体は持ちません。

- `status`：Session と metric ごとの状態
  - `n/a`：その実行や Runtime に、その metric が無い。`program` の Session、Sub Agent Session（Telemetry は親の Session に含まれる）、Runtime が出さない metric、Feld に metric の規則が無い Runtime
  - `unavailable`：得られるはずの signal が、一時的または恒久的に得られない
  - `reported`：値が報告された
- `source`：`status` の根拠を示す文字列
- metric：Runtime Adapter が届けるものによる
  - token usage：`input`、`output`、`cache_read`、`cache_creation`。4 つの和が `total`
  - context window：`size` と `used_percent`。Session が進むと増え、compact で下がる
  - cost：推定の cost
  - active time：Runtime が活動していた時間
  - tool calls：tool を呼び出した回数
  - API errors、API request latency、prompt cache hit rate：API 呼び出しの質
- series：範囲を bin に区切った時系列

各 metric の出どころは Runtime Adapter の文書（[adapter/claude-code.md](../design/adapter/claude-code.md#metrics)、[adapter/codex.md](../design/adapter/codex.md#metrics)）に、集計は [metrics.md](../design/metrics.md) にあります。

### Runtime metrics

[Runtime](#runtime) に帰属する導出値です。その Runtime の Session の [Telemetry](#telemetry) から、読み取り時に導きます。metric は Session の account ごとに、Session をまたいで、それぞれの規則で集計します。account の rate limit（5 時間 / 7 日の quota）は、Runtime が報告した値をそのまま、報告した account ごとの時系列に並べます。

## 対応製品 {#supported-products}

Feld は [Runtime Adapter](#runtime-adapter) と [Execution Provider](#execution-provider) で対応製品とつながります。どちらも製品ごとに 1 つの Plugin としてインストールし、launchSpec の `runtime` と `provider` が名前で選びます。record、admission、token、metrics の規則は core が、製品固有の知識は Plugin が持ちます。Plugin の配置と契約は [plugin.md](../design/plugin.md) に、製品ごとの詳細は [adapter/claude-code.md](../design/adapter/claude-code.md)、[adapter/codex.md](../design/adapter/codex.md)、[provider/tmux.md](../design/provider/tmux.md)、[provider/herdr.md](../design/provider/herdr.md) にあります。

### Runtime Adapter

Feld が Coding Agent Runtime とつながるための部品です。Runtime ごとに 1 つあり、`execution.type` が `agent-runtime` の Session で使います。2 つの側からなります。

- 起動する側：起動の引数と環境を組み立て、Runtime identity（Runtime 側の session id、transcript file の場所、`model`）を Session に結び付け、transcript file を [transcript](#transcript) に写す
- Runtime の隣で動く側：Runtime の子プロセスとして動く helper。Session token を使い、Feld home の socket を通して [Runtime API](#runtime-api) を呼び、Runtime identity を届け、mailbox を long-poll して Runtime に Message を知らせ、telemetry に telemetry token を付ける

このほか、Runtime を止める入力、`attach` のときに Runtime のプロセスを特定する照合、`attached` の Session のための Runtime 側の準備を持ちます。

#### Runtime

インストール済みの Runtime Adapter です。名前で指し、launchSpec の `runtime` と Session の `model` がその名前を参照します。[Runtime metrics](#runtime-metrics) の帰属先です。

### Execution Provider

Session の実体を起動、特定、観測、停止する部品です。Provider ごとに 1 つあり、その名前を Placement の `provider` に指定します。Provider は次のことを担います。

- 起動：launchSpec の `providerOptions` から resource を選ぶか作り、Session のプロセスを起動する
- 特定：resource ごとの `created` / `existing` の由来と、実体を識別する incarnation を Placement に記録する
- 観測：incarnation を問い合わせ、[observation](#observation) の kind と `detail` で答える
- 停止：stop と kill を実体に伝え、試みたことと確認したことで答える
- attach：呼び出し元の環境または指定から既存の実体を特定し、Placement を組み立てる

Placement の provider 固有の項目は Provider が定めます。
