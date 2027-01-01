# Feld Web UI の view {#feld-web-ui-views}

Web UI と CLI が描く読み取り専用の画面を定義します。使う概念は[用語集](../spec/concepts/glossary.md)に従います。

## Console

Session ごとの読み取り専用の view です。Session の `log` を表示します。agent-runtime の Session では transcript（Runtime Adapter が transcript file を共通の形に写した transcript entry の並び）を Conversation view か All events view で、program の Session では stdout / stderr を log view で表示します。どちらにも Session の [record](../spec/concepts/glossary.md#record) を挿し込みます。位置は、その record の ID を引用する transcript entry の位置で、無ければ時刻で決めます。Console は入力を送りません。

`spawned` は、起動された側と起動した側の両方の Console に挿し込み、互いの行に link します。All events view と log view はすべての kind を挿し込みます。Conversation view は Control Plane の要求と Message（`session.started` / `ended`、`spawned`、`stop.requested` / `kill.requested`、`message.accepted` / `sent` / `read`）を挿し込みます。

record の行は、何が起きたかを 1 行で示します。record の kind と ID、transcript entry との対応、事実は、行の `N facts` から開く台帳にあります。ほかの Console や Job への link は行に現れます。

Message の record はメールの形で示します。見出しに配送の状態、その下の行に相手の Actor（送り手の Console では `To`、受け手の Console では `From`）、続いて本文の全体を表示します。長い本文は冒頭だけを表示し、切り替えで全文を開きます。

## Actor card

Actor ごとの view です。Actor の名前、Agent の `⋮` メニューの `Agent…`、Schedule の列、見送られた tick の印、Console の record の link から開きます。Actor の事実（Kind、launch spec、grants、labels、宣言している宣言ファイル、Mailbox、Sessions）と Session の一覧を表示し、Session の行からその Session の事実と Console に進みます。事実の中の launch spec はすべての項目を表示します。env は名前だけ、envFile は path だけを表示し、runtimeSettings と providerOptions では、名前に key、token、secret、password、credential を含む値を伏せます。Job では、Schedule の節（Enabled、Cron、Next run）に Pause / Resume と Edit があります。Agent では、Agent の節に launch spec と最新の Session の差分、そして Edit があります。差分は、Feld が launch spec から起動した Session（`owned`）の runtime（コマンドを持つ Actor ではコマンド）、workdir、Provider、Node を比べ、`attached` の Session は比べられないことを示します。Edit は、名前、Job の cron と timezone、launch spec の form を同じ場所に開き、launch spec の無い Agent には launch spec を与えます。form は env、runtimeSettings、providerOptions の同じ名前の値を伏せ、伏せたままの値は元の値として保ちます。current Session が動いている間、名前は変えられません。Session の一覧には Schedule が見送った tick も含まれ、見送られた tick から開いたときは、その行を強調します。

## Timeline

Actors ページの view で、Actor ごとの帯に、時間軸に沿って Session を描きます。描くのは Feld がその Session を持っていた時間です。Sub Agent Session は、親の Session の開始以降の部分を親の帯の中に描きます。Live の範囲と過去の範囲は同じ規則に従います。attach より前の Sub Agent Session の transcript entry は、親の Console に残ります。

All workspaces では、帯を Workspace ごとの lane に分けます。default の Workspace を先頭に、あとは key の順に並べ、表示する帯の無い Workspace は省きます。lane は見出しの行で始まります。見出しの行には、その Workspace を選ぶ Workspace key、lane の Actor、current Session、attention の必要な Actor の数、その Workspace での New actor があります。見出しの行で lane を見出しだけに折り畳み、Reset layout で開きます。lane の中では帯を Actor の名前だけで示し、行はその lane の中でだけドラッグできます。すべての lane が 1 つの時間軸を共有します。

起動（spawn）と Message は、Actor の間の線として描きます。元の Session と時間の bin（幅は zoom で変わる）が同じ起動と Message は、1 本の点線の幹を共有し、相手ごとに末端の印（届いたものは矢印、まだ読まれていない Message はトレイ）を付けます。幹に hover か focus すると、含まれる起動と Message を時刻とともに一覧します。

## Now

Web UI の Session Details の節で、current Session の「いま」を一覧します。`running` が示すのは実行が終わっていないことだけなので、出どころの異なる事実を次の行に分け、それぞれに 1 文の意味を添えます。

- Process：最新の [observation](../spec/concepts/glossary.md#observation) の kind と観測時刻。元のプロセスが生きているかを示す。まだ observation の無い Session は、未観測と表示する
- Turn：[turn](../spec/concepts/glossary.md#turn)。応答の途中か、入力待ちかを示す。agent-runtime の Session だけが持つ
- Last entry：最後の transcript entry の kind と時刻。結果の無い tool call は、そのことを添える。program の Session では、最後に stdout / stderr に書いた時刻
- Mailbox：[waiting の件数](../spec/concepts/glossary.md#waiting-count)、最も古い `waiting` の受理時刻、その Actor 宛ての Message が最後に読まれた時刻
- Stop：`end` の無い Session が受理した `lifecycle.stop` / `lifecycle.kill`。受理したものが無ければ、行を隠す

並べるのは record と導出値だけです。止まっているか、終わっているかは Admin が判断します。

## Metrics lane

[Runtime metrics](../spec/concepts/glossary.md#runtime-metrics) を、metric ごとに 1 つの lane として表示します。token、cost、件数、active time のように足し合わせられる metric は、account ごとに合計します。各 lane は account ごとの系列を持ち、account は Runtime の色とは別の、全 lane で共通の色で区別します（account が 1 つの Runtime は Runtime の色のままです）。lane は次のとおりです。

- quota。Claude Code には 5 時間と 7 日の lane、Codex には 7 日の lane がある。account に属する値で、Session の報告から導く。読み取り値は使用率の高い順に並べる
- Token usage
- Estimated cost
- API errors
- Prompt cache hit rate
- API request latency p95
- Tool calls
- Context window utilization
- Active time

既定で表示する lane は、Runtime が報告した window の quota の lane と、Token usage、Estimated cost、API errors です。

Metrics lane の window は、Timeline と同じ幅か、それより広い幅にできます。広い window は Timeline の範囲を含み、それを中心に置き、現在より後には延びません。Timeline が Live のときは、Metrics も現在で終わります。Timeline の範囲は明るいまま、外側は暗くし、Metrics の時間軸に範囲の印を付けます。Metrics の上でドラッグすると Timeline が動きます。lane の読み取り値は、Metrics の window の中の最新の sample です。sample がそれより前に途切れた読み取り値だけが、自身の時刻を表示します。

lane は、3 を超える系列を折り畳みます。quota 以外の lane は、各 Runtime の最大の系列を先に並べ、折り畳んでもすべての Runtime を残します。系列ごとの読み取り値は、値、`Measured zero`、`0% since reset`、`No samples in range`、`Telemetry unavailable`、`N/A` を区別します（[metrics.md](../spec/design/metrics.md#metrics-lane)）。集計の規則は [metrics.md](../spec/design/metrics.md#aggregation) にあります。
