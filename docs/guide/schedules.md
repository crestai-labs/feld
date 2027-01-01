# Running Jobs on a Schedule

A Job with a [Schedule](../spec/concepts/glossary.md#schedule) starts a Session each time its cron expression fires, while the daemon is running.

## Declare

```sh
feld actor create nightly --kind job --cron "0 3 * * *" --timezone Asia/Tokyo --workdir ~/Dev/app -- bash scripts/nightly.sh
```

Add a Schedule to an existing Job, or change it, with `feld actor update nightly --cron "0 4 * * *"`. In a [declaration file](actors.md#from-a-file), write it as `schedule`.

CLI reference: [`feld actor create`](cli.md#feld-actor-create), [`feld actor update`](cli.md#feld-actor-update)

## Check

```sh
feld actor get nightly
feld session log nightly
feld record list --actor nightly
```

One Session of an Actor runs at a time. A tick that comes while the previous Session is running is recorded as `schedule.skipped`, and one that passed while the machine was asleep as `schedule.missed`. Neither runs later, nor does a tick that passed while the daemon was stopped.

CLI reference: [`feld actor get`](cli.md#feld-actor-get), [`feld record list`](cli.md#feld-record-list)

## Pause and run by hand

```sh
feld actor pause nightly
feld actor resume nightly
feld actor start nightly
```

Pausing leaves a running Session untouched.

CLI reference: [`feld actor pause`](cli.md#feld-actor-pause), [`feld actor resume`](cli.md#feld-actor-resume), [`feld actor start`](cli.md#feld-actor-start)
