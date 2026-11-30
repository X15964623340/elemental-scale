# 贡献说明

这是一个界面与交互的原型仓库，改动以「不引入原 App 的任何素材」为前提。欢迎提 Issue 和 PR，但请先看下面三条边界。

## 三条边界

1. 不提交原 App 的代码、文案、音色采样、课程内容与图片资源，也不要用化学元素以外的命名去指代原作品的角色和品牌。
2. 不新增需要账号、服务端或付费能力的功能，原型保持纯前端、可离线运行。
3. 界面改动请保持现有的暖中性视觉语言（米白底 `#F7F5EE`、陶土色 `#C15F3C`、无描边卡面），不要混入第三方 UI 套件。

## 本地环境

- Rust 1.97+（`rustup` 安装即可）
- Linux 桌面还需要 GTK / WebKitGTK；仓库里 `vendor/libxdo.so` 是仅用于链接的占位库，`run.sh` 会自动带上
- Web 构建：`rustup target add wasm32-unknown-unknown`，并安装 `cargo install dioxus-cli --version 0.7.0 --locked`

## 提交前自检

```bash
./run.sh                                   # 桌面能起来，且目标页面交互正常
cargo build --release --locked             # 桌面 Release 编译通过
dx build --web --release                   # WASM 构建通过
```

改了界面的话，顺手用 `START_SCREEN=... ./run.sh` 截一张图，附加到 PR 里。

## 提 PR

- 一个 PR 只做一件事：修 bug、加一个音色、改一处布局，别混在一起
- 标题用中文动宾短句，例如「修复：和弦抽屉在 32 小节下错位」
- 描述里写清楚「改了什么 / 为什么改 / 怎么验证的」，界面改动附截图
- CI 会跑桌面与 Web 两条构建，两条都绿再合

## 提 Issue

用仓库里的 Bug Report 模板，带上平台、版本、复现步骤和截图。功能建议直接写清楚「想让谁在什么场景下做什么」。
