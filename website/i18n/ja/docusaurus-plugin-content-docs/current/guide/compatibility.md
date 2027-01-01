# 互換性

0.x の間、Feld は利用者のデータを守り、操作の形（CLI と API）は予告したうえで変えます。

## 約束 {#guarantees}

| 対象 | 約束 |
|---|---|
| store（履歴、Actor、Message などのデータ） | 新しい版は、少なくとも直前 2 つの minor version が作った store を自動で移行する。それより古い store では、データを壊さずに止まり、バックアップの方法を説明する |
| `FELD_HOME` の配置（Plugin の置き場所、daemon の設定、Session ごとのファイル、store） | 変わるときは、新しい daemon が起動時に移行する。利用者は `feld init` を実行するだけでよい |
| launchSpec（Actor の起動の定義。store に保存される） | 同上 |
| Feld が Runtime の config root に書くもの（Claude Code と Codex の skill と hook） | `feld init` をもう一度実行すると、新しい版のものに置き換わる |
| CLI のコマンドとオプション、Control API、Runtime API | minor version で変わることがある。変更には、[Release notes](https://github.com/crestai-labs/feld/releases) の `### Breaking` に移行手順を添える |
| Plugin protocol | 同上。同梱の Plugin は `feld init` が core に揃える |

`FELD_HOME` の配置、launchSpec、Runtime の config root に書くものの変更も、Release notes の `### Breaking` に記載します。

patch version（0.1.0 → 0.1.1 など）に入るのは、互換性のある変更だけです。

## アップグレード {#upgrading}

1. 目的の版の [Release notes](https://github.com/crestai-labs/feld/releases) に `### Breaking` の節があれば、その移行手順に従う
2. Homebrew で入れた場合は `brew upgrade feld` を、それ以外は install script をもう一度実行し、`feld` と同梱の Plugin の実行ファイルを新しい版に置き換える。script の版は `FELD_VERSION` で指定できる（例：`FELD_VERSION=v0.2.0`）。`FELD_INSTALL_DIR` で別の場所に入れた場合は、同じ値を渡す

   ```sh
   curl -fsSL https://raw.githubusercontent.com/crestai-labs/feld/main/install.sh | sh
   ```

3. `feld init` をもう一度実行し、前と同じ Plugin を選ぶ。`feld init` は選んだ Plugin を `$FELD_HOME/plugins/` に置き直し、Runtime の config root にある Feld の skill と hook を新しい版のものに置き換え、daemon を再起動する。新しい daemon は起動時に store を移行する

   ```sh
   feld init
   ```

daemon が止まっている間も Session は Provider の上で動き続け、新しい daemon がそのまま引き継ぐので、Agent を止めずに版を上げられます。すでに開いている Claude Code は、`/reload-plugins` の後に新しい skill と hook を使います。上げた後の版は `feld daemon status` の `version` で、環境が揃っているかは `feld doctor` で確かめます。手順 2 の後、`feld init` を実行するまでは、動いている daemon と配置済みの Plugin は古い版のままです。その間、daemon と通信するコマンドは標準エラー出力に警告を出し、`feld doctor` の `daemon` と `home` は `fail` になります。

source から build している場合は、build し直した後に `feld init` を実行します（[CONTRIBUTING.md](../../CONTRIBUTING.md#development-setup)）。

## version

版は [Semantic Versioning](https://semver.org/) に従います。0.x の間は、互換性を壊す変更と大きな機能追加で minor version を、修正だけのときに patch version を上げます。

1.0 で操作の形（CLI と API）を固定します。1.0 は、複数 Node への対応と外部 Plugin の形が定まった後に出します。
