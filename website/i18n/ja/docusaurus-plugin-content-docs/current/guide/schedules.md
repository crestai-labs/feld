# Job を Schedule で動かす

[Schedule](../spec/concepts/glossary.md#schedule) を持つ Job は、daemon が動いている間、cron 式が発火するたびに Session を起動します。

## 宣言する {#declare}

```sh
feld actor create nightly --kind job --cron "0 3 * * *" --timezone Asia/Tokyo --workdir ~/Dev/app -- bash scripts/nightly.sh
```

既存の Job に Schedule を加えたり、変えたりするには、`feld actor update nightly --cron "0 4 * * *"` を使います。[宣言ファイル](actors.md#from-a-file)では `schedule` に書きます。

CLI リファレンス：[`feld actor create`](cli.md#feld-actor-create)、[`feld actor update`](cli.md#feld-actor-update)

## 確かめる {#check}

```sh
feld actor get nightly
feld session log nightly
feld record list --actor nightly
```

1 つの Actor で同時に動く Session は 1 つです。前の Session が動いている間に来た tick は `schedule.skipped`、マシンのスリープ中に過ぎた tick は `schedule.missed` として記録されます。どちらも後から実行されることはなく、daemon が止まっている間に過ぎた tick も同じです。

CLI リファレンス：[`feld actor get`](cli.md#feld-actor-get)、[`feld record list`](cli.md#feld-record-list)

## 一時停止と手動での実行 {#pause-and-run-by-hand}

```sh
feld actor pause nightly
feld actor resume nightly
feld actor start nightly
```

一時停止しても、動いている Session はそのまま続きます。

CLI リファレンス：[`feld actor pause`](cli.md#feld-actor-pause)、[`feld actor resume`](cli.md#feld-actor-resume)、[`feld actor start`](cli.md#feld-actor-start)
