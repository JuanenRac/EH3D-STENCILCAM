<!-- =============================================================================
EH3D-STENCILCAM
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-STENCILCAM banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-STENCILCAM
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | 🇨🇳 <b>中文</b> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### 由锡膏层生成锡膏钢网：开口、比例检查和切割路径

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.8-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**诚实检查 - 当前真正能运行的内容：** 一个 Rust 库和一个命令行程序（`eh3d-stencilcam`），有 403 个在电脑上运行的测试：把锡膏层的焊盘变成钢网开口（缩小、倒圆、按激光切缝补偿并检查锡膏脱模），并写成 G 代码或 HP-GL。它有一个窗口（用 `--features gui` 构建），可打开锡膏层并绘制焊盘和切割路径，窗口已在屏幕上看过，没有在机器上试过，也没有用大量真实文件验证过。

---

> **安全状态：** 本程序不控制任何机器，也不是安全系统。它的输出在机器上运行之前必须由人检查；这里的任何内容都没有在真实硬件上运行过。


## 📋 速览

| | |
|---|---|
| 版本 | `0.2.8` |
| 成熟度 | 可用 |
| 测试 | 403 |
| 技术栈 | Rust |
| 真实硬件 | 未试过：这里的任何内容都没有在机器上运行过 |

**跳转到：** [概述](#-概述) · [架构](#-架构) · [快速开始](#-快速开始) · [测试](#-测试) · [结构](#-仓库结构) · [相关项目](#-相关项目)

## 🚦 项目状态

每一行是本仓库的一个部分，灯号表示它今天做到了哪一步。内容依据仓库能够展示的证据（测试、构建、运行），而不是计划。

🟢 已完成并验证 · 🟡 可用，有已知限制 · 🟠 部分完成或尚未验证 · 🔴 未完成或不可用

| 领域 | 状态 | 在这里的含义 |
|---|---|---|
| 核心 | 🟡 | 把锡膏层的焊盘变成钢网开口（缩小、倒圆、按激光切缝补偿并检查锡膏脱模），并写成 G 代码或 HP-GL；已在电脑上用正常和损坏的输入测试，未用大量真实文件验证。 |
| 命令行 | 🟡 | `eh3d-stencilcam` 运行与库相同的函数并打印结果；每个错误都以消息和非零退出码返回。 |
| 测试 | 🟡 | 403 个测试通过（`cargo test`），包含正常情况、边界情况和损坏的输入，以及带有随机（固定种子）丢行和损坏链路的模拟激光器、重发、安全停止和续传。 |
| 安全 | 🟡 | 纯安全 Rust（`forbid(unsafe_code)`）：处理收到的文件时不会 panic，错误的值会返回带原因的错误；没有独立审查。 |
| 窗口 | 🟠 | 已编写（egui，`--features gui`）：打开或拖入锡膏层、选择材料、编辑参数、查看焊盘和切割路径（锡膏无法脱出的开口为红色）、缩放和平移、导出；其逻辑已测试，但尚未在屏幕上看过。 |
| 真实硬件 | 🔴 | 未试过：这里的任何内容都没有在机器上运行过。 |
| 文档 | 🟡 | 八种语言的 README、更新日志，以及由 `docs/` 绘制的两张图。 |

## 🎯 概述

* **开口**（`src/openings.rs`）：锡膏层中每个闪现的焊盘（矩形、圆形或长圆形，无论文件单位如何一律用毫米）都是一个开口；按材料的百分比缩小，并按激光切缝缩小切割线，使孔达到要求的尺寸。底面钢网可以镜像。
* **比例**（`src/openings.rs`）：长宽比（短边除以板厚，至少 1.5）和面积比（开口面积除以孔壁面积，至少 0.66）决定锡膏能否脱模；不合格的开口会连同位置一起报告，在查看之前（或使用 `--force`）`convert` 拒绝写出。
* **路径**（`src/output.rs`、`src/profile.rs`）：倒圆的矩形、圆和长圆按最近优先的顺序组成闭合路径；激光用恒定功率的 G 代码，移动时关闭激光，或每毫米 40 单位的 HP-GL；Mylar、Kapton 和钢的配置（厚度、缩小、圆角半径和切缝）仅作为起点。
* **不会写出不完整的钢网：** 当图层中有无法变成开口的焊盘、走线或区域（带孔的区域或过长的轮廓，以及在 `polygon_openings = no` 时的多边形、不是矩形的区域、斜向走线）时，除非给出 `--force`，否则 `convert` 拒绝写出文件。没有任何开孔时，即使加上 `--force`，`convert` 也不写任何文件，并以 1 结束。
* **可能被截断的图层不会写出：** 当读取器怀疑形状不是整个图层或尺寸不对时（没有结束命令、单位为推测或可能是英寸），除非给出 `--force`，否则 `convert` 也会拒绝写出；窗口同样会拒绝，只有勾选强制输出的复选框时才会写出。
* **图层从字节读取：** `--max-bytes N` 会拒绝超过上限（默认 256 MiB）的文件；非 UTF-8 的文本按 Latin-1 读取并给出警告。读取器的警告和错误连同稳定的代码一起输出，`--hide CODE[,CODE]` 可省略这些代码的提示；读取器的错误算作图层丢失了一部分，因此除非给出 `--force`，否则 `convert` 拒绝写出。开口来自按 EH3D-GERBERVIEWER 合成后的图层：步进重复的每个副本、扣除后的清除极性、每次闪绘处的块光圈，以及带孔和棱角的光圈。仍带有孔的焊盘，或既非矩形、圆形也非长圆形的形状，不会成为开口；无法合成的内容会记为说明，因此除非给出 `--force`，`convert` 拒绝写出。 `--arc-tolerance MM` 设定圆弧的跟随精度，文件过大时的拒绝信息使用设置项 `language` 指定的语言显示（默认为系统语言）。含有两种不同单位、第二个不同的格式，或同一程序段内重复字的图层（`units-conflict`、`format-redefined`、`word-repeated`）同样会被拒绝，窗口也会显示这些行。
* **窗口会对存疑的图层发出警告：** 当读取器指出图层可能被截断或使用其他单位（没有结束命令、单位为推测、可能是英寸），或文件通过 `.FileFunction` 声明自己不是锡膏层时，窗口状态栏会保留一条警告；钢网仍会照常计算。`check` 已将这样的图层作为无法定论结束。
* **一个焊盘，一个开口：** 由宏的一次闪光用多个图形画出的焊盘（例如用一个多边形、四个圆和四条线写成的圆角矩形），在应用缩小比例、单边内缩和割缝补偿之前先合并为一个开口，焊盘的圆角随之变化。同一次闪光中互不接触的图形仍是各自独立的开口，两次闪光绝不合并；合并后留有孔洞、不是边与坐标轴平行的矩形、圆角矩形、长圆形或圆形，或无法安全完成的合并，会给出提示且不开口。在 `stencil.cfg` 中设置 `unite_flash_shapes = no` 则每个图形各开一个口并单独缩小。仅在合成的图层上试过。

## 🧩 在 EH3D 中的角色

EH3D-STENCILCAM 是 EH3D Fabrication Suite 的一个程序。它以库和命令行的形式工作，用 `--features gui` 构建时还是一个与套件其他程序外观一致的窗口。它读写简单的文件，因此可以单独使用，也可以用在其他程序之间。

## 🏛️ 架构

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-STENCILCAM 的架构：谁在使用、包含什么、依赖什么" width="100%">
</p>


本仓库各部分如何配合：谁使用它、它包含什么、它依赖什么。图由 `docs/architecture.json` 绘制并与代码核对。

## 🖼️ 屏幕截图

<p align="center">
  <img src="images/screens/stencilcam-01-window.png" alt="载入示例锡膏层的窗口" width="100%">
</p>

<p align="center"><em>载入示例锡膏层的窗口：焊盘、每个开口的切割路径，以及无法释放锡膏的开口，其提示显示在底部。</em></p>

## ✨ 功能

* **库加命令行：** `eh3d-stencilcam` 的每个命令都是库中的函数，套件中的其他程序无需启动进程即可调用。
* **严格的命令行：** 写错的选项（`--powr`）或多余的词会产生指明它的错误，而不是被忽略；否则程序会用默认值生成输出。
* **损坏输入的测试：** 测试还会输入空文件、乱码、巨大数字和被截断的文件，任何情况都不允许 panic。
* **不猜测：** 没有意义的值是一个说明哪个值、为什么的错误，绝不是只是看起来正确的结果。
* **激光程序不会写到一半：** G-code 或 HP-GL 文件在命令行和窗口中都先写入真实文件旁的临时文件，再改名覆盖，因此中断或磁盘已满时保留的是完整的旧文件，而不是在切割中途停止的程序。失败时会删除临时文件，错误以代码 `file_unwritable` 和文件名开头。
* **没有 unsafe 代码：** 库和程序中都有 `#![forbid(unsafe_code)]`。
* **G 代码带有标准文件头，排序也更快：** 文件以生成器、单位以及图层及其 SHA-256 的注释行开头，尖角矩形没有重复的点，切割顺序用网格求得，因此十万个开口也能瞬间排好。
* **激光点亮后的等待:** `--laser-wait 秒数` 在每个 `M3` 之后写入 `G4` 等待,使激光在机头移动之前达到功率(默认为0:不等待);测试用套件的读取器重新读取G-code,找不到任何警告,也没有激光关闭时的切削。 `--rapid MM_MIN`（也可在 `stencil.cfg` 中用 `rapid_mm_min`，范围 100 到 100000，默认 0：不估算）是关闭激光时的移动速度：此时 `convert` 会打印 G-code 作业的预计时间（切割、等待激光和移动；不计机器的加减速）。
* **材料及其数值：** `--material mylar|kapton|steel` 选择材料配置，`--thickness MM`、`--shrink PERCENT`、`--radius MM` 和 `--kerf MM` 替换其中一个数值；`--mirror` 生成底面的钢网。
* **把钢网放到板材上：** `--origin X,Y` 把开口的左下角移到 X,Y，`--bed 宽,高` 在机头会离开工作台时拒绝写出：轮廓上的点，或在 G-code 中引入线的起点和引出线的终点；不给出时按电路板的坐标原样使用。窗口在相同的数值下写出与 `convert` 相同的程序：参数中有引入线和引出线（也可按形状设置）、激光等待时间、切割次数、原点和工作台，并略去同一位置重复的开口。
* **每次切割都有直线引入段和引出段：** G-code 用位于开口内部（将脱落部分）的直线开始和结束每条轮廓，因此起点和终点的烧痕绝不会落在开口边缘或保留的薄片上（默认各 0.3 mm，`--lead-in MM`、`--lead-out MM`，或 `stencil.cfg` 中的 `lead_in_mm` 和 `lead_out_mm`；0 表示不写，程序与不带引入引出段时写出的相同）。该直线从轮廓第一个点沿其拐角的平分线引出，且绝不超过开口中部。机头前往引入段起点时激光保持关闭，在该处点亮（如有要求则等待），并在引出段末端关闭。HP-GL 中不写这两段。
* **按形状设置引入段和引出段：** 圆形开口和矩形开口可以有各自的引入段和引出段（`--lead-in-round MM`, `--lead-out-round MM`, `--lead-in-rect MM`, `--lead-out-rect MM`，或 `stencil.cfg` 中的 `lead_in_round_mm`, `lead_out_round_mm`, `lead_in_rect_mm`, `lead_out_rect_mm`，范围 0 到 5 毫米）；未给出的取通用的 `--lead-in` 或 `--lead-out`，长圆形开口始终使用通用值。时间估算按各形状的值计算。参见 `docs/leads-by-form.md`。
* **未明确要求时会拒绝的内容：** 文件自身声明不是锡膏层的图层、可能被截断或未注明单位的图纸，以及位于另一个开孔内部的开孔，不加 `--force`（窗口中的“仍然输出”复选框）就不会写出，`check` 也不予通过；底面锡膏层未加 `--mirror`、或顶面锡膏层加了它，会给出警告。不是本工具程序的文件只有加 `--overwrite` 才会被替换，电路板的图层或钻孔文件永远不会被替换。窗口中的该复选框和镜像不会带到下一个图层。
* **可以用图纸作为输入，并在 `stencil.cfg` 中设置速度、激光功率刻度和遍数：** 以 `.dxf` 结尾的文件按图纸读取（圆成为圆形开口，边沿坐标轴的闭合矩形成为矩形开口；会读取图纸的单位，其他图元只作提示，因此除非给出 `--force`，`convert` 拒绝写出）；`--feed`、`--smax` 和 `--passes`（文件中为 `feed_mm_min`、`smax` 和 `passes`；默认 600 mm/min、1000 和一遍）设置切割速度、激光功率刻度上限和每条轮廓切割的遍数。仅在计算机上测试：尚未在激光器上切割过任何东西。
* **`check` 中的窄桥、重复开口与锡膏量：** `--min-web MM`（或 `stencil.cfg` 中的 `min_web_mm`，0 至 5 mm，默认 0.1，0 表示不警告）会在 `check` 和 `convert` 中警告桥（两个开口之间保留的片材）更窄、或相互接触或重叠的两个开口，并且绝不会中止 `convert`；形状、尺寸和位置相同的两个开口是同一个孔，因此第二个会连同一条注释被略去，而不是被切割两次；`check` 会输出每种形状的开口数量以及它们容纳的锡膏量（微升），`check --json` 则将这些内容和其余结果作为单个 JSON 对象输出，供其他程序使用。仅在计算机上测试过。
* **工具库的板材：** `--sheet-file SHEETS.csv --sheet NAME`（或 `stencil.cfg` 中的 `sheet_file` 和 `sheet_name`）从工具库导出的板材表（`export-sheets-csv`）中取一块板材：其厚度、每个开口每边的缩小量、切缝宽度（切缝为 0 时取 `--crib` 中激光的光束宽度）和比值限制会取代材料的对应值。列按名称查找，文件按大小（1 MiB）和行数限制读取，每个错误都指出其行号，命令行优先于板材，板材优先于设置文件。没有任何数值是本程序的默认值：限制为 0 表示不设限。窗口会显示所选板材。
* **以图纸作为输出：** `convert 图层 输出.dxf` 按模板实际的样子，把开口写成以毫米为单位的圆和矩形，本程序可以把它们读回；长圆形开口会被拒绝（`--force` 可将其略去），已存在的文件绝不会被替换，除非给出 `--overwrite`（默认的 `--create` 会拒绝）。圆角焊盘同样无法绘制，按长圆形处理。 多边形（`polygon_openings`）随后以由其角点组成的闭合多段线写出，含有这种多段线的图纸会被读回为多边形。
* **窗口读取 `stencil.cfg`、提示过窄的连桥并可输出图纸：** 它像 `--config` 一样读取设置文件（*设置文件...* 按钮、拖入的 `.cfg` 或 `gui --config 文件`），范围和拒绝条件相同，并使用其中指定的片材和预计时间；它列出连桥窄于 `min_web_mm` 的开口对；以 `.dxf` 结尾的名称会得到与 `convert` 相同的图纸，且从不覆盖已有文件。
* **缩小、分格、拼板与比较：** `extra_reduction_round_mm`, `extra_reduction_rect_mm`, `extra_reduction_obround_mm`（`--extra-reduction-round`、`-rect`、`-obround`）对某一形状开孔的每条边再多缩或少缩；`windowpane_min_mm`, `windowpane_pane_mm`, `windowpane_web_mm`（`--windowpane-min`、`--windowpane-pane`、`--windowpane-web`）把大矩形分成多个小格，使散热焊盘不再是一个大孔；`panel_columns`, `panel_rows`, `panel_pitch_x_mm`, `panel_pitch_y_mm`（`--panel CxR`、`--panel-pitch X,Y`）重复排布电路板。默认全部关闭，写在 `stencil.cfg` 中，窗口同样遵循。`compare LAYER.gtp STENCIL.dxf` 指出哪些焊盘没有开孔、哪些开孔不在任何焊盘上或超出焊盘（`compare_tolerance_mm`、`--tolerance`），以及焊盘面积中开孔所占的比例。仅在计算机上测试过：尚未印刷过锡膏。拼板中的电路板可以旋转：`panel_turn_deg`（`--panel-turn`）、`panel_turn_every`（`--panel-turn-every`：all、columns、rows、checker）以及 `panel_turn_center_x_mm`、`panel_turn_center_y_mm`（`--panel-turn-center X,Y`）。窗口为这些值各提供一个输入框，窄连筋检查也包括多边形。 当某个焊盘的开口比例低于 `compare_min_open_percent`（默认 40，0 表示不设下限）时，`compare` 也以 1 结束。`convert` 的输出由扩展名决定：`.nc`、`.ngc`、`.gcode`、`.gc`、`.tap`、`.cnc`、`.txt` 或无扩展名为 G 代码，`.plt`、`.hpgl`、`.hp`、`.hgl` 为绘图，`.dxf` 为图纸；其他扩展名会被拒绝。

## 🔒 安全与防护

| 威胁 | 防御 |
|---|---|
| 损坏、被截断或为空的文件 | 不会 panic：测试在每个位置截断有效输入并输入乱码 |
| 没有意义的数字（负数、非有限值、过大的数） | 以指出该值的错误拒绝；不会被舍入成看似合理的值 |
| 不安全的内存使用 | 带 `forbid(unsafe_code)` 的纯安全 Rust |

**没有防御的内容：** 无错误产生的结果不等于经过验证的结果。这里没有任何内容了解机器的极限，程序也没有经过独立审查。请私下报告漏洞（见 [SECURITY.md](SECURITY.md)）。

## 🔌 接口

库为 `eh3d_stencilcam`（`use eh3d_stencilcam::...`），命令行为 `eh3d-stencilcam`。命令如下；每个命令把结果打印到标准输出，把错误以非零退出码报告到标准错误。除非要求使用服务器模式（见“配置”一节），否则不会使用网络。

另一个唯一的连接是窗口中的新版本提示（**有新版本时通知我**，在您开启之前一直关闭）：最多每天一次向 GitHub 查询最新发布版本并校验其签名记录；不下载、不安装任何内容，也不发送任何关于您或您的文件的信息。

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

**套件项目。** `.eh3d` 文件为每个程序保存一个分支。`project info FILE.eh3d` 显示作业（`manufacturing/` 分支，即一个 `.eh3dproj` 包）的图层和项目中保存的钢网；`project convert FILE.eh3d [--layer NAME] [--plt]` 用与 `convert` 相同的选项和拒绝条件，把作业的每个锡膏层（或指定的图层）转换为钢网，并连同该图层的副本和来源分支的内容只保存到 `stencilcam/` 分支。之后作业如有改动，`project info` 会提示钢网已过期，并以 1 结束。在窗口中，拖入 `.eh3d` 会打开其作业的锡膏层（顶面和底面从列表中选择），钢网可保存回项目；薄片表（`.csv`，拖入或用按钮打开）以列表方式提供薄片。当保存会移除项目或其分支的签名时，窗口会先询问，不同意则什么也不写。自在窗口中打开或保存之后被另一个程序保存过的工程不会被覆盖（在等待确认期间被保存也一样）：窗口会提示，并可选择重新读取工程（若作业中仍有同一层则使用该层）、以其他名称保存一个包含该钢网的副本，或关闭。命令 `project convert` 同样会检查：如果在生成钢网期间有其他程序保存了项目，则不会覆盖写入任何内容。

## ⚙️ 配置

一个小的设置文件 `stencil.cfg`（`键 = 值`，每行一个，`#` 开始注释）保存值得调整的内容：`lead_in_mm` 和 `lead_out_mm` 是每条轮廓之前的直线引入段和之后的引出段的长度（默认 0.3 mm，范围 0 到 5；0 表示不写），`laser_wait_s` 是激光点亮后的等待（默认 0，最长 60）。`eh3d-stencilcam config` 会打印带有所有默认值的文件（`examples/stencil.cfg` 就是该文件），`--config FILE` 读取文件；`--lead-in MM`、`--lead-out MM` 和 `--laser-wait 秒数` 在命令行给出同样的设置并优先于文件。未知的键、重复的键或超出范围的值会报错并指出其行号。其余内容通过命令行参数给出（见接口），每个默认值都写在命令的帮助中（`eh3d-stencilcam help`）。固定的限制是代码中的具名常量，并有测试覆盖。`lead_in_round_mm`, `lead_out_round_mm`, `lead_in_rect_mm`, `lead_out_rect_mm`（对应选项 `--lead-in-round`、`--lead-out-round`、`--lead-in-rect` 和 `--lead-out-rect`）分别给出圆形开口和矩形开口的引入段和引出段；它们在文件中以注释形式给出，未给出时使用通用的 `lead_in_mm` 和 `lead_out_mm`。 `min_web_mm`（对应 `--min-web`）是两个开口之间不会被警告的最窄桥宽（默认 0.1 mm，范围 0 至 5；0 表示不警告）。 `min_aspect` 和 `min_area`（对应 `--min-aspect` 和 `--min-area`）是开口无法释放锡膏的比值下限（默认 1.5 和 0.66）；`region_fit_percent`（对应 `--region-fit`，默认 0，最大 20）会把几乎填满其外接矩形的区域（如切角焊盘）按该矩形开口。`--crib FILE.csv --crib-laser NAME` 从工具库导出的 CSV 中的激光工具取切缝宽度。未通过的检查以代码 1 结束，所问内容有误（未知的命令、选项或设置，无意义的值，或缺少的内容）以代码 2 结束。 `compose_layers`（yes）、`step_repeat_max_commands`（1000000）、`compose_max_items`（1000000）和 `compose_max_cuts`（100000）说明在生成开口之前如何合成图层；当 `compose_layers = no` 或超过上限时，未绘出的内容会记为说明。 `unite_flash_shapes`（yes）在缩小之前把宏的一次闪光中的图形合并为一个开口。 `polygon_openings`（yes，也可用 `--polygons` 和 `--no-polygons`）沿轮廓以尖角打开不是矩形的区域和斜向走线；`check` 用最小宽度、面积和周长测量它们的锡膏比例，窗口会显示并切割它们，`convert` 把它们写成 G 代码、HP-GL 或图纸（由其角点组成的闭合多段线）。`polygon_openings = no` 会略去它们并说明。 如果 `check` 什么都没发现、但图层的一部分未能检查（无法成为开口的图形、读取器错误、可能被截断或单位不同的文件、没有任何开口），同样视为无法定论并以 1 结束：这不算通过。`inconclusive_exit_zero = yes` 可让这样的检查以 0 结束，输出仍会说明。

**服务器模式。** `convert --to-server` 会把刚写出的 G 代码（或 HP-GL 绘图）连同切割所用的数值作为工件保存到 EH3D 服务器，`check --json --to-server` 则保存检查结果，供套件中的其他程序在那里找到。 连接使用套件统一的客户端（EH3D-COMMON 的 `eh3d-serverclient`），其键写在设置文件中：`server_address`（`host:port`，为空表示关闭）、`server_token`（只写，从不显示）、`server_machine`、`server_timeout_s`（1 到 120，默认 15）、`server_retries`（0 到 5，默认 2）、`server_mdns`（默认 `off`）和 `server_max_answer_mib`（1 到 256，默认 8）。服务器的拒绝会按其代码以设置项 `language` 指定的语言说明（默认 `auto` 即系统语言，也可选 `en`、`es`、`de`、`fr`、`it`、`ja`、`zh`、`pt`）；读取该文件时，它同时决定命令中已翻译的拒绝信息和窗口的语言。Windows 系统通常不提供语言，请在此指定。`eh3d-stencilcam server status --config FILE` 显示设置（令牌显示为 `***`）和服务器的回答。没有地址就不会发送任何内容，本地工作也从不依赖服务器。

## 🚀 快速开始

需要稳定版 Rust 工具链（1.89 或更新）。

```bash
cargo build --release
cargo test
cargo run --release -- check examples/paste.gtp
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/paste.gtp   # a picture of the window
```

要在不手动打开窗口的情况下截取窗口图像，请使用 `--shot FILE.png` 运行（还可用 `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`）：它按该尺寸打开，保存 PNG，不保留任何设置并自动关闭（写入文件成功时退出码为 0，否则为 1，参数错误时为 2）。

## 🧪 测试

测试套件有 403 个测试（`cargo test`，CI 在 Windows 和 Linux 上运行）。它们检查正常情况、边界情况和损坏的输入：空文件、乱码和被截断的文件绝不会 panic。CI 还运行 `cargo fmt --check`、把警告当作错误的 `cargo clippy` 以及 `python -I tools/ci_validate.py`。

## 🏗️ 构建与发布

版本号位于 `Cargo.toml` 和 `eh3d.project.json`；每个版本在 [CHANGELOG.md](CHANGELOG.md) 中都有条目。`build.bat` / `build.sh` 构建程序，`test.bat` / `test.sh` 运行测试，`run.bat` / `run.sh` 用示例运行。版本发布在 GitHub 上。

### 下载

每个版本都提供带窗口的程序，适用于 Windows（64 位和 32 位）和 Linux（64 位），文件名为 `<名称>-<版本>-<系统>.zip`（Windows）或 `.tar.gz`，内含程序、许可证、自述文件、图标和示例。这些文件由 GitHub Actions 构建，连同其 SHA-256 列在 `eh3d-release.json` 中，并使用 EH3D 的密钥签名。要检查下载的文件，请将其哈希与旁边的 `.sha256` 文件比较（`sha256sum -c`），并用旁边的 `.sig` 文件检查签名（`ssh-keygen -Y verify`）。每个版本还带有一个 `SHA256SUMS` 文件，列出其全部文件的 SHA-256（`sha256sum -c --ignore-missing SHA256SUMS`）；在加入此文件之前发布的版本没有它。

## 📂 仓库结构

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-STENCILCAM 的仓库结构" width="100%">
</p>

<details>
<summary>目录树的文本版</summary>

```text
EH3D-STENCILCAM/
├── src/
│   ├── cli_args.rs                              命令行参数：每个小工具中的同一个文件
│   ├── compare.rs                               开孔图与锡膏层的比较
│   ├── config.rs                                设置文件：切割的引入段和引出段以及激光等待
│   ├── crib.rs                                  从工具库的 CSV 表读取激光切缝宽度和板材
│   ├── dxf_in.rs                                读取图纸（DXF）：圆和矩形成为开口，其余只作提示
│   ├── dxf_out.rs                               把开口写成由圆和矩形组成的图纸（DXF）
│   ├── eh3dfile.rs                              .eh3d 项目：读入作业的锡膏层，钢网存入自己的分支
│   ├── gui.rs                                   窗口（egui，gui 特性）：绘制状态并传递用户的操作
│   ├── lang.rs                                  窗口的文字（八种语言）
│   ├── layer.rs                                 从字节读取图层，并按代码显示读取器的提示
│   ├── layout.rs                                按形状缩小、分格与拼板
│   ├── lib.rs                                   库：每个命令所使用的部分
│   ├── main.rs                                  命令行
│   ├── openings.rs                              逻辑的一部分
│   ├── output.rs                                逻辑的一部分
│   ├── polygon.rs                               沿多边形或斜向走线的开口
│   ├── profile.rs                               逻辑的一部分
│   ├── reasons.rs                               以窗口语言说明拒绝原因
│   ├── server.rs                                服务器模式：把程序的结果作为产物保存到 EH3D 服务器
│   ├── sim.rs                                   模拟激光器与链路：丢行、重发、安全停止和续传
│   ├── unite.rs                                 把宏的一次闪光中的图形合并为一个焊盘
│   └── window.rs                                无需屏幕的窗口状态：层、材料、参数、切割、导出和状态
├── tests/
│   ├── fuzz.rs                                  固定种子的测试：损坏的文件、截断和异常数字
│   ├── dxf.rs                                   DXF 图纸、速度、激光功率刻度和切割遍数的测试
│   ├── estimate.rs                              作业预计时间和设置中快速移动速度的测试
│   ├── lead_forms.rs                            按开口形状设置引入段和引出段及其设置的测试
│   ├── layout.rs                                按形状缩小、分格、拼板、比较与帮助
│   ├── panel_turn.rs                            拼板旋转、多边形连筋与窗口中的版面值
│   ├── leads.rs                                 切割直线引入段和引出段以及设置文件的测试
│   ├── reading.rs                               文件读取测试：大小限制、非 UTF-8 文本、按代码的提示
│   ├── readme.rs                                运行 README 和 run 脚本所承诺内容的测试
│   ├── stencil.rs                               库和命令行的测试
│   ├── strict.rs                                命令行测试：它不认识的选项和词
│   ├── atomic_write.rs                          经改名的临时文件写入的测试
│   ├── window_cli.rs                            测试没有 gui 特性的构建仍然只是命令行
│   ├── window_config.rs                         比较窗口与命令的测试：设置、连桥、图纸
│   ├── reqs.rs                                  需求登记表的测试
│   ├── shape_open.rs                            宏焊盘、区域和沿轴走线生成开口的测试
│   ├── ratio_limits.rs                          比值下限、其原因和退出码 1 的测试
│   ├── crib_kerf.rs                             从工具库 CSV 读取切缝宽度、其限制和损坏表格的测试
│   ├── sheets.rs                                工具库板材的测试：读取、选项、设置和窗口
│   ├── dxf_out.rs                               开口图纸的测试：回读，绝不覆盖已有文件
│   ├── project.rs                               项目测试：分支、过期、命令行、窗口和薄片
│   ├── unite.rs                                 多图形焊盘合并为一个开口的测试
│   ├── cli.rs                                   命令行测试：什么被拒绝、写出什么以及退出码
│   ├── generated_gcode.rs                       读回写出的 G-code 并严格走一遍的测试
│   ├── more.rs                                  更多测试：材料、层的读取和切割
│   ├── placement.rs                             `--origin` 和 `--bed` 的测试：钢网在板材上的位置
│   ├── polygon.rs                               沿多边形或斜向走线的开口的测试
│   ├── private_corpus.rs                        用 EH3D_CORPUS 指定的私有样本文件集测试读取器
│   ├── open_items.rs                            测试被拒绝的输出和数值、带数量的备注、长圆形锡膏量和几乎未开口的焊盘
│   ├── webs.rs                                  开口之间的桥、重复的开口、容纳的锡膏量和 `check --json` 的测试
│   └── window_program.rs                        窗口用相同数值写出与 `convert` 相同程序的测试
├── examples/
│   ├── paste.gtp                                试用的示例
│   ├── paste.dxf                                同样的焊盘，以图纸（DXF）形式给出
│   └── stencil.cfg                              包含所有默认值的设置文件，与 `eh3d-stencilcam config` 的输出相同
├── docs/
│   ├── NOT_YET.md                               本版本暂不包含的好想法及其原因和时机
│   ├── REQUIREMENTS.md                          需求登记表：每项的状态、证据和测试
│   ├── SCOPE.md                                 用途、不做什么以及永远不由它决定的事
│   ├── STATUS.md                                已有的、缺少的和仍未决定的
│   ├── THREAT_MODEL.md                          威胁模型：保护什么、不信任什么
│   ├── leads-by-form.md                         按形状设置引入段和引出段，附计算示例
│   ├── architecture.json                        架构图数据
│   ├── structure.json                           结构图数据
│   └── THIRD_PARTY_NOTICES                      第三方声明：构建程序所用的 crate 及其许可证
├── tools/                                       CI 和 README 检查及绘图工具
├── images/                                      横幅图以及架构和仓库结构图片
├── .github/                                     CI 与发布工作流、Issue 和 PR 模板
├── eh3d.project.json                            清单：版本、角色、成熟度和构建命令
├── Cargo.toml Cargo.lock                        工作区及其锁定的依赖
├── rust-toolchain.toml                          固定的 Rust 工具链
├── CHANGELOG.md                                 每个版本的变更
├── AGENTS.md                                    修改本仓库的人需要遵守的规则
├── SECURITY.md SUPPORT.md                       如何报告漏洞及在哪里提问
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   参与贡献、行为准则和许可证
```

</details>

## 🗺️ 路线图与已知限制

**目前已知的限制**

* 窗口尚未在屏幕上看过，也不显示每个开口的比例：这由 `check` 完成。
* 没有在机器上试过，也没有用大量真实文件验证过，也没有独立审查。
* 带孔的焊盘不会变成开口（备注会说明原因），多边形以尖角切割，它与其他开口之间的桥宽会测量，材料配置只是起点，也没有针对钢板的多道切割。

**下一步**

* 用真实的锡膏层和激光器试用。
* 在屏幕上查看窗口并完善它：每个开口的锡膏比例显示。
* 用真实文件和套件的其他程序进行试用。

## 🌍 语言

README 和文本提供英语、西班牙语、法语、意大利语、德语、汉语、日语和欧洲葡萄牙语版本。

## 🔗 相关项目

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): Gerber、Excellon 和 G 代码的读取器
* [EH3D-PHOENIX-LASER](https://github.com/JuanenRac/EH3D-PHOENIX-LASER): 激光雕刻和切割
* [EH3D-GERBERVIEWER](https://github.com/JuanenRac/EH3D-GERBERVIEWER): Gerber 层查看器
* [EH3D-TOOL-MANAGER](https://github.com/JuanenRac/EH3D-TOOL-MANAGER): CAM 程序共用的刀具库
* [EH3D-CAM-DEBUGGER](https://github.com/JuanenRac/EH3D-CAM-DEBUGGER): G 代码到达机器之前的检查

## 📚 文档

* [更新日志](CHANGELOG.md)
* [范围](docs/SCOPE.md)： 程序的用途、不做什么，以及永远不由它决定的事。
* [需求](docs/REQUIREMENTS.md)： 功能登记表、每项的状态以及证明它的测试。
* [状态](docs/STATUS.md)： 已有的、缺少的和仍未决定的。
* [威胁模型](docs/THREAT_MODEL.md)： 程序保护什么、不信任什么以及仍未解决的问题。
* [暂不包含](docs/NOT_YET.md)： 本版本暂不包含的好想法。
* [修改仓库的规则](AGENTS.md)： 修改本仓库的人需要遵守的规则。
* [架构与结构数据](docs/architecture.json)：绘制两张图所用的数据。
* [第三方声明](docs/THIRD_PARTY_NOTICES)：构建程序所用的 crate、它们的许可证和版权声明。

## 🤝 参与贡献与社区

* 提交拉取请求前请运行 `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test` 和 `python -I tools/ci_validate.py`：必须全部通过。见 [CONTRIBUTING.md](CONTRIBUTING.md) 和[行为准则](CODE_OF_CONDUCT.md)。
* README 有八种语言：修改文字要在八个文件中同时进行，两张图由 `tools/make_architecture.py` 和 `tools/make_structure.py` 根据 `docs/architecture.json` 和 `docs/structure.json` 绘制。
* 请私下报告漏洞：[SECURITY.md](SECURITY.md)。问题、想法和报告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 许可证

软件：GPL-3.0-or-later。见 [LICENSE](LICENSE)。套件的硬件设计使用 CERN OHL-S。
