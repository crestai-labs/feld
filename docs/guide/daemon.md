# Running the daemon

The daemon holds the store, starts and observes Sessions, and serves the API and the Web UI. `feld init` starts it.

## Start and stop

```sh
feld daemon start
feld daemon status
feld daemon restart
feld daemon stop
```

Sessions keep running while the daemon is stopped, and the next daemon takes them over. Schedules fire only while it runs.

When something looks wrong, `feld doctor` checks the setup and shows the next step, and the daemon's log is `~/.feld/daemon.log`.

CLI reference: [`feld daemon`](cli.md#daemon), [`feld doctor`](cli.md#feld-doctor)

## Authentication

Every caller presents a token, and Feld hands it out in the normal course of use.

| Caller | How it authenticates |
|---|---|
| `feld` in your terminal | Reads the local token in `~/.feld/admin/`, and acts as Admin |
| `feld` inside a Session | Uses the token of that Session, and acts as its Actor within its [grants](../spec/concepts/glossary.md#grants) |
| The Web UI | Signs in with a one-time code, and acts as Admin |

`feld ui` opens the Web UI signed in. List the signed-in browsers with `feld browser list`, and sign one out with `feld browser revoke`.

CLI reference: [`feld ui`](cli.md#feld-ui), [`feld browser`](cli.md#browser). The design is in [Authentication and authorization](../spec/design/auth.md).

## Opening the Web UI from another device

The daemon listens on loopback only. Relay it with a proxy such as Tailscale, allow the proxy's host name, and sign in on the other device with the code from `feld ui pair`. The steps are in [`feld daemon start`](cli.md#feld-daemon-start).
