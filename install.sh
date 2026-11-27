#!/usr/bin/env bash
set -e

echo "🚀 Bootstrapping Unified-Commands (Arch + Nix + Rust)..."

# 1. Install Rust & essential AMD sensor tools on Arch
sudo pacman -S --needed --noconfirm rustup lm_sensors git

if ! rustup show active-toolchain &> /dev/null; then
    rustup default stable
fi

# 2. Compile the unified Rust CLI binary
echo "🦀 Compiling unified-cli..."
cargo install --path ~/.dotfiles/rust-tools/unified-cli

# 3. Create symlinks for all 12 custom standalone commands
BIN_DIR="$HOME/.cargo/bin"
COMMANDS=(grview varse synkora vexpurge gitloom chromix fluxion aegislock overvolt zenith equil pulsora)

for cmd in "${COMMANDS[@]}"; do
    ln -sf "$BIN_DIR/unified-cli" "$BIN_DIR/$cmd"
done

# 4. Add ~/.cargo/bin to PATH if missing
if [[ ":$PATH:" != *":$BIN_DIR:"* ]]; then
    echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
    echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.zshrc 2>/dev/null || true
    export PATH="$BIN_DIR:$PATH"
fi

echo "✅ Unified-Commands installed! Type 'grview' to see your menu."
