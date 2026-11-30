> **在线跑**：https://x15964623340.github.io/elemental-scale/
> **下载**：https://github.com/X15964623340/elemental-scale/releases/tag/v0.1.0 （Linux 桌面包 / Web 静态站包）

# 元素音阶 · 像素原型

用 Rust（Dioxus 0.7）复刻 `io.nicestick.bangyinyue`（《棒！音乐》）的界面结构与核心交互。原 App 是**面向零基础用户的音乐创作工具 + 8 节乐理课**：4 个轨道（鼓 / 贝斯 / 和弦 / 旋律）、20+ 种由小动物演奏的音色，写完还能和乐队一起"演出"。这里复刻壳、交互与视觉语言，内容全部是占位数据，实体名一律用化学元素代替（不使用原作品牌与角色名）。

## 视觉

参考 Claude 官网的暖中性极简：米白纸感底、近黑正文、陶土色 `#C15F3C` 作唯一强调色。

- 底色 `#F7F5EE`，卡面纯白、圆角 12–16px，不用描边和投影，靠留白分层
- 标题用衬线（Noto Serif CJK），正文与控件用无衬线；全站统一常规字重
- 首页按「AI 首页」的语法重做：一句问候 → 一个输入框 → 几个建议 chip → 最近列表
- 内容仍是元素命名的四个声部，配色收敛成陶土 / 灰蓝 / 鼠尾草 / 赭石

## 六个页面

- **练习室**：Claude 式首页——问候、创作输入框、建议 chip、最近作品；底部仍是四个入口。
- **作品库**：自由创作列表，作品封面 + PLAY，另有「创建新项目」。
- **写曲子**：16 小节 × 4 轨道格子编辑器（氦 He 鼓 / 碳 C 贝斯 / 氧 O 和弦 / 氢 H 旋律）。单轨编辑与四轨全景可一键切换；和弦抽屉可把卡农 / 50 年代 / 伤感 / 终止式四条进行一键铺满和弦轨；设置抽屉可改小节数（16 / 32 / 64，会员 160）和 BPM；撤销 / 重做 / 节拍器照旧可用。
- **学写歌**：8 节课（H / He / Li / C / N / O / Fe / Ne 编号），已完成 / 进行中 / 未解锁三态，点开是课程摘要弹层。
- **乐队**：四位简笔画乐手 + 四条轨道缩略条 + 可拖动进度条 + 播放控制，对应原包「小动物乐队演奏」那一屏。

## 声音 · 24 种音色

全部由 Web Audio 现场合成，不打包任何音频文件。每条轨道可以单独换音色，点格子会用它当前音色即时试音。

| 声部 | 音色 |
| --- | --- |
| 氦 He 鼓（兔子 氦氦） | 小鼓、军鼓、木鱼、铃鼓、沙锤、大鼓 |
| 碳 C 贝斯（猴子 碳碳） | 低音提琴、合成贝斯、木贝斯、大管、电贝斯、拨弦贝斯 |
| 氧 O 和弦（小狗 氧氧） | 钢琴、风琴、竖琴、尤克里里、合成铺底、八音盒 |
| 氢 H 旋律（小猫 氢氢） | 长笛、口琴、小号、铃铛、口哨、电子 Lead |

音色参数（波形 / 噪声比例 / 滤波 / 倍频 / 衰减）写在 `AUDIO_JS` 的 `V` 表里，想加第 25 种音色只要补一行参数 + 一条 `VOICES` 元数据。

## 运行

```bash
./run.sh                        # 编译并启动
START_SCREEN=library ./run.sh   # 直接进作品库
START_SCREEN=studio ./run.sh    # 直接进写曲子
START_SCREEN=course ./run.sh    # 直接进学写歌
START_SCREEN=band ./run.sh      # 直接进乐队
START_ALL=1 ./run.sh            # 写曲子页默认四轨全景
START_SHEET=chords ./run.sh     # 进来就展开和弦抽屉
```

需要 Rust 1.97+（本机 1.100.1）。Linux 上 `libxdo` 缺失，仓库里 `vendor/` 放了只用于链接的占位库，`run.sh` 自动带上。

## 目录

```
src/main.rs        全部 UI、状态、CSS、音频注入（单文件）
assets/band/       四位简笔画乐手（PNG，编译期内嵌为 data URI）
vendor/            libxdo 链接占位库
docs/              五个页面 + 四轨全景 + 和弦抽屉截图
```

## 构建与发布

```bash
# 桌面（Linux）
cargo build --release
LD_LIBRARY_PATH=vendor ./target/release/bang-music-prototype

# Web / WASM
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version 0.7.0 --locked
dx build --web --release   # 产物在 target/dx/.../public
```

注意：`dx` 重新构建时不会清理上一次的哈希产物，旧 wasm/js 会残留在 `public/assets` 里。打包前先删掉再构建：

```bash
rm -rf target/dx/bang-music-prototype/release/web/public
```

`dx` 产出的 `index.html` 里是 `/./assets/...`。发布到 GitHub Pages 项目站点时要改成 `/elemental-scale/assets/...`，压缩包内则保持 `./assets/...` 相对路径。

GitHub Releases 里放桌面压缩包与 Web 静态站压缩包；Web 版解压后任意静态服务器即可托管。Android / iOS 需要各自 SDK 与 NDK，同一份代码可 `dx build --android` / `--ios`，本仓库的 CI 只覆盖桌面与 Web。

## 还没做的

- 24 种音色是 Web Audio 参数化合成的近似，原包的小动物音色是服务端下发的加密采样，听感无法等比还原。
- 没有账号、存档、支付、真实课程内容。
- 图标仍是字形（♬、▤、✎），上生产要换 SVG 或图标字体。

## 边界

只复刻结构与交互，不含原 App 的代码、文案、音色与课程内容；两个 APK 里 1.7GB 的 `bundle/resource` 是加密素材，密钥由服务端下发，无法复用。
