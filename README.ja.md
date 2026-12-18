<p align="center"><img src="docs/icons/icon.png" width="96" alt="Desktop Companions のロゴ: モニターの上に寝そべるオレンジ色のピクセルアートの猫"></p>

<h1 align="center">Desktop Companions</h1>

<p align="center"><b>タスクバーやウィンドウの上端で暮らす、Windows 向けの小さなピクセルアートの動物たち。</b><br>
Rust で書かれています。小さな exe が 2 つだけ。ランタイムもアカウントも不要で、設定することもありません。</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2011%20x64-e8833a" alt="Windows 11 x64">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Desktop%20Companions%20License%201.0-e8833a" alt="ライセンス: Desktop Companions License 1.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <b>日本語</b> · <a href="README.ko.md">한국어</a></p>

<p align="center"><img src="docs/screenshots/hero.png" alt="無地の背景にいる、アクセサリーを付けた 8 匹のピクセルアートの動物: シルクハットのアヒル、パーティー帽とメガネのペンギン、王冠のカエル、サングラスの猫、Claude、キャップのカニがタスクバーを歩き、ハローの付いたエイリアンと魔法使いの帽子のスライムが暗いウィンドウの上に立っている"></p>

<div align="center">

### ダウンロード

**[最新リリースの DesktopCompanions-Setup.exe](https://github.com/MinecollYT/desktop-companions/releases/latest)** · Windows 11 x64 · ユーザーごとにインストール、管理者権限は不要

</div>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2.5 MB</h3>プライベート メモリ<br><sub>コンパニオン 1 匹が歩き回っているとき</sub></td>
    <td align="center" width="25%"><h3>約 0.5 %</h3>CPU コア 1 つあたり<br><sub>1 匹が歩いているとき。50 匹で 3.7 %</sub></td>
    <td align="center" width="25%"><h3>1</h3>スレッド<br><sub>動物のプロセスに GPU も UI フレームワークもありません</sub></td>
    <td align="center" width="25%"><h3>0</h3>アカウントやトラッキング<br><sub>設定とセーブはお使いの PC に残ります</sub></td>
  </tr>
</table>

## Desktop Companions を選ぶ理由

- **今あるデスクトップをそのまま使います。** 動物たちはタスクバーや開いているウィンドウの上端を歩き、
  側面をよじ登り、天井にぶら下がり、ウィンドウを動かすと落ちます。
- **小さいままです。** コンパニオン 1 匹が歩いているときに必要なのは、プライベート メモリ約 2.5 MB と
  CPU コア 1 つの 0.5 % ほどです。何も動いていないときは何も描画されません。数値は[パフォーマンス](#パフォーマンス)にあります。
- **入力内容は見ません。** タイピングへの反応には、Windows から最後の入力の時刻を取得するだけです。
  キーボード フックはありません。[プライバシー](#プライバシー)を参照してください。
- **すべてオフにできます。** 足跡からカーソルを盗む動作まで、それぞれの動作に設定のスイッチがあります。

## 機能

<p align="center"><img src="docs/animations/walk.gif" alt="アニメーション: アヒル、猫、カニ、カエル、ペンギン、スライム、エイリアン、Claude が暗いバーの上を左から右へ歩く"></p>

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/window-edge.png" alt="ハローの付いたエイリアンと魔法使いの帽子のスライムが暗いウィンドウの上端に立ち、後ろに足跡とスライムの跡がある"><br><b>ウィンドウの端</b><br>見えているウィンドウの上端はすべて地面になります。隠れている部分は対象外です。</td>
    <td width="50%" valign="top"><img src="docs/screenshots/accessories.png" alt="タスクバー上の、サングラスとマフラーの猫、青いキャップのカニ、ピクセルのサングラスの Claude。カニと Claude の上に小さなハート"><br><b>アクセサリー</b><br>帽子やメガネなど 16 種類。どれもすべての動物に合い、それぞれ正面、側面、背面の見た目があります。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/footprints.png" alt="アヒルがタスクバーを左へ歩き、パーティー帽のペンギンが赤いボールの横に立っている。後ろの端に沿って灰色の足跡"><br><b>足跡</b><br>動物ごとに専用の足跡とパーティクルを残します。数秒で消えます。</td>
    <td width="50%" valign="top"><img src="docs/screenshots/context-menu.png" alt="コンパニオンの右クリック メニュー: なでる、エサをあげる、アクセサリー、集中モードを開始、ミュート解除、このコンパニオンを削除、設定、終了"><br><b>右クリック メニュー</b><br>1 匹ずつ、なでる、エサをあげる、着せ替える、削除する、ができます。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-pets.png" alt="レトロな 8 ビット風の設定ウィンドウ、ペットのタブ: 8 枚の動物カードと、動物ごとの 1 から 5 の数"><br><b>仲間を選ぶ</b><br>動物と、それぞれの数を選びます。</td>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-wardrobe.png" alt="設定、アヒルのワードローブのタブ: レア度ごとに色分けされた枠の 16 個のアクセサリー。シルクハットと蝶ネクタイは装着中の表示、片眼鏡、バックパック、虹のオーラはロック中"><br><b>ワードローブ</b><br>コンパニオンごとに着せ替えます。枠の色はレア度を表し、ロック中のアイテムはギフトから入手します。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-behavior.png" alt="設定、動作のタブ: 移動、気分、マウス、カオスのオンとオフのスイッチ"><br><b>動作</b><br>動作ごとに 1 つのスイッチ: 移動、気分、マウス、カオス。</td>
    <td width="50%" valign="top"><img src="docs/screenshots/animals.png" alt="8 匹の動物を正面から横に並べた図。何も付けていない状態と、シルクハットとメガネを付けた状態"><br><b>8 種類の動物</b><br>エイリアン、アヒル、カニ、Claude、猫、カエル、ペンギン、スライム。このプロジェクトのために描いた 32x32 のピクセルアートです。</td>
  </tr>
</table>

## すべての機能

**動物**

- 8 種類の動物: エイリアン、アヒル、カニ、Claude、猫、カエル、ペンギン、スライム。オリジナルの 32x32 ピクセルアートで、
  ピクセルが崩れないよう整数倍で拡大されます。それぞれ 17 種類のアニメーションがあり、正面、側面、背面の表示に対応します。
- 最大 100 匹のコンパニオンを同時に、好きな組み合わせで表示できます。互いに気づき、集まります。
- サイズは設定で変更できます。

**移動** (それぞれオフにできます)

- タスクバーやウィンドウの上端を歩き、そこに座ったり眠ったりします。
- ウィンドウや画面の端をよじ登り、天井を歩きます。
- 重力: ウィンドウが動かされたり、最小化されたり、閉じられたりしたとき、また投げられたあとに落ちます。
- 複数のモニターに対応します。DPI が混在している場合、負の座標、モニターの抜き差しにも対応します。
- フルスクリーンのゲームや動画の再生中は隠れます。

**動作** (それぞれオフにできます)

- 入力すると反応し、離席すると眠ります。
- 自分で遊びます: 遊ぶ、おもちゃで遊ぶ、またはこちらに背を向けて端に座り、画面を眺めます。
- マウス カーソルを追いかけます。
- おもちゃを取り上げるとすねます。

**マウス** (それぞれオフにできます)

- コンパニオンをクリックするとなでます。マウスを重ねるだけでは何も起きません。
- 右クリック メニューからエサをあげます (エサはショップで入手します)。
- 持ち上げて投げられます。
- クリックしすぎるとうんざりし (2 秒で 3 回)、そのあと噛みます (2 秒で 5 回、変更できます)。
  しばらくカーソルを盗むこともあります。
- どのコンパニオンにも右クリック メニューがあります。

**カオス** (それぞれオフにできます)

- 消えていく足跡とパーティクル。動物ごとに違います。
- 選んだフォルダーの画像をデスクトップに持ってきます。
- セリフ入りの付箋を持ってきます。自分の文言も書けます。
- 他のウィンドウを少し引きずります。初期状態ではオフです。

**コレクション**

- タイマーでもらえるギフト (初期状態では 60 分ごと)。レア度は「コモン」から「エキゾチック」までの 6 段階です。
- 重複したものはコインになります。コインでショップのエサ、おもちゃ、デコを買えます。すべてローカルにあり、
  取引はできません。
- 16 種類のアクセサリーと、エサ、おもちゃ、デコ (スノードーム、観葉植物、ラバランプなど)。コンパニオンたちがそれで遊びます。
- ローカルの実績が 15 個あります。

**サウンドと集中**

- 動物ごとの鳴き声、音量、ミュート。
- タイマー付きの集中モード: コンパニオンはおとなしく座り、いたずら、サウンド、カーソルの追跡はなくなります。
- アラームと繰り返しのリマインダー。

**操作**

- メニュー付きのトレイ アイコン、Windows 起動時の自動開始 (任意)、Esc 長押しで終了。
- ドイツ語と英語を切り替えられ、すべてのテキストはファイルにあります。
- Mods: 独自の動物、アクセサリー、アイテム、実績、テキスト。[Mods](#mods) を参照してください。
- 署名付きの自動アップデート (オフにできます)。[プライバシー](#プライバシー) を参照してください。

## 操作方法

| 操作 | 結果 |
|---|---|
| コンパニオンを左クリック | なでます。すばやく何度もクリックするとうんざりします。 |
| コンパニオンをドラッグ | 持ち上げます。動かしながら離すと投げます。 |
| コンパニオンを右クリック | メニュー: なでる、エサをあげる、アクセサリー、集中モード、ミュート、このコンパニオンを削除、設定、終了 |
| トレイ アイコンを右クリック | メニュー: コンパニオンを追加、コンパニオンを削除、一時停止、集中モード、ミュート、設定、終了 |
| トレイ アイコンをダブルクリック | 設定を開く |
| Esc 長押し (初期状態では 2 秒) | 終了します。時間は変更でき、0 にするとオフになります。 |

## 設定

`companions-settings.exe` はトレイ メニューから開きます。独立したプロセスなので、ウィンドウを開いている間だけ
メモリを使います。変更はすぐに保存され、コンパニオンは再起動なしで反映します。

| タブ | 内容 |
|---|---|
| ペット | 動物とそれぞれの数、サイズ |
| ワードローブ | コンパニオンごとのアクセサリー、エサ、おもちゃ、デコのショップ |
| 動作 | 移動、気分、マウス、カオスのスイッチ、画像フォルダー、独自の付箋テキスト |
| 集中 | 集中タイマー、アラーム、リマインダー |
| サウンド | 動物の鳴き声、音量 |
| システム | Windows 起動時に開始、フルスクリーン中は非表示、すべてのモニター、Esc の時間、mod フォルダー |
| 実績 | 進捗 |

すべてのファイルは `%APPDATA%\DesktopCompanions` にあります:

| ファイル | 内容 |
|---|---|
| `config.toml` | 設定 |
| `save.toml` | コイン、アイテム、実績、統計 |
| `mods\` | Mods |
| `memes\` | 既定の画像フォルダー |

環境変数 `DESKTOP_COMPANIONS_DIR` を設定すると、別のフォルダーを使えます。たとえばポータブルな構成に便利です。

## Mods

Mods は許可されています。mod フォルダーから読み込まれ、プログラム本体は変更しません。

mod は、`%APPDATA%\DesktopCompanions\mods\` 内にある `mod.toml` を含むフォルダーです。形式は
[crates/core/builtin/builtin.toml](crates/core/builtin/builtin.toml) の組み込み定義と同じです:

- `[[animal]]`: スプライト シート (PNG、32x32 フレーム、アニメーションごとに 1 行)、アクセサリー、サウンド、足跡のアンカー ポイント。
- `[[item]]`: アクセサリー (スロットは頭、目、首、体)、エサ、おもちゃ、デコ。レア度と価格付き。
- `[[achievement]]`: 統計としきい値。
- `lang/en.toml` と `lang/de.toml`: 名前とテキスト。`notes = [ ... ]` のリストで独自の付箋を追加できます。
  「動作」タブのテキスト ボタンで、このファイルを作成できます。

組み込みと同じ ID のエントリは、組み込みを置き換えます。mod 内のパスは mod フォルダーからの相対パスです。
壊れた mod ファイルはスキップされ、残りは読み込まれます。

## プライバシー

Desktop Companions には、アカウント、テレメトリ、広告がありません。設定、セーブ、mods はお使いの PC のアプリ フォルダーに残ります。

**アップデートの確認:** アプリは新しいバージョンがあるかを GitHub に問い合わせます。これがアプリの行う唯一のネットワーク接続です。

- **いつ:** 起動から 60 秒後、その後は 24 時間ごと。
- **接続先:** 確認には `api.github.com`。アップデートをインストールするときは、ダウンロードのために `github.com` と GitHub のダウンロード サーバー (`*.githubusercontent.com`) にも接続します。
- **送信される内容:** User-Agent `desktop-companions/<バージョン>` のみ。ユーザー データ、ID、設定、テレメトリは送りません。GitHub には通常の Web リクエストと同じく IP アドレスが見えます。[GitHub のプライバシーに関する声明](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement) を参照してください。
- **署名:** すべてのアップデートは ed25519 で署名され、インストール前に署名、SHA-256、インストール済みより新しいバージョンであることを検証します。
- **オフにする:** Settings > System > Updates > "Check for updates" をオフ。アプリが自分からネットワークに接続することはなくなります。"Check now" ボタンを押したときだけ GitHub に問い合わせます。
- **ログ:** 最後の結果はローカルの `%LOCALAPPDATA%\DesktopCompanions\update.log` に保存されます。

プログラムが読み取ること、行うこと (コードで確認済み):

- **タイピング:** `GetLastInputInfo` のみ。最後のキーボードまたはマウス入力の時刻が分かるだけで、どのキーかは分かりません。
  キーボード フックはなく、何も記録されません。
- **Esc で終了:** `GetAsyncKeyState` は Esc キーだけを調べます。
- **マウス:** カーソル位置は、なでる、ドラッグ、追いかけるために読み取ります。カーソルを盗むときは `SetCursorPos` で動かします。
- **ウィンドウ:** コンパニオンが立てる場所を知るために、見えているウィンドウの位置とサイズを読み取ります。
  ウィンドウのタイトルは読み取りません。他のウィンドウを動かすのは「ウィンドウを引きずる」だけで、初期状態ではオフです。
- **画像:** 選んだフォルダー (または `memes` フォルダー) からのみ読み取ります。
- **Windows 起動時に開始:** オンにしたときだけ `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` に値を書き込み、
  オフにすると削除します。

## パフォーマンス

リリース ビルド、Windows 11、2560x1440、1 回 60 秒、サウンドはミュート:

| | |
|---|---|
| 1 匹が歩いている | プライベート メモリ **2.5 MB**、コア 1 つの **0.49 %**、1 スレッド |
| 1 匹が立ち止まっている | **2.4 MB**、**0.26 %** |
| 10 匹 | **6.7 MB**、**2.66 %** |
| 50 匹 | **8.8 MB**、**3.70 %** |
| 100 匹 | **10.8 MB**、**8.65 %** |
| 設定ウィンドウ | 開いている間は約 54 MB、閉じると **0** (独立したプロセス) |
| `companions.exe` | **2.2 MB**、スプライトとサウンドを内蔵 |

仕組み: 動物は CPU で描画される Win32 のレイヤード ウィンドウで、GPU コンテキストも UI フレームワークも使いません。
変化がない間は再描画せず、ウィンドウの変化はポーリングではなくイベント フックで受け取り、1 フレーム内のウィンドウ移動はまとめて 1 回で送り、
休んでいるコンパニオンは次のアニメーション フレームでのみ更新します。

すべての数値と測定方法: [docs/benchmarks.md](docs/benchmarks.md) (英語)。

## インストール

Windows 11 x64 が必要です。Windows 10 x64 でも動くはずですが、テストしていません。

[Releases](https://github.com/MinecollYT/desktop-companions/releases) ページから `DesktopCompanions-Setup-<version>.exe` をダウンロードして実行します。
管理者権限なしで、ユーザーごとに `%LOCALAPPDATA%\Programs\Desktop Companions` にインストールされます
(フォルダーは変更できます)。オプション: Windows 起動時に開始、デスクトップのショートカット。
アップデートは自動でインストールされます ([プライバシー](#プライバシー)を参照)。

削除するには: Windows の設定 > アプリ > インストールされているアプリ > Desktop Companions > アンインストール。
削除を確認しない限り、設定とセーブデータは残ります。

インストーラーにはまだ Authenticode 署名がないため、最初のダウンロード時に SmartScreen が警告します。
代わりに [docs/releasing.md](docs/releasing.md#verifying-a-download-yourself) の説明どおりにリリースの署名を確認してください。

## 現状と既知の制限

- Windows のみ。
- 足跡が消えるまでの時間、歩く速さ、ギフトの重みなどの値は `config.toml` にのみあり、設定ウィンドウにはありません。

## ソースからのビルド

Windows、安定版の Rust ツールチェーン、Windows SDK 付きの MSVC Build Tools が必要です。
自分で使うためのビルドは問題ありません。ビルドや改変版を他の人に渡すことは許可されていません ([ライセンス](#ライセンス)を参照)。

```
cargo build --release
cargo test
```

exe は `target\release\` に作られます。`DESKTOP_COMPANIONS_PROF=1` を設定すると、フェーズごとの計測データがアプリ フォルダーの
`prof.log` に書き込まれます。

## クレジット

[GPUI](https://www.gpui.rs/) (設定ウィンドウ)、[windows-rs](https://github.com/microsoft/windows-rs)、
[png](https://github.com/image-rs/image-png)、[image](https://github.com/image-rs/image)、
[serde](https://serde.rs/)、[toml](https://github.com/toml-rs/toml) の上に作られています。

- フォント: [Pixelify Sans](https://github.com/eifetx/Pixelify-Sans) と
  [Silkscreen](https://github.com/googlefonts/silkscreen)、SIL Open Font License 1.1
  ([crates/settings/assets/fonts](crates/settings/assets/fonts))。
- サウンド: [Kenney](https://kenney.nl/) と [Freesound](https://freesound.org/) の CC0 サンプル。
  すべての出典は [assets/sounds/CREDITS.md](assets/sounds/CREDITS.md) に記載しています。
- 動物、アクセサリー、アイテム: このプロジェクトのために描き下ろしました。

## ライセンス

[Desktop Companions License 1.0](LICENSE)。PolyForm Strict License 1.0.0 をベースにしていますが、PolyForm ライセンスではありません。
効力があるのは [LICENSE](LICENSE) の英語のテキストで、ここにあるのは要約にすぎません:

- **許可されること:** 目的を問わない利用 (仕事や企業での利用を含む)。独自の mods の読み込み。
- **許可されないこと:** 販売や、何らかの対価の要求 (バンドルやペイウォールの内側も含む)。改変や、それをもとにした新しい作品の作成。
  あらゆる形での再配布 (無料の場合や社内の場合も含む)。誰もがこの GitHub ページからダウンロードします。リンクを共有するのは問題ありません。

フォントは SIL Open Font License 1.1、サウンドは CC0 ライセンスのままです。

## AI に関する免責事項

Desktop Companions は Claude で作られていますが、テストは普通の人間が行っています :)
