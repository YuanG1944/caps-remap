# 1. 重新获取绝对路径 (确保指向 target/release/magic_caps)
# 这一步会自动计算正确的路径，不管你在哪里，只要 binary 存在
REAL_BIN_PATH="$(pwd)/target/release/magic_caps"

# 2. 重新生成 magic_caps.rb
cat <<EOF > magic_caps.rb
class MagicCaps < Formula
  desc "My Custom CapsLock Remapper"
  homepage "https://github.com/local/magic_caps"
  url "file:///dev/null"
  version "1.0.0"
  sha256 :no_check

  def install
    # 这里我们直接拷贝那个绝对路径的二进制文件
    # 并重命名为 magic_caps 安装到 brew 的 bin 目录
    system "cp", "${REAL_BIN_PATH}", "magic_caps"
    bin.install "magic_caps"
  end

  service do
    run [opt_bin/"magic_caps"]
    keep_alive true
    run_type :immediate
    log_path var/"log/magic_caps.log"
    error_log_path var/"log/magic_caps.err.log"
    process_type :background
  end
end
EOF