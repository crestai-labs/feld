# daemon を動かす

daemon は store を持ち、Session を起動して観測し、API と Web UI を提供します。`feld init` が起動します。

## 起動と停止 {#start-and-stop}

```sh
feld daemon start
feld daemon status
feld daemon restart
feld daemon stop
```

daemon が止まっている間も Session は動き続け、次の daemon が引き継ぎます。Schedule が発火するのは daemon が動いている間だけです。

様子がおかしいときは、`feld doctor` が設定を調べて次の一手を示します。daemon の log は `~/.feld/daemon.log` にあります。

CLI リファレンス：[`feld daemon`](cli.md#daemon)、[`feld doctor`](cli.md#feld-doctor)

## 認証 {#authentication}

呼び出し元はすべて token を提示します。token は、普段の使い方の中で Feld が渡します。

| 呼び出し元 | 認証の方法 |
|---|---|
| 端末の `feld` | `~/.feld/admin/` の local token を読み、Admin として振る舞う |
| Session の中の `feld` | その Session の token を使い、その Actor として [grants](../spec/concepts/glossary.md#grants) の範囲で振る舞う |
| Web UI | 一回限りの code で Sign in し、Admin として振る舞う |

`feld ui` は Sign in した状態で Web UI を開きます。Sign in しているブラウザは `feld browser list` で一覧し、`feld browser revoke` で Sign out させます。

CLI リファレンス：[`feld ui`](cli.md#feld-ui)、[`feld browser`](cli.md#browser)。設計は [Authentication and authorization](../spec/design/auth.md) にあります。

## 別のデバイスから Web UI を開く {#opening-the-web-ui-from-another-device}

daemon は loopback だけで待ち受けます。Tailscale などの proxy で中継し、proxy の host 名を許可し、もう一方のデバイスで `feld ui pair` の code を使って Sign in します。手順は [`feld daemon start`](cli.md#feld-daemon-start) にあります。
