#!/usr/bin/env bash
# 启动原型（Linux 桌面）。首次运行需要 Rust 1.97+。
set -e
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
# libxdo 占位库：仅用于链接，桌面端不会调用键盘模拟
RUSTFLAGS="-L native=$PWD/vendor" cargo build
LD_LIBRARY_PATH="$PWD/vendor" exec ./target/debug/bang-music-prototype "$@"
