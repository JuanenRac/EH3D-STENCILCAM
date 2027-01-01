<!-- =============================================================================
EH3D-STENCILCAM
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-STENCILCAM banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-STENCILCAM
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | 🇯🇵 <b>日本語</b> | <a href="README_por.md">🇵🇹 Português</a></p>

### ペースト層からのはんだペースト用ステンシル：開口、比率の確認、切断パス

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.7-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**正直さの確認 - 現在実際に動くもの：** Rust ライブラリとコマンドライン プログラム（`eh3d-stencilcam`）で、コンピューター上で実行される 403 件のテストがあります：ペースト層のパッドをステンシルの開口に変換（縮小、丸め、レーザーのカーフ補正、ペースト離れの検査）し、G コードまたは HP-GL として書き出します。ウィンドウ（`--features gui` でビルド）でペーストレイヤーを開いてパッドと切断パスを描画できますが、ウィンドウは画面で確認していますが、機械では試しておらず、実際のファイルの集まりでも確認していません。

---

> **安全とセキュリティの状況：** このプログラムは機械を制御せず、安全システムでもありません。出力は、機械で何かを実行する前に人が確認する必要があります。ここにあるものは実機で動かしたことがありません。


## 📋 ひと目で

| | |
|---|---|
| バージョン | `0.2.7` |
| 成熟度 | 機能する |
| テスト | 403 |
| 技術スタック | Rust |
| 実機での動作 | 未試験：ここにあるものは機械で動かしたことがありません |

**移動先：** [概要](#-概要) · [アーキテクチャ](#-アーキテクチャ) · [クイックスタート](#-クイックスタート) · [テスト](#-テスト) · [構成](#-リポジトリの構成) · [関連](#-関連プロジェクト)

## 🚦 プロジェクトの状況

各行はこのリポジトリの一部分で、信号は今日どこまで進んでいるかを示します。計画ではなく、リポジトリが示せるもの（テスト、ビルド、実行）に基づいて書かれています。

🟢 完了・検証済み · 🟡 動作する（既知の制限あり） · 🟠 一部のみ、または未検証 · 🔴 未実装または動作しない

| 領域 | 状態 | ここでの意味 |
|---|---|---|
| コア | 🟡 | ペースト層のパッドをステンシルの開口に変換（縮小、丸め、レーザーのカーフ補正、ペースト離れの検査）し、G コードまたは HP-GL として書き出します。コンピューター上で通常入力と破損入力でテスト済み。実際のファイルの集まりでは未確認。 |
| コマンドライン | 🟡 | `eh3d-stencilcam` はライブラリと同じ関数を実行して結果を表示します。エラーはメッセージと 0 以外の終了コードで返ります。 |
| テスト | 🟡 | 403 件のテストが通ります（`cargo test`）。通常ケース、境界ケース、破損入力に加え、行をランダムに（シード付きで）欠落・破損させる回線を持つ模擬レーザー、再送、安全停止、再開を含みます。 |
| セキュリティ | 🟡 | 安全な Rust のみ（`forbid(unsafe_code)`）。受け取ったファイルでパニックせず、不正な値は理由付きのエラーになります。独立したレビューはありません。 |
| ウィンドウ | 🟠 | 作成済み（egui、`--features gui`）：ペーストレイヤーを開くかドロップ、材料の選択、パラメーターの編集、パッドと切断パスの表示（ペーストが抜けない開口は赤）、拡大縮小と移動、書き出し。ロジックはテスト済みですが、まだ画面での確認はしていません。 |
| 実機 | 🔴 | 未試験：ここにあるものは機械で実行したことがありません。 |
| ドキュメント | 🟡 | 8 言語の README、変更履歴、`docs/` から描いた 2 枚の図。 |

## 🎯 概要

* **開口**（`src/openings.rs`）：ペースト層でフラッシュされた各パッド（長方形、円、長円。ファイルの単位に関係なくミリメートル）が開口になり、材料ごとの割合で縮小され、穴が要求どおりの寸法になるようレーザーのカーフ分だけ切断線を小さくします。下面用ステンシルはミラー反転できます。
* **比率**（`src/openings.rs`）：アスペクト比（短辺÷板厚、1.5 以上）と面積比（開口面積÷壁面積、0.66 以上）で、ペーストが抜けるかを判定します。満たさない開口は位置付きで報告され、確認するまで（または `--force` まで）`convert` は書き出しません。
* **パス**（`src/output.rs`、`src/profile.rs`）：角丸の長方形、円、長円を、近い順に巡る閉じたパスにします。レーザー用は一定出力で移動中は消灯する G コード、プロッター用は 1 mm あたり 40 単位の HP-GL。Mylar、Kapton、鋼のプロファイル（厚さ、縮小、角の半径、カーフ）は出発点です。
* **不完全なステンシルは書き出されません：** レイヤーに開口にできないパッド・トラック・リージョン（穴のあるリージョンや長すぎる輪郭、`polygon_openings = no` のときはポリゴン、長方形ではないリージョン、斜めのトラック）がある場合、`--force` を付けない限り `convert` はファイルを書きません。開口が一つもない場合、`convert` は `--force` を付けてもファイルを書かず、1 で終了します。
* **途中で切れている可能性のあるレイヤーは書き出されません：** リーダーが形状がレイヤー全体である、または正しい寸法であることを疑う場合（終了コマンドがない、単位が仮定またはインチの可能性）も、`--force` を指定しない限り `convert` は書き出しを拒否します。ウィンドウも同様に拒否し、「それでも書き出す」のチェックを入れた場合にのみ書き出します。
* **レイヤーはバイト列から読み込まれます：** `--max-bytes N` は上限（既定 256 MiB）を超えるファイルを拒否し、UTF-8 でないテキストは警告付きで Latin-1 として読みます。リーダーの警告とエラーは安定したコード付きで表示され、`--hide CODE[,CODE]` でそのコードの通知を省けます。リーダーのエラーはレイヤーの一部が失われたものとして数えられ、`--force` がない限り `convert` は書き出しません。開口は EH3D-GERBERVIEWER が合成したとおりのレイヤーから作られます：ステップアンドリピートのすべてのコピー、差し引かれたクリア極性、フラッシュごとのブロックアパーチャ、穴や角を持つアパーチャです。穴が残るパッドや、長方形・円・長円ではない形は開口にならず、合成できなかったものは注記になるため、`--force` がない限り `convert` は書き出しません。 `--arc-tolerance MM` は円弧をどれだけ忠実にたどるかを決め、大きすぎるファイルの拒否メッセージは設定 `language` の言語（既定はシステムの言語）で表示されます。異なる 2 つの単位、異なる 2 つ目のフォーマット、または 1 つのブロック内で重複したワードを持つレイヤー（`units-conflict`、`format-redefined`、`word-repeated`）も同じように拒否され、ウィンドウにもこれらの行が表示されます。
* **ウィンドウは疑わしいレイヤーを警告します:** リーダーがレイヤーが途中で切れている、または別の単位かもしれない（終了コマンドなし、単位は推定、インチの可能性）と報告した場合、またはファイルが `.FileFunction` でペーストレイヤーではないと示している場合、ウィンドウのステータスバーに警告が残ります。ステンシルはそのまま計算されます。`check` はこのようなレイヤーをすでに判定不能として終了します。
* **1 つのパッドは 1 つの開口：** マクロの 1 回のフラッシュが複数の図形で描くパッド（たとえば多角形 1 つ、円 4 つ、線 4 本で書かれた角丸長方形）は、縮小率、片側の削り量、カーフを適用する前に 1 つの開口へ結合され、パッドの角の丸みもそれに従います。同じフラッシュでも互いに触れない図形は別々の開口のままで、2 回のフラッシュが結合されることはありません。穴が残る結合、軸に平行な長方形・角丸長方形・長円・円のいずれでもない結合、安全に行えない結合は注記となり、何も開口しません。`stencil.cfg` の `unite_flash_shapes = no` では図形ごとに開口を作り、それぞれ個別に縮小します。合成したレイヤーでのみ試しています。

## 🧩 EH3D での役割

EH3D-STENCILCAM は EH3D Fabrication Suite のプログラムの一つです。ライブラリとコマンドラインとして動作し、`--features gui` でビルドすると、スイートの他のプログラムと共通の外観のウィンドウとしても動作します。単純なファイルを読み書きするため、単独でも他のプログラムの間でも使えます。

## 🏛️ アーキテクチャ

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-STENCILCAM のアーキテクチャ：誰が使い、何を持ち、何に依存するか" width="100%">
</p>


このリポジトリの各部分の関係：誰が使い、何を持ち、何に依存するか。図は `docs/architecture.json` から描かれ、コードと照合されます。

## 🖼️ スクリーンショット

<p align="center">
  <img src="images/screens/stencilcam-01-window.png" alt="サンプルのペースト層を開いたウィンドウ" width="100%">
</p>

<p align="center"><em>サンプルのペースト層を開いたウィンドウ：パッド、各開口部の切断経路、ペーストが抜けない開口部と、その通知を下部に表示します。</em></p>

## ✨ 機能

* **ライブラリとコマンドライン：** `eh3d-stencilcam` の各コマンドはライブラリの関数なので、スイートの他のプログラムがプロセスを起動せずに呼び出せます。
* **厳密なコマンドライン：** 書き間違えたオプション（`--powr`）や余分な語は無視されず、それを名指しするエラーになります。そうでないと、プログラムは既定値で出力を作ってしまいます。
* **破損入力のテスト：** 空のファイル、ゴミデータ、巨大な数値、途中で切れたファイルも与え、どれもパニックしてはいけません。
* **推測しない：** 意味のない値は、どの値かと理由を示すエラーになり、見かけだけ正しい結果にはなりません。
* **レーザー用プログラムが書きかけで残ることはありません：** G-code または HP-GL のファイルは、コマンドラインでもウィンドウでも、実ファイルの隣の一時ファイルに書いてから上に名前を変更するため、中断やディスクの満杯でも、切断の途中で止まるプログラムではなく古いファイルが無傷で残ります。失敗した場合は一時ファイルが削除され、エラーはコード `file_unwritable` とファイル名で始まります。
* **unsafe コードなし：** ライブラリとプログラムに `#![forbid(unsafe_code)]`。
* **G コードに標準のヘッダーを付け、順序づけを速くしました：** ファイルの先頭にジェネレーター、単位、レイヤーとその SHA-256 のコメント行が付き、角が鋭い長方形に重複する点はなく、切断の順序はグリッドで求めるので 10 万個の開口も一瞬で並べ替えられます。
* **レーザーを点灯した後の待ち:** `--laser-wait 秒数` は各 `M3` の後に `G4` の待ちを書き、ヘッドが動く前にレーザーが出力に達するようにします(既定は0で待ちなし)。テストはG-codeをスイートのリーダーで読み直し、警告もレーザー消灯中の切削も見つからないことを確かめます。 `--rapid MM_MIN`（`stencil.cfg` の `rapid_mm_min` でも指定可、100〜100000、既定は 0 で見積りなし）はレーザーを消して動かすときの速度です。指定すると `convert` は G-code ジョブの推定時間（切断、レーザーの待機、移動。機械の加減速は含みません）を表示します。
* **材料とその数値：** `--material mylar|kapton|steel` でプロファイルを選び、`--thickness MM`、`--shrink PERCENT`、`--radius MM`、`--kerf MM` でその数値のひとつを置き換えます。`--mirror` は裏面のステンシルを作ります。
* **ステンシルをシートに配置する：** `--origin X,Y` は開口部の左下隅を X,Y に移動し、`--bed 幅,高さ` は、輪郭の点、または G-code では導入線の始点や導出線の終点で、ヘッドがテーブルの外に出るときは書き出しを拒否します。指定しない場合は基板の座標がそのまま使われます。ウィンドウは同じ値で `convert` が書くものと同じプログラムを書きます。パラメーターに導入線と導出線（形状ごとも可）、レーザーの待ち時間、パス回数、原点、テーブルがあり、同じ位置に重複する開口は除外します。
* **すべての切断に直線の進入部と退出部:** G-codeは各輪郭を、開口の内側（抜け落ちる部分）にある直線で始めて終えます。そのため始点と終点の焼け跡は、縁にも残すシートにも付きません（既定は各0.3 mm、`--lead-in MM`、`--lead-out MM`、または `stencil.cfg` の `lead_in_mm` と `lead_out_mm`。0なら書かず、進入部・退出部なしのプログラムと同じになります）。直線は輪郭の最初の点から角の二等分線に沿って出て、開口の中央を越えることはありません。ヘッドが進入部の始点へ移動する間はレーザーを消し、そこで点灯し（指定があれば待ち）、退出部の終点で消灯します。HP-GLには書きません。
* **形状ごとの進入部・退出部：** 丸い開口と四角い開口には、それぞれ専用の進入部と退出部を指定できます（`--lead-in-round MM`, `--lead-out-round MM`, `--lead-in-rect MM`, `--lead-out-rect MM`、または `stencil.cfg` の `lead_in_round_mm`, `lead_out_round_mm`, `lead_in_rect_mm`, `lead_out_rect_mm`、0〜5 mm）。指定しないものは一般の `--lead-in` または `--lead-out` になり、長円（オブラウンド）の開口は常に一般の値を使います。時間の見積もりは各形状の値で数えます。`docs/leads-by-form.md` を参照してください。
* **指定しない限り拒否するもの:** ファイル自身がペースト以外だと示すレイヤー、途中で切れている可能性がある図面や単位のない図面、別の開口の内側にある開口は、`--force`（ウィンドウの「それでも書き出す」チェック）なしでは書き出さず、`check` も合格にしません。`--mirror` のない裏面ペースト、または付いた表面ペーストには警告します。本ツールのプログラムではないファイルは `--overwrite` の指定時のみ置き換え、基板のレイヤーやドリルのファイルは決して置き換えません。ウィンドウのチェックとミラーは次のレイヤーに引き継がれません。
* **図面を入力にでき、速度・レーザーの出力スケール・回数を `stencil.cfg` に書けます：** 拡張子が `.dxf` のファイルは図面として読まれ（円は丸い開口に、辺が軸に沿った閉じた長方形は長方形の開口になります。図面の単位を読み、それ以外の要素は注記になるため、`--force` がない限り `convert` は書き込みを拒否します）、`--feed`、`--smax`、`--passes`（ファイルでは `feed_mm_min`、`smax`、`passes`。既定は 600 mm/min、1000、1回）で切断速度、レーザー出力の上限、各輪郭を切る回数を設定します。コンピューター上でのみテスト済みで、レーザーでは何も切断していません。
* **`check` の狭いブリッジ、重複した開口部、ペースト量：** `--min-web MM`（または `stencil.cfg` の `min_web_mm`、0〜5 mm、既定は 0.1、0 で警告なし）は、`check` と `convert` で、ブリッジ（開口部の間に残るシート）が狭い、または接触・重なっている 2 つの開口部を警告し、`convert` を止めることはありません。同じ形・大きさ・位置の 2 つの開口部は 1 つの穴なので、2 つ目は 2 回切断されずに注記付きで除外されます。`check` は形ごとの開口部の数とそれらが保持するペースト量（マイクロリットル）を表示し、`check --json` はそれと残りの結果を他のプログラム向けに 1 つの JSON オブジェクトとして表示します。コンピューター上でのみテストしています。
* **工具庫のシート：** `--sheet-file SHEETS.csv --sheet NAME`（または `stencil.cfg` の `sheet_file` と `sheet_name`）は、工具庫が書き出すシートの表（`export-sheets-csv`）からシートを 1 つ取ります。その厚さ、各開口の片側の縮小、カーフ（カーフが 0 なら `--crib` のレーザーのビーム幅）、比の下限が材料の値に置き換わります。列は名前で探し、ファイルはサイズ（1 MiB）と行数の上限付きで読み、誤りは行番号付きで示し、コマンドラインがシートより、シートが設定ファイルより優先されます。数値はどれもこのプログラムの既定値ではなく、下限が 0 なら下限なしです。ウィンドウは選んだシートを表示します。
* **出力としての図面：** `convert 層 出力.dxf` は、ステンシルが持つとおりの開口を円と長方形としてミリメートルで書き出し、このプログラム自身が読み戻せます。オブラウンドの開口は拒否され（`--force` で除外できます）、既存のファイルは `--overwrite` を付けない限り置き換えません（既定の `--create` は拒否します）。 角丸のパッドも図面にできないため、長円形と同じ扱いになります。 ポリゴン（`polygon_openings`）はその後に、角を結んだ閉じたポリラインとして書き出され、そのようなポリラインを含む図面はポリゴンとして読み戻されます。
* **ウィンドウは `stencil.cfg` を読み、細いウェブを警告し、図面を書きます：** `--config` と同じように設定ファイルを読み（*設定ファイル...* ボタン、ドロップした `.cfg`、または `gui --config ファイル`）、同じ範囲と拒否、指定されたシート、推定時間を使います。ウェブが `min_web_mm` より細い開口の組を表示します。`.dxf` で終わる名前には `convert` と同じ図面を書き、既存のファイルは上書きしません。
* **縮小、分割窓、面付け、比較：** `extra_reduction_round_mm`, `extra_reduction_rect_mm`, `extra_reduction_obround_mm`（`--extra-reduction-round`、`-rect`、`-obround`）は、その形の開口の各辺をさらに増減します。`windowpane_min_mm`, `windowpane_pane_mm`, `windowpane_web_mm`（`--windowpane-min`、`--windowpane-pane`、`--windowpane-web`）は大きな長方形を分割窓にして、サーマルパッドが一つの穴にならないようにします。`panel_columns`, `panel_rows`, `panel_pitch_x_mm`, `panel_pitch_y_mm`（`--panel CxR`、`--panel-pitch X,Y`）は基板を繰り返します。すべて初期状態ではオフで、`stencil.cfg` に書き、ウィンドウも同じように従います。`compare LAYER.gtp STENCIL.dxf` は、開口のないパッド、どのパッドにも載らない開口やパッドをはみ出す開口（`compare_tolerance_mm`、`--tolerance`）、パッド面積のうち開いている割合を示します。コンピューター上でのみ試験しました。ペーストは印刷していません。面付けの基板は回転できます：`panel_turn_deg`（`--panel-turn`）、`panel_turn_every`（`--panel-turn-every`：all、columns、rows、checker）、`panel_turn_center_x_mm`、`panel_turn_center_y_mm`（`--panel-turn-center X,Y`）。ウィンドウにはこれらの値ごとの入力欄があり、細い桟の検査は多角形も対象です。 `compare` は、パッドの開口率が `compare_min_open_percent`（既定 40、0 は下限なし）未満の場合も 1 で終了します。`convert` の出力は拡張子で決まります。G コードは `.nc`、`.ngc`、`.gcode`、`.gc`、`.tap`、`.cnc`、`.txt` または拡張子なし、プロットは `.plt`、`.hpgl`、`.hp`、`.hgl`、図面は `.dxf` で、それ以外は拒否されます。

## 🔒 セキュリティと安全

| 脅威 | 対策 |
|---|---|
| 破損・途中切れ・空のファイル | パニックなし：テストは有効な入力をあらゆる位置で切り、ゴミデータも与えます |
| 意味のない数値（負、無限、極端に大きい） | 値を示すエラーで拒否され、もっともらしい値に丸められることはありません |
| 安全でないメモリ使用 | `forbid(unsafe_code)` の安全な Rust のみ |

**防御していないこと：** エラーなく作られた結果は、検証された結果ではありません。ここには機械の限界を知るものはなく、プログラムは独立したレビューを受けていません。脆弱性は非公開で報告してください（[SECURITY.md](SECURITY.md) 参照）。

## 🔌 インターフェース

ライブラリは `eh3d_stencilcam`（`use eh3d_stencilcam::...`）、コマンドラインは `eh3d-stencilcam` です。コマンドは次のとおりで、結果は標準出力に表示され、エラーは標準エラー出力に 0 以外の終了コードで報告されます。サーバーモードを指定しない限り、ネットワークは使いません（「設定」の項を参照）。

それ以外の接続はウィンドウの新バージョン通知（**新しいバージョンを知らせる**、有効にするまで無効）だけです。多くても 1 日 1 回、GitHub に最新のリリースを問い合わせて署名付き記録を確認します。ダウンロードもインストールもせず、利用者やファイルに関する情報は送信しません。

```text
eh3d-stencilcam convert LAYER.gtp|DRAWING.dxf OUT.nc|OUT.plt|OUT.dxf [--material mylar|kapton|steel] [--thickness MM] [--shrink PERCENT] [--radius MM]
                [--kerf MM | --crib FILE.csv --crib-laser NAME] [--sheet-file SHEETS.csv --sheet NAME] [--feed 600] [--smax 1000] [--passes 1] [--laser-wait SECONDS] [--lead-in MM] [--lead-out MM]
                [--lead-in-round MM] [--lead-out-round MM] [--lead-in-rect MM] [--lead-out-rect MM] [--rapid MM_MIN] [--origin X,Y] [--bed WIDTH,HEIGHT] [--config FILE] [--mirror] [--force] [--create | --overwrite] [--to-server]
eh3d-stencilcam check LAYER.gtp|DRAWING.dxf [--material ...] [--thickness MM] [--shrink PERCENT] [--min-web MM] [--sheet-file SHEETS.csv --sheet NAME] [--min-aspect N] [--min-area N] [--region-fit PERCENT] [--json [--to-server]]
eh3d-stencilcam project info FILE.eh3d
eh3d-stencilcam project convert FILE.eh3d [--layer NAME] [--plt] [options of convert]
eh3d-stencilcam config
eh3d-stencilcam server [status] [--config FILE]
eh3d-stencilcam [gui] [LAYER.gtp]
eh3d-stencilcam gui [FILE...] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]
convert and check also take [--max-bytes N] [--hide CODE[,CODE]] [--arc-tolerance MM] [--polygons | --no-polygons]
eh3d-stencilcam compare LAYER.gtp STENCIL.dxf [--tolerance MM] [--panel CxR --panel-pitch X,Y] [--mirror] [--json]
convert and check also take [--extra-reduction-round|rect|obround MM] [--windowpane-min MM] [--windowpane-pane MM] [--windowpane-web MM] [--panel CxR] [--panel-pitch X,Y] [--panel-turn DEG] [--panel-turn-every WHICH] [--panel-turn-center X,Y]
```

**スイートのプロジェクト。** `.eh3d` ファイルはプログラムごとに 1 つのブランチを持ちます。`project info FILE.eh3d` はジョブ（`.eh3dproj` パッケージである `manufacturing/` ブランチ）のレイヤーと、プロジェクトに保存されたステンシルを表示します。`project convert FILE.eh3d [--layer NAME] [--plt]` はジョブの各ペーストレイヤー（または指定したもの）を、`convert` と同じオプションと同じ拒否条件でステンシルにし、レイヤーのコピーと元のブランチの内容とともに `stencilcam/` ブランチだけに保存します。後でジョブが変わると、`project info` はステンシルが古いと知らせ、終了コード 1 で終わります。ウィンドウでは、ドロップした `.eh3d` がジョブのペーストレイヤーを開き（表面と裏面は一覧から選びます）、ステンシルをプロジェクトに保存できます。シート表（`.csv`、ドロップまたはボタンで開く）はシートを一覧で選べます。保存するとプロジェクトまたはそのブランチの署名が削除される場合、ウィンドウは先に確認し、同意がなければ何も書き込みません。ウィンドウで開くか保存した後に別のプログラムが保存したプロジェクトは上書きしません（確認の表示中に保存された場合も同じです）。そのことを知らせ、プロジェクトを読み直す（ジョブに同じレイヤーがあればそのレイヤーで）、ステンシルを入れたコピーを別の名前で保存する、または閉じるかを選べます。コマンド `project convert` も同じように確認します。ステンシルの作成中に別のプログラムがプロジェクトを保存した場合、上書きは一切行いません。

## ⚙️ 設定

調整する価値のある値は小さな設定ファイル `stencil.cfg`（`キー = 値`、1行に1つ、`#` からコメント）に置きます。`lead_in_mm` と `lead_out_mm` は各輪郭の前の直線の進入部と後の退出部の長さ（既定は0.3 mm、0〜5。0なら書きません）、`laser_wait_s` はレーザーを点灯した後の待ち（既定は0、最大60）です。`eh3d-stencilcam config` はすべての既定値を含むファイルを出力し（`examples/stencil.cfg` がそのファイルです）、`--config FILE` はファイルを読みます。`--lead-in MM`、`--lead-out MM`、`--laser-wait 秒数` は同じ設定をコマンドラインで与え、ファイルより優先されます。未知のキー、重複したキー、範囲外の値は、その行番号を示すエラーになります。それ以外はコマンドラインの引数で渡し（インターフェースを参照）、各既定値はコマンドのヘルプ（`eh3d-stencilcam help`）に書かれています。固定の上限はコード内の名前付き定数で、テストで確認されています。`lead_in_round_mm`, `lead_out_round_mm`, `lead_in_rect_mm`, `lead_out_rect_mm`（オプションは `--lead-in-round`、`--lead-out-round`、`--lead-in-rect`、`--lead-out-rect`）は、丸い開口と四角い開口の進入部と退出部を指定します。ファイルではコメントとして書かれており、指定しない場合は一般の `lead_in_mm` と `lead_out_mm` が使われます。 `min_web_mm`（`--min-web`）は、警告されない 2 つの開口部間の最も狭いブリッジです（既定は 0.1 mm、0〜5、0 で警告なし）。 `min_aspect` と `min_area`（`--min-aspect` と `--min-area`）は、開口がペーストを離さなくなる比率の下限です（既定は 1.5 と 0.66）。`region_fit_percent`（`--region-fit`、既定 0、最大 20）は、角を落としたパッドのように外接長方形をほぼ埋める領域をその長方形として開きます。`--crib FILE.csv --crib-laser NAME` は、工具管理が書き出す CSV のレーザー工具からカーフを取ります。通らなかったチェックはコード 1 で、依頼内容の誤り（未知のコマンド・オプション・設定、意味のない値、不足しているもの）はコード 2 で終わります。 `compose_layers`（yes）、`step_repeat_max_commands`（1000000）、`compose_max_items`（1000000）、`compose_max_cuts`（100000）は、開口を作る前のレイヤーの合成方法を指定します。`compose_layers = no` のときや上限を超えたときは、描かれないものが注記になります。 `unite_flash_shapes`（yes）は、マクロの 1 回のフラッシュの図形を縮小の前に 1 つの開口へ結合します。 `polygon_openings`（yes、`--polygons` と `--no-polygons` でも指定可）は、長方形ではない領域と斜めのトラックを、その輪郭に沿って鋭い角のまま開口にします。`check` は最小幅・面積・縁でペーストの比率を測り、ウィンドウは表示して切断し、`convert` は G コード、HP-GL、または図面（角の閉じたポリライン）として書き出します。`polygon_openings = no` ではそれらを除外し、その旨を伝えます。 何も見つからなくてもレイヤーの一部を確認できなかった場合（開口にできない形状、読み取りエラー、途中で切れているか単位が異なる可能性のあるファイル、開口がまったくない）も、`check` は判定できないとして 1 で終了します。これは合格ではありません。`inconclusive_exit_zero = yes` を指定するとこの確認は 0 で終了しますが、出力にはその旨が表示されます。

**サーバーモード。** `convert --to-server` は、書き出したばかりの G コード（または HP-GL プロット）を、切断に使った値とともにアーティファクトとして EH3D サーバーに保存し、`check --json --to-server` は検査結果を保存します。スイートの他のプログラムがそこで見つけられます。 接続はスイート共通のクライアント（EH3D-COMMON の `eh3d-serverclient`）で、設定ファイルのキーは次のとおりです: `server_address`（`host:port`、空ならオフ）、`server_token`（書き込み専用で表示されません）、`server_machine`、`server_timeout_s`（1〜120、既定 15）、`server_retries`（0〜5、既定 2）、`server_mdns`（既定 `off`）、`server_max_answer_mib`（1〜256、既定 8）。サーバーの拒否はコードに基づき、設定 `language` の言語で説明されます（既定の `auto` はシステムの言語、ほかに `en`、`es`、`de`、`fr`、`it`、`ja`、`zh`、`pt`）。この設定はコマンドの翻訳された拒否メッセージと、ファイルを読み込んだときのウィンドウの言語も決めます。Windows ではシステムが言語を示さないことが多いため、指定してください。`eh3d-stencilcam server status --config FILE` は設定（トークンは `***`）とサーバーの応答を表示します。アドレスがなければ何も送信されず、ローカルの作業がサーバーに依存することはありません。

## 🚀 クイックスタート

安定版の Rust ツールチェーン（1.89 以降）が必要です。

```bash
cargo build --release
cargo test
cargo run --release -- check examples/paste.gtp
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/paste.gtp   # a picture of the window
```

手動で開かずにウィンドウの画像を撮るには、`--shot FILE.png` を付けて実行します（`--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace` も使えます）。指定のサイズで開き、PNG を保存し、設定は保持せず、自動で閉じます（終了コードは、ファイルを書き込めたら 0、書けなければ 1、引数が誤りなら 2）。

## 🧪 テスト

テストは 403 件あります（`cargo test`、CI では Windows と Linux で実行）。通常ケース、境界ケース、破損入力を確認し、空のファイル、ゴミデータ、途中で切れたファイルでもパニックしません。CI は `cargo fmt --check`、警告をエラーにした `cargo clippy`、`python -I tools/ci_validate.py` も実行します。

## 🏗️ ビルドとリリース

バージョンは `Cargo.toml` と `eh3d.project.json` にあり、各バージョンは [CHANGELOG.md](CHANGELOG.md) に項目があります。`build.bat` / `build.sh` でビルド、`test.bat` / `test.sh` でテスト、`run.bat` / `run.sh` でサンプル実行します。リリースは GitHub で公開されます。

### ダウンロード

各バージョンには、Windows（64 ビットと 32 ビット）と Linux（64 ビット）向けの、ウィンドウ付きのプログラムが `<名前>-<バージョン>-<システム>.zip`（Windows）または `.tar.gz` として含まれ、プログラム、ライセンス、README、アイコン、サンプルが入っています。ファイルは GitHub Actions でビルドされ、SHA-256 とともに `eh3d-release.json` に記載され、EH3D の鍵で署名されています。ダウンロードを確認するには、隣にある `.sha256` ファイルとハッシュを比較し（`sha256sum -c`）、隣にある `.sig` ファイルで署名を確認します（`ssh-keygen -Y verify`）。各バージョンには、そのすべてのファイルの SHA-256 を記載した `SHA256SUMS` ファイルもあります（`sha256sum -c --ignore-missing SHA256SUMS`）。このファイルが追加される前に公開されたバージョンにはありません。

## 📂 リポジトリの構成

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-STENCILCAM のリポジトリ構成" width="100%">
</p>

<details>
<summary>ツリーのテキスト版</summary>

```text
EH3D-STENCILCAM/
├── src/
│   ├── cli_args.rs                              コマンドライン引数：小さなツールすべてで同じファイル
│   ├── compare.rs                               開口の図面とペーストレイヤーの比較
│   ├── config.rs                                設定ファイル：切断の進入部と退出部、レーザーの待ち
│   ├── crib.rs                                  工具庫の CSV 表からレーザーのカーフとシートを取る
│   ├── dxf_in.rs                                図面（DXF）を読む：円と長方形が開口になり、それ以外は注記になる
│   ├── dxf_out.rs                               開口を円と長方形の図面（DXF）として書き出す
│   ├── eh3dfile.rs                              .eh3d プロジェクト：ジョブのペーストレイヤーを読み、ステンシルは自分のブランチに保存
│   ├── gui.rs                                   ウィンドウ（egui、gui 機能）：状態を描き、操作を伝える
│   ├── lang.rs                                  ウィンドウの文言（8言語）
│   ├── layer.rs                                 バイト列からレイヤーを読み、リーダーの通知をコードで表示
│   ├── layout.rs                                形状別の縮小、分割窓、面付け
│   ├── lib.rs                                   ライブラリ：各コマンドが使うもの
│   ├── main.rs                                  コマンドライン
│   ├── openings.rs                              ロジックの一部
│   ├── output.rs                                ロジックの一部
│   ├── polygon.rs                               多角形や斜めのトラックに沿う開口
│   ├── profile.rs                               ロジックの一部
│   ├── reasons.rs                               拒否の理由をウィンドウの言語で表示する
│   ├── server.rs                                サーバーモード：プログラムの結果を成果物として EH3D サーバーに保存する
│   ├── sim.rs                                   模擬レーザーと回線：行の欠落、再送、安全停止、再開
│   ├── unite.rs                                 マクロの 1 フラッシュの図形を 1 つのパッドに結合
│   └── window.rs                                画面なしのウィンドウの状態：レイヤー、材料、パラメーター、切断、書き出し、ステータス
├── tests/
│   ├── fuzz.rs                                  固定シードのテスト：壊れたファイル、途中切れ、異常な数値
│   ├── dxf.rs                                   DXF図面、速度、レーザーの出力スケール、切断の回数のテスト
│   ├── estimate.rs                              ジョブの推定時間と設定の早送り速度のテスト
│   ├── lead_forms.rs                            開口の形状ごとの進入部・退出部と設定のテスト
│   ├── layout.rs                                形状別の縮小、分割窓、面付け、比較、ヘルプ
│   ├── panel_turn.rs                            面付けの回転、多角形の桟、ウィンドウのレイアウト値
│   ├── leads.rs                                 切断の直線の進入部・退出部と設定ファイルのテスト
│   ├── reading.rs                               ファイル読み込みのテスト：サイズ上限、UTF-8以外のテキスト、コード別の通知
│   ├── readme.rs                                READMEとrunスクリプトが約束する内容を実行するテスト
│   ├── stencil.rs                               ライブラリとコマンドラインのテスト
│   ├── strict.rs                                コマンドラインのテスト：知らないオプションと語
│   ├── atomic_write.rs                          名前を変更する一時ファイル経由の書き込みのテスト
│   ├── window_cli.rs                            gui 機能なしのビルドがコマンドラインのままであることのテスト
│   ├── window_config.rs                         ウィンドウとコマンドを比べるテスト: 設定、ウェブ、図面
│   ├── reqs.rs                                  要件一覧のテスト
│   ├── shape_open.rs                            マクロパッド・領域・軸に沿った配線からの開口のテスト
│   ├── ratio_limits.rs                          比率の下限、その理由、終了コード 1 のテスト
│   ├── crib_kerf.rs                             工具 CSV からのカーフ、その上限、壊れた表のテスト
│   ├── sheets.rs                                工具庫のシートのテスト：読み取り、オプション、設定、ウィンドウ
│   ├── dxf_out.rs                               開口の図面のテスト：読み戻し、既存ファイルは上書きしない
│   ├── project.rs                               プロジェクトのテスト：ブランチ、古さ、コマンドライン、ウィンドウ、シート
│   ├── unite.rs                                 複数の図形のパッドを 1 開口にするテスト
│   ├── cli.rs                                   コマンドラインのテスト：拒否される場合、書き出される内容、終了コード
│   ├── generated_gcode.rs                       書き出した G-code を読み戻し、厳密にたどるテスト
│   ├── more.rs                                  追加のテスト：材料、層の読み込み、切断
│   ├── placement.rs                             `--origin` と `--bed` のテスト：ステンシルをシートのどこに置くか
│   ├── polygon.rs                               多角形や斜めのトラックに沿う開口部のテスト
│   ├── private_corpus.rs                        EH3D_CORPUS が指す非公開のサンプルファイル集に対するリーダーのテスト
│   ├── open_items.rs                            拒否される出力と値、件数付きのメモ、長円のペースト量、ほとんど開いていないパッドのテスト
│   ├── webs.rs                                  開口部間のウェブ、重複した開口部、収まるペースト量、`check --json` のテスト
│   └── window_program.rs                        同じ値でウィンドウが `convert` と同じプログラムを書くことのテスト
├── examples/
│   ├── paste.gtp                                試すためのサンプル
│   ├── paste.dxf                                同じパッドを図面（DXF）にしたもの
│   └── stencil.cfg                              全既定値を含む設定ファイル（`eh3d-stencilcam config` の出力と同じ）
├── docs/
│   ├── NOT_YET.md                               このバージョンに含めない良いアイデアとその理由、再検討の時期
│   ├── REQUIREMENTS.md                          要件の一覧：それぞれの状態、証拠、テスト
│   ├── SCOPE.md                                 目的、行わないこと、決して判断しないこと
│   ├── STATUS.md                                存在するもの、足りないもの、未決のこと
│   ├── THREAT_MODEL.md                          脅威モデル：守るものと信頼しないもの
│   ├── leads-by-form.md                         形状ごとの進入部・退出部と計算例
│   ├── architecture.json                        アーキテクチャ図のデータ
│   ├── structure.json                           構成図のデータ
│   └── THIRD_PARTY_NOTICES                      サードパーティの通知：プログラムのビルドに使うクレートとそのライセンス
├── tools/                                       CI と README のチェック、図のツール
├── images/                                      バナーとアーキテクチャ・リポジトリ構成の図
├── .github/                                     CI とリリースのワークフロー、Issue と PR のテンプレート
├── eh3d.project.json                            マニフェスト：バージョン、役割、成熟度、ビルドコマンド
├── Cargo.toml Cargo.lock                        ワークスペースと固定された依存関係
├── rust-toolchain.toml                          固定されたRustツールチェーン
├── CHANGELOG.md                                 各バージョンの変更点
├── AGENTS.md                                    リポジトリを変更する人のための規則
├── SECURITY.md SUPPORT.md                       脆弱性の報告方法と問い合わせ先
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   貢献方法、行動規範、ライセンス
```

</details>

## 🗺️ ロードマップと既知の制限

**現時点で分かっている制限**

* ウィンドウは画面でまだ確認しておらず、各開口の比は表示しません。それは `check` が行います。
* 機械でも実際のファイルの集まりでも試しておらず、独立したレビューも受けていません。
* 穴のあるパッドは開口にならず（理由はメモに出ます）、多角形は鋭い角のまま切断され、他の開口との間のブリッジは測定され、材料プロファイルは出発点で、鋼板向けの多パス切断はありません。

**次のステップ**

* 実際のペースト層とレーザーで試す。
* ウィンドウを画面で確認して仕上げる：各開口のペースト比の表示。
* 実際のファイルとスイートの他のプログラムで試す。

## 🌍 言語

README とテキストは、英語、スペイン語、フランス語、イタリア語、ドイツ語、中国語、日本語、ヨーロッパポルトガル語で提供されています。

## 🔗 関連プロジェクト

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): Gerber、Excellon、G コードのリーダー
* [EH3D-PHOENIX-LASER](https://github.com/JuanenRac/EH3D-PHOENIX-LASER): レーザー彫刻と切断
* [EH3D-GERBERVIEWER](https://github.com/JuanenRac/EH3D-GERBERVIEWER): Gerber レイヤー ビューアー
* [EH3D-TOOL-MANAGER](https://github.com/JuanenRac/EH3D-TOOL-MANAGER): CAM プログラム共通の工具庫
* [EH3D-CAM-DEBUGGER](https://github.com/JuanenRac/EH3D-CAM-DEBUGGER): 機械に届く前の G コード検査

## 📚 ドキュメント

* [変更履歴](CHANGELOG.md)
* [スコープ](docs/SCOPE.md)： このプログラムの目的、行わないこと、決して判断しないこと。
* [要件](docs/REQUIREMENTS.md)： 機能の一覧、それぞれの状態、それを示すテスト。
* [状況](docs/STATUS.md)： 存在するもの、足りないもの、まだ未決のこと。
* [脅威モデル](docs/THREAT_MODEL.md)： プログラムが守るもの、信頼しないもの、未解決の点。
* [まだ対象外](docs/NOT_YET.md)： このバージョンに含めなかった良いアイデア。
* [リポジトリ変更の規則](AGENTS.md)： リポジトリを変更する人のための規則。
* [アーキテクチャと構成のデータ](docs/architecture.json)：2 枚の図を描くためのデータ。
* [サードパーティの通知](docs/THIRD_PARTY_NOTICES)：プログラムのビルドに使うクレート、そのライセンスと著作権表示。

## 🤝 コントリビュートとコミュニティ

* プルリクエストの前に `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`、`python -I tools/ci_validate.py` を実行し、すべて通してください。[CONTRIBUTING.md](CONTRIBUTING.md) と[行動規範](CODE_OF_CONDUCT.md)を参照。
* README は 8 言語あります。文章の変更は 8 ファイルすべてで行い、2 枚の図は `tools/make_architecture.py` と `tools/make_structure.py` が `docs/architecture.json` と `docs/structure.json` から描きます。
* 脆弱性は非公開で報告してください：[SECURITY.md](SECURITY.md)。質問・提案・報告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 ライセンス

ソフトウェア：GPL-3.0-or-later。[LICENSE](LICENSE) を参照。スイートのハードウェア設計には CERN OHL-S を使います。
