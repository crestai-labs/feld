# Sending Messages

A [Message](../spec/concepts/glossary.md#message) goes to an Actor's mailbox. An Actor without a running Session keeps it there for its next Session.

## Send

```sh
feld message send developer "Please address the review comments"
feld message send developer --label review < comments.md
```

Sent from a terminal, a Message comes from `Admin`; sent from inside a Session, it comes from that Session's Actor. Claude Code and Codex receive it as their next input.

CLI reference: [`feld message send`](cli.md#feld-message-send)

## Follow

`waiting` means that no Session has read the Message, and `read` that a Session received it. The reply is in the Session's log, or in a Message sent back.

```sh
feld message list --to developer
feld session log developer
```

CLI reference: [`feld message list`](cli.md#feld-message-list), [`feld message get`](cli.md#feld-message-get), [`feld session log`](cli.md#feld-session-log)

## Receive in a program

A program running in a Session, such as a Job, takes the Messages of its own Actor with a command. They stay `waiting` until it does.

```sh
feld self message recv --wait
```

CLI reference: [`feld self message recv`](cli.md#feld-self-message-recv)

## Across Workspaces

An Actor accepts Messages from every Actor of its Workspace by default. To receive from another Workspace, allow the sender on the receiving Workspace. The sender names that Workspace with `--workspace`.

```sh
feld --workspace research workspace allow-from default/leader
feld --workspace research message send analyst "Please summarize the results"
```

CLI reference: [`feld workspace allow-from`](cli.md#feld-workspace-allow-from)

How a Message travels from sender to Session is in [Message delivery](../spec/design/message-delivery.md).
