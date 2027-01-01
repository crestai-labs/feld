# Message を送る

[Message](../spec/concepts/glossary.md#message) は Actor の mailbox に届きます。動いている Session が無い Actor の Message は、次の Session のために mailbox に残ります。

## 送る {#send}

```sh
feld message send developer "レビューコメントに対応してください"
feld message send developer --label review < comments.md
```

端末から送った Message の送り手は `Admin` に、Session の中から送った Message の送り手はその Session の Actor になります。Claude Code と Codex は、Message を次の入力として受け取ります。

CLI リファレンス：[`feld message send`](cli.md#feld-message-send)

## 追う {#follow}

`waiting` はまだどの Session も Message を読んでいないこと、`read` は Session が受け取ったことを表します。返事は、その Session の log か、送り返された Message にあります。

```sh
feld message list --to developer
feld session log developer
```

CLI リファレンス：[`feld message list`](cli.md#feld-message-list)、[`feld message get`](cli.md#feld-message-get)、[`feld session log`](cli.md#feld-session-log)

## プログラムで受け取る {#receive-in-a-program}

Job のように Session の中で動くプログラムは、自分の Actor 宛ての Message をコマンドで取り出します。取り出すまで、Message は `waiting` のままです。

```sh
feld self message recv --wait
```

CLI リファレンス：[`feld self message recv`](cli.md#feld-self-message-recv)

## Workspace をまたぐ {#across-workspaces}

Actor は既定で、同じ Workspace のすべての Actor から Message を受け付けます。別の Workspace から受け取るには、受け取る側の Workspace で送り手を許可します。送り手は `--workspace` で宛先の Workspace を指定します。

```sh
feld --workspace research workspace allow-from default/leader
feld --workspace research message send analyst "結果を要約してください"
```

CLI リファレンス：[`feld workspace allow-from`](cli.md#feld-workspace-allow-from)

Message が送り手から Session に届くまでの流れは [Message delivery](../spec/design/message-delivery.md) にあります。
