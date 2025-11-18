#!/bin/bash
# Build script for Kemosabe TTS

set -e

echo "🔧 Kemosabe TTS Build Script"
echo "   Council of Models Voice Architecture"
echo ""

# Check Rust
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust not found. Install from: https://rustup.rs/"
    exit 1
fi

echo "🦀 Rust version:"
rustc --version
cargo --version
echo ""

# Build Rust service
echo "📦 Building Rust service..."
cargo build --release --verbose

if [ $? -eq 0 ]; then
    echo "   ✅ Service binary built: target/release/kemosabe-tts"
else
    echo "   ❌ Build failed"
    exit 1
fi

# Build CLI
echo ""
echo "📦 Building CLI tool..."
cargo build --release --bin kemosabe-cli --verbose

if [ $? -eq 0 ]; then
    echo "   ✅ CLI binary built: target/release/kemosabe-cli"
else
    echo "   ❌ CLI build failed"
    exit 1
fi

# Check Python
echo ""
if command -v python3 &> /dev/null; then
    echo "🐍 Python version:"
    python3 --version
    echo ""

    echo "📦 Installing Python dependencies..."
    pip3 install -r python/requirements.txt

    if [ $? -eq 0 ]; then
        echo "   ✅ Python dependencies installed"
    else
        echo "   ⚠️  Python dependencies installation failed"
    fi
else
    echo "⚠️  Python not found (optional for full functionality)"
fi

# Summary
echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "✅ Build Complete!"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "📍 Binaries:"
echo "   Service: target/release/kemosabe-tts"
echo "   CLI: target/release/kemosabe-cli"
echo ""
echo "🚀 Next steps:"
echo "   1. Download voice models: ./models/download.sh"
echo "   2. Run standalone: cargo run --release"
echo "   3. Or install as service (Windows): ./installer/install.ps1"
echo ""
echo "🌳 Built with Good Mind. Built for Seven Generations."
echo ""
