# Python SDK

`feld` package は、Python から [daemon API](daemon-api.md) を呼びます。`feld.Client` は操作を resource ごとにまとめ、その返り値は [OpenAPI 定義](daemon-api.openapi.yaml)から生成した型付きの object です。時刻は `datetime`、列挙は `Enum` なので、mypy などの type checker が、key の綴り間違いや確認していない `None` を実行前に見つけます。SDK の版は Feld の版と同じです。daemon に合う版を使ってください。

## インストール {#installing}

SDK には Python 3.11 以降が必要です。使っている Feld の版を repository から入れます。

```sh
pip install "feld-sdk @ git+https://github.com/crestai-labs/feld@v0.4.0#subdirectory=sdk/python"
```

wheel は、各 [GitHub Release](https://github.com/crestai-labs/feld/releases) にも `feld_sdk-<version>-py3-none-any.whl` として添付しています。

## 接続する {#connecting}

```python
import feld

client = feld.connect()
```

`connect()` は、CLI と同じ方法で daemon と token を見つけます。

- API：引数 `api`、無ければ `FELD_API`、無ければ daemon が `$FELD_HOME/daemon.json` に記録した `api`
- token：引数 `token`、無ければ `FELD_SESSION_TOKEN` の Session token（Session の中。その Actor として振る舞う）、無ければ `$FELD_HOME/admin/api-token` の local token（Admin として振る舞う）
- `FELD_HOME` は未設定なら `~/.feld`。引数 `home` で別の場所を指定する

request は、応答を無制限に待ちます。`connect(timeout=...)` で上限を秒で指定できます。`feld.Client(base_url, token)` は、探索をせずに client を作ります。

SDK は daemon と HTTP で通信します。TCP を禁じる sandbox（Codex の `workspace-write` など）の中では、CLI が [spool](../spec/design/spool.md) を通して daemon に届くので、CLI を使ってください。

## 操作を呼ぶ {#calling-operations}

client は resource ごとに 1 つの属性を持ち、各操作はその method です。

| 属性 | method |
|---|---|
| `workspaces` | `list`、`get`、`create`、`delete`、`allow_from`、`deny_from` |
| `actors` | `list`、`get`、`get_by_id`、`create`、`declare`、`update`、`delete`、`start`、`attach`、`restart`、`set_label`、`clear_label` |
| `sessions` | `list`、`get`、`stop`、`kill`、`observe`、`output`、`transcript` |
| `messages` | `list`、`send`、`get`、`delete` |
| `records` | `iterate`、`follow`（[record を読む](#reading-records)） |
| `events` | `stream`（[変化を追う](#following-changes)） |
| `daemon` | `status`、`runtimes`、`providers` |

path parameter は位置引数、query parameter と request body の項目は snake case のキーワード引数です（`from` は `from_`）。省いた引数と `None` は送りません。daemon が `null` に固有の意味を持たせている箇所では、`feld.models.NULL` で `null` を送ります（`actors.update(accept_from=feld.models.NULL)` は acceptFrom を取り除きます）。method は resource そのもの（`Actor`、`list[MessageSummary]`）を返し、応答が resource 以外も運ぶときは応答の model を返します（`sessions.stop` は `already_requested` を持つ `LifecycleResponse` を返します）。method が返す型と受け取る型は `feld.models` にあります。

```python
from feld.models import ActorKind, LaunchSpec, LaunchSpecNode

for actor in client.actors.list("feld-dev"):
    if actor.current_session is not None:
        print(actor.name, actor.current_session.start)

client.actors.create(
    "feld-dev",
    name="nightly",
    kind=ActorKind.JOB,
    launch_spec=LaunchSpec(
        workdir="/work", provider="tmux", node=LaunchSpecNode.LOCAL, command=["make", "test"]
    ),
)

client.messages.send("feld-dev", "reviewer", body="Please review")
waiting = client.messages.list(to="reviewer", waiting=True)

session_id = "session_..."
output = client.sessions.output(session_id, tail=True, limit=50)  # program の Session
transcript = client.sessions.transcript(session_id, tail=True, limit=50)  # agent-runtime の Session
client.sessions.stop(session_id)
```

`session.placement.placement` は `dict` で、その key は Provider が定めます。

## エラー {#errors}

エラーは [CLI のエラー](cli.md#common-conventions)の `kind` に対応し、どちらも `feld.FeldError` です。

| 例外 | いつ | 属性 |
|---|---|---|
| `feld.FeldRejected`（`kind` は `rejected`） | daemon がエラーの status で応答した | `status`、`message`、`next`（daemon が示した場合の次の一手） |
| `feld.FeldOperational`（`kind` は `operational`） | daemon が見つからない、daemon に届かない、または応答を読めない | |

```python
try:
    client.sessions.stop(session_id)
except feld.FeldRejected as error:
    print(error.status, error.message, error.next)
```

## record を読む {#reading-records}

`client.records` は、`GET /v1/records` の filter を使って、[record](../spec/concepts/glossary.md#record) を `sequence` の順に読みます。`iterate()` は `after` より後の record を、いまある最後のものまで読みます。`follow()` はその後も、追加される record を `interval` 秒ごと（既定は 1）に終わりなく読み続けます。

```python
from feld.models import RecordKind

for record in client.records.follow(workspace="feld-dev", kind=RecordKind.SESSION_ENDED):
    print(record.sequence, record.at, record.actor.name, record.data["endKind"])
```

プログラムが前回終えたところから続けるには、最後に処理した record の `sequence` を `after` に渡します。

## 変化を追う {#following-changes}

`client.events.stream()` は、[`GET /v1/events`](daemon-api.md#real-time-updates) の通知を届いた順に、daemon が stream を閉じるまで読みます。通知はそれぞれ `feld.models.Event` で、変化した resource の種類と ID を持ちます。event は値を運ばないので、示された resource を読み直してください。

```python
for event in client.events.stream(workspace="feld-dev"):
    if event.resource == "message":
        print("new Message", event.id)
```

## テスト {#testing}

`feld.testing.FakeDaemon` は daemon の代わりになります。`(method, path)` ごとに登録した応答を順に返し、受け取った request を保持します。応答は、`feld.models` の model、そのリスト、または JSON body になる `dict`（model を含んでよい）です。そのためテストは、SDK が返すものと同じ model からデータを組み立てられます。

```python
from feld.testing import FakeDaemon

def test_reads_the_mailbox() -> None:
    fake = FakeDaemon().on("GET", "/v1/messages", {"messages": []})
    assert fake.client().messages.list(to="dev") == []
    assert fake.requests[0].url.params["to"] == "dev"
```

`reject(method, path, status, message, next=None)` は daemon のエラーで応答します。応答には、`httpx.Request` を受け取り `httpx.Response` を返す関数も使えます。`json()` は、受け取った request の JSON body です。応答の無い route は `404` を返します。
