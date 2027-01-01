# Declaring Actors

An [Actor](../spec/concepts/glossary.md#actor) is a named participant that keeps its identity, history, and mailbox across runs. An Agent runs Claude Code or Codex; a Job runs a command. Each run is a [Session](../spec/concepts/glossary.md#session).

## One at a time

Declare an Actor with its kind and what it runs. An Agent starts right away, and a Job waits for `--start`, `feld actor start`, or its [Schedule](schedules.md).

```sh
feld actor create developer --kind agent --runtime claude-code --workdir ~/Dev/app
feld actor create smoke --kind job --workdir ~/Dev/app -- bash scripts/smoke.sh
```

Change a declaration with `feld actor update`. A running Session keeps what it was started with, and the next one takes the new declaration.

To make a Claude Code or Codex that is already running an Actor's Session, attach it ([Quickstart](quickstart.md#attach-your-claude-code)).

CLI reference: [`feld actor create`](cli.md#feld-actor-create), [`feld actor update`](cli.md#feld-actor-update), [launchSpec options](cli.md#launchspec-options)

## From a file

A declaration file keeps the Actors of a Workspace in your repository.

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

See what would change, then apply it.

```sh
feld diff -f feld.yaml
feld apply -f feld.yaml
```

Applying a file starts and stops no Session. Start an Agent with `feld actor start developer`.

CLI reference: [declaration file](cli.md#declaration-file), [`feld diff`](cli.md#feld-diff), [`feld apply`](cli.md#feld-apply)

## What an Actor may do

- [grants](../spec/concepts/glossary.md#grants) let the Sessions of an Actor operate on other Actors of the Workspace, such as a dispatcher that starts Agents
- [acceptFrom](../spec/concepts/glossary.md#acceptfrom) limits the Actors whose Messages an Actor accepts
