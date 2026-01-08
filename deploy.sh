#!/bin/bash

# ================= 配置区域 =================

AUTOMATOR_APP_NAME="MagicStarter"

INSTALL_DIR="$HOME/magic_caps_bin"
TARGET_BIN="$INSTALL_DIR/magic_caps"

# ===========================================

echo "🚀 开始一键部署..."

echo "🛑 正在停止旧服务..."
pkill -f magic_caps
pkill -f caps_remap
pkill -9 -f magic_caps 2>/dev/null

echo "🛠️  正在编译 Rust 代码 (Release)..."
cargo build --release

if [ $? -ne 0 ]; then
    echo "❌ 编译失败！请检查代码错误。"
    exit 1
fi

# --- 第三步：寻找编译好的文件 (智能检测) ---
if [ -f "target/release/magic_caps" ]; then
    SOURCE_BIN="target/release/magic_caps"
elif [ -f "target/release/caps_remap" ]; then
    SOURCE_BIN="target/release/caps_remap"
else
    echo "❌ 错误：在 target/release/ 下找不到可执行文件！"
    echo "请检查你的 Cargo.toml 里的 package name。"
    exit 1
fi

echo "✅ 找到编译产物: $SOURCE_BIN"

if [ ! -d "$INSTALL_DIR" ]; then
    echo "📂 创建安装文件夹: $INSTALL_DIR"
    mkdir -p "$INSTALL_DIR"
fi

echo "📦 复制文件到安装目录..."
cp "$SOURCE_BIN" "$TARGET_BIN"

echo "🔑 设置执行权限..."
chmod +x "$TARGET_BIN"

echo "🔏 刷新文件签名..."
codesign --force --deep --sign - "$TARGET_BIN"

if [ -f "$TARGET_BIN" ]; then
    echo "✅ 部署成功！文件位于: $TARGET_BIN"
    echo "🔄 重启 Automator 应用 ($AUTOMATOR_APP_NAME)..."
    open -a "$AUTOMATOR_APP_NAME"
else
    echo "❌ 严重错误：文件复制失败，请检查权限。"
    exit 1
fi
