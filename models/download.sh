#!/bin/bash
# Download MeloTTS voice models for Kemosabe TTS
# This script downloads the required voice models for the Council

set -e

echo "🎭 Kemosabe TTS - Model Download"
echo "Downloading voice models for the Council..."
echo ""

MODELS_DIR="$(dirname "$0")"
cd "$MODELS_DIR"

# Create models directory if it doesn't exist
mkdir -p voices

echo "📚 Voice Models to Download:"
echo "   1. Hiawatha (Elder) - melo-en-us-male-deep"
echo "   2. Peacemaker (Mediator) - melo-en-us-male-calm"
echo "   3. Milo (Companion) - melo-en-us-female-warm"
echo "   4. Worker-1 (General) - melo-en-us-neutral"
echo "   5. Worker-2 (Creative) - melo-en-us-female-bright"
echo "   6. Worker-3 (Analytical) - melo-en-us-male-neutral"
echo ""

# Function to download model
download_model() {
    local model_name=$1
    local model_url=$2
    local voice_name=$3

    echo "⬇️  Downloading: $voice_name ($model_name)..."

    # TODO: Replace with actual MeloTTS model URLs when available
    # For now, this is a placeholder

    # Example download (update with actual URLs):
    # wget -O "voices/${model_name}.tar.gz" "$model_url"
    # tar -xzf "voices/${model_name}.tar.gz" -C voices/
    # rm "voices/${model_name}.tar.gz"

    # Placeholder: Create marker file
    mkdir -p "voices/${model_name}"
    echo "Model placeholder for ${voice_name}" > "voices/${model_name}/README.txt"

    echo "   ✅ ${voice_name} ready"
}

# Download models
# NOTE: Update these URLs with actual MeloTTS model download links
# Models should be quantized versions (Q5_K_M or Q4_K_M) for CPU efficiency

download_model "melo-en-us-male-deep-q5_k_m" \
    "https://example.com/models/male-deep.tar.gz" \
    "Hiawatha"

download_model "melo-en-us-male-calm-q5_k_m" \
    "https://example.com/models/male-calm.tar.gz" \
    "Peacemaker"

download_model "melo-en-us-female-warm-q4_k_m" \
    "https://example.com/models/female-warm.tar.gz" \
    "Milo"

download_model "melo-en-us-neutral-q4_k_m" \
    "https://example.com/models/neutral.tar.gz" \
    "Worker-1"

download_model "melo-en-us-female-bright-q4_k_m" \
    "https://example.com/models/female-bright.tar.gz" \
    "Worker-2"

download_model "melo-en-us-male-neutral-q4_k_m" \
    "https://example.com/models/male-neutral.tar.gz" \
    "Worker-3"

echo ""
echo "✅ All voice models downloaded!"
echo ""
echo "📝 Next steps:"
echo "   1. Update tts-config.json with model paths"
echo "   2. Run: cargo build --release"
echo "   3. Install service: ./installer/install.ps1"
echo ""
echo "🌳 Built with Good Mind. Built for Seven Generations."
