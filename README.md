# 元素音阶 · 像素原型

[![CI](https://github.com/X15964623340/elemental-scale/actions/workflows/ci.yml/badge.svg)](https://github.com/X15964623340/elemental-scale/actions/workflows/ci.yml)
[![在线试玩](https://img.shields.io/badge/%E5%9C%A8%E7%BA%BF%E8%AF%95%E7%8E%A9-x15964623340.github.io-C15F3C)](https://x15964623340.github.io/elemental-scale/)
[![License: MIT](https://img.shields.io/badge/license-MIT-4A7C59.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.97%2B-DEA584.svg)](https://www.rust-lang.org)
[![Dioxus](https://img.shields.io/badge/Dioxus-0.7-6C7A89.svg)](https://dioxuslabs.com)

用 Rust（Dioxus 0.7）写的四轨音乐创作玩具：4 个轨道（鼓 / 贝斯 / 和弦 / 旋律）、按 16 分音符真跑的时序引擎、24 种由小动物演奏的程序化音色、8 节乐理课，写完能导出标准 MIDI，还能和小动物乐队一起“演出”。界面、角色与占位内容均为本项目的独立实现，实体名用化学元素代替。

> **在线跑**：https://x15964623340.github.io/elemental-scale/
> **下载**：https://github.com/X15964623340/elemental-scale/releases （Linux 桌面包 / Web 静态站包）

<img src="docs/all.png" width="360" alt="写曲子页四轨全景：16 格 × 4 轨道的步进编辑器">

## 页面一览

五个主页面，加上写曲子页的两种编辑视图，一共八张实机截图。

| 练习室 | 作品库 | 写曲子 |
| --- | --- | --- |
| <img src="docs/home.png" width="240"> | <img src="docs/lib.png" width="240"> | <img src="docs/studio.png" width="240"> |

| 四轨全景 | 和弦抽屉 | 学写歌 |
| --- | --- | --- |
| <img src="docs/all.png" width="240"> | <img src="docs/chords.png" width="240"> | <img src="docs/course.png" width="240"> |

| 乐队 | 音色 |
| --- | --- |
| <img src="docs/band.png" width="240"> | <img src="docs/voice.png" width="240"> |

- **练习室**：极简首页——问候、创作输入框、建议 chip、最近作品；底部仍是四个入口。
- **作品库**：自由创作列表，作品封面 + PLAY，另有「创建新项目」。
- **写曲子**：1–10 小节 × 16 格 × 4 轨道步进编辑器（氦 He 鼓 / 碳 C 贝斯 / 氧 O 和弦 / 氢 H 旋律），一格是 16 分音符。单轨编辑与四轨全景可一键切换；点小节号任意格跳播；每条轨道 tab 右上角的圆点单独静音；和弦抽屉可把卡农 / 50 年代 / 伤感 / 终止式四条进行一键铺满和弦轨；设置抽屉改长度（1 / 2 / 4 / 10 小节，10 小节需会员）和 BPM，播放中改动即时生效，并可一键导出 MIDI。
- **学写歌**：8 节课（H / He / Li / C / N / O / Fe / Ne 编号），已完成 / 进行中 / 未解锁三态，点开是课程摘要弹层。
- **乐队**：四位简笔画乐手 + 四条轨道缩略条 + 可拖动进度条 + 播放控制；缩略条按时长渲染当前格，静音的声部会置灰。

## 视觉

整体视觉是暖中性极简：米白纸感底、近黑正文、陶土色 `#C15F3C` 作唯一强调色。

- 底色 `#F7F5EE`，卡面纯白、圆角 12–16px，不用描边和投影，靠留白分层
- 标题用衬线（Noto Serif CJK），正文与控件用无衬线；全站统一常规字重
- 首页按「AI 首页」的语法重做：一句问候 → 一个输入框 → 几个建议 chip → 最近列表
- 内容仍是元素命名的四个声部，配色收敛成陶土 / 灰蓝 / 鼠尾草 / 赭石

## 声音 · 24 种音色

全部由 Web Audio 现场合成，不打包任何音频文件。每条轨道可以单独换音色，点格子会用它当前音色即时试音。

| 声部 | 音色 |
| --- | --- |
| 氦 He 鼓（兔子 氦氦） | 小鼓、军鼓、木鱼、铃鼓、沙锤、大鼓 |
| 碳 C 贝斯（猴子 碳碳） | 低音提琴、合成贝斯、木贝斯、大管、电贝斯、拨弦贝斯 |
| 氧 O 和弦（小狗 氧氧） | 钢琴、风琴、竖琴、尤克里里、合成铺底、八音盒 |
| 氢 H 旋律（小猫 氢氢） | 长笛、口琴、小号、铃铛、口哨、电子 Lead |

音色参数（波形 / 噪声比例 / 滤波 / 倍频 / 衰减）写在 `src/audio.js` 的 `V` 表里，想加第 25 种音色只要补一行参数 + 一条 `VOICES` 元数据。

## 时序与播放头

播放不再是「每 300 毫秒走一格」的假循环。谱面先编译成一张事件表，再交给 Web Audio 按绝对时间排期：

- 一格等于一个 16 分音符，`60 / BPM / 4` 秒；改 BPM，下一格立刻变快慢
- `setInterval(20ms)` 加 0.15 秒前瞻，每个音符用 `start(when)` 钉在音频时间轴上，长时间播放不会漂
- 播放头反过来由 `AudioContext.currentTime` 推算；没有可用音频设备时退回 `performance.now()` 墙钟，界面照常排练（本机 WebKit 缺 `autoaudiosink`，走的就是这条路径）
- 点小节号任意一格可跳播；播放中改 BPM / 长度 / 静音会重建谱面，并从当前格续上
- 每个轨道 tab 右上角的圆点是单轨静音：只掐这一轨的发声，选中态不变，乐队页对应乐手会置灰

## 导出 MIDI

`--export-midi` 不开窗，直接渲染初始工程：

```bash
cargo run -- --export-midi /tmp/demo.mid
# 已写入 /tmp/demo.mid：4 轨 / 16 格 / 120 BPM / 2.00 秒
```

输出是 SMF format 1、480 division（一格 120 tick）。第 0 轨放轨名、`FF 51` tempo 和 `FF 58` 的 4/4 拍号；后面四条乐器轨各带 program change 与按 tick 排序的 note on/off，同 tick 先 off 后 on。鼓走通道 10、时长半格，其余整格。桌面端点设置抽屉里的「导出 MIDI」写到 `~/Downloads/elemental-scale.mid`，Web 端用 data URI 直接下载。

`src/midi.rs` 的 6 个单测卡住头块（format / division）、120 BPM 的 tempo 字节 `07 A1 20`、chunk 长度合计、音符数、第 4 格 note-on 的 VLQ 编码，以及空曲边界：

```bash
cargo test      # 6 passed
```

## 快速开始

```bash
./run.sh                        # 编译并启动
START_SCREEN=library ./run.sh   # 直接进作品库
START_SCREEN=studio ./run.sh    # 直接进写曲子
START_SCREEN=course ./run.sh    # 直接进学写歌
START_SCREEN=band ./run.sh      # 直接进乐队
START_ALL=1 ./run.sh            # 写曲子页默认四轨全景
START_SHEET=chords ./run.sh     # 进来就展开和弦抽屉
START_PLAY=1 ./run.sh           # 进来就按时序播放当前谱面
```

需要 Rust 1.97+。Linux 上 `libxdo` 缺失时，仓库里 `vendor/` 放了只用于链接的占位库，`run.sh` 自动带上；装了 `libxdo-dev` 的系统直接用 `cargo run` 也行。

## 技术栈

| 层次 | 选型 |
| --- | --- |
| 语言 | Rust 1.97+，`edition 2021` |
| 框架 | Dioxus 0.7（桌面走 `dioxus/desktop`，Web 走 `dioxus/web`） |
| 界面 | 全部写在 `src/main.rs`，CSS 与状态同文件；不依赖第三方 UI 套件 |
| 音频 | `src/audio.js` 注入 WebView：Web Audio 参数化合成 + 前瞻调度，零音频文件 |
| 导出 | `src/midi.rs` 手写 SMF format 1，不引第三方 MIDI 库 |
| 资源 | `assets/band/*.png` 编译期内嵌为 data URI，单二进制可跑 |
| 构建 | `dioxus-cli 0.7.0` 出 WASM；GitHub Actions 跑桌面与 Web 两条构建 |

## 目录

```
src/main.rs        全部 UI、状态、CSS；音频与 MIDI 通过 include_str! / mod 引入
src/audio.js       音色表 + 谱面解析 + Web Audio 前瞻调度 + 时钟回报
src/midi.rs        SMF format 1 渲染与 6 个单测
assets/band/       四位简笔画乐手（PNG，编译期内嵌为 data URI）
assets/covers/     作品库封面
vendor/            libxdo 链接占位库
docs/              五个主页面 + 四轨全景 + 和弦抽屉 + 音色，共 8 张截图
.github/workflows/ CI（桌面 + Web）、Release、Pages 部署
```

## 构建与发布

```bash
# 桌面（Linux）
cargo build --release
LD_LIBRARY_PATH=vendor ./target/release/elemental-scale

# Web / WASM
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version 0.7.0 --locked
dx build --web --release   # 产物在 target/dx/elemental-scale/release/web/public
```

注意：`dx` 重新构建时不会清理上一次的哈希产物，旧 wasm/js 会残留在 `public/assets` 里。打包前先删掉再构建：

```bash
rm -rf target/dx/elemental-scale/release/web/public
```

`dx` 把 `/./assets/...` 写死了两份：`index.html` 的 `<script>`，以及 assets 里 JS 中的 wasm 加载地址。发布到 GitHub Pages 项目站点时两处都要改成 `/elemental-scale/assets/...`，压缩包内则改成 `./assets/...`——只改 `index.html` 会出现 JS 加载成功、wasm 404 的白屏。下面三个 workflow 已经各自处理好了。

| Workflow | 触发 | 做什么 |
| --- | --- | --- |
| `ci.yml` | push 到 `main`、PR、手动 | 桌面 `cargo build --release` + Web `dx build --web` 双构建校验 |
| `release.yml` | 推 `v*` tag | 打出 `elemental-scale-linux-x86_64.tar.gz` 与 `elemental-scale-web.zip`，附到 Release |
| `pages.yml` | 推 `v*` tag、手动 | 构建 Web 并把资源路径改成 `/<repo>/assets/`，推到 `gh-pages` 分支 |

发一个新版本：

```bash
git tag -a v0.2.0 -m "v0.2.0" && git push origin v0.2.0
```

Android / iOS 需要各自 SDK 与 NDK，同一份代码可 `dx build --android` / `--ios`，CI 只覆盖桌面与 Web。

## 还没做的

- 24 种音色由 Web Audio 参数化合成，听感是简化版；本机缺 GStreamer 的自动音频输出，桌面端只能听到无声排练。
- 没有账号、存档、支付、真实课程内容。
- 图标仍是字形（♬、▤、✎），上生产要换 SVG 或图标字体。

## 边界与许可

本项目是独立实现：不含任何第三方代码、文案、音色、课程或图片素材；界面、角色与占位内容均在本仓库内实现。

本仓库的代码以 [MIT](LICENSE) 授权，可自由取用、修改、分发。第三方名称与素材权利归各自所有者；本项目不使用任何第三方品牌或角色名。改动前请先读 [贡献说明](CONTRIBUTING.md)。
