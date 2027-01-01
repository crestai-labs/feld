# Actor を宣言する

[Actor](../spec/concepts/glossary.md#actor) は名前を持つ主体で、実行をまたいで identity、履歴、mailbox を保ちます。Agent は Claude Code か Codex を、Job はコマンドを動かします。一回の実行が [Session](../spec/concepts/glossary.md#session) です。

## 1 つずつ宣言する {#one-at-a-time}

Actor の kind と、動かすものを宣言します。Agent はすぐに起動し、Job は `--start`、`feld actor start`、または [Schedule](schedules.md) を待ちます。

```sh
feld actor create developer --kind agent --runtime claude-code --workdir ~/Dev/app
feld actor create smoke --kind job --workdir ~/Dev/app -- bash scripts/smoke.sh
```

宣言は `feld actor update` で変えます。動いている Session は起動したときの内容を保ち、次の Session から新しい宣言を使います。

すでに動いている Claude Code や Codex を Actor の Session にするには、attach します（[Quickstart](quickstart.md#claude-code-を-attach-する)）。

CLI リファレンス：[`feld actor create`](cli.md#feld-actor-create)、[`feld actor update`](cli.md#feld-actor-update)、[launchSpec のオプション](cli.md#launchspec-options)

## ファイルから宣言する {#from-a-file}

宣言ファイルを使うと、Workspace の Actor を自分の repository で管理できます。

```yaml
version: 1
name: app
defaults:
  workdir: ~/Dev/app
actors:
  - name: developer
    kind: agent
    runtime: claude-code
  - name: dispatcher
    kind: job
    command: [python3, scripts/dispatch.py]
    schedule: { cron: "*/15 * * * *" }
    grants: [read, control, manage-agent]
```

何が変わるかを確かめてから、適用します。

```sh
feld diff -f feld.yaml
feld apply -f feld.yaml
```

ファイルを適用しても、Session の起動や停止は起きません。Agent は `feld actor start developer` で起動します。

CLI リファレンス：[宣言ファイル](cli.md#declaration-file)、[`feld diff`](cli.md#feld-diff)、[`feld apply`](cli.md#feld-apply)

## Actor に許すこと {#what-an-actor-may-do}

- [grants](../spec/concepts/glossary.md#grants) は、Actor の Session が同じ Workspace のほかの Actor を操作することを許します。Agent を起動する dispatcher などに使います
- [acceptFrom](../spec/concepts/glossary.md#acceptfrom) は、Actor が Message を受け付ける相手の Actor を絞ります
