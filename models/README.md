# Voice Models Directory

This directory contains the MeloTTS voice models for the Council of Voices.

## Downloading Models

### Automated Download

```bash
./download.sh
```

### Manual Download

If you need to download models manually:

1. Visit the MeloTTS model repository: https://github.com/myshell-ai/MeloTTS
2. Download the following models (quantized versions preferred):
   - `melo-en-us-male-deep-q5_k_m` - Hiawatha (Elder voice)
   - `melo-en-us-male-calm-q5_k_m` - Peacemaker (Mediator voice)
   - `melo-en-us-female-warm-q4_k_m` - Milo (Companion voice)
   - `melo-en-us-neutral-q4_k_m` - Worker-1 (General voice)
   - `melo-en-us-female-bright-q4_k_m` - Worker-2 (Creative voice)
   - `melo-en-us-male-neutral-q4_k_m` - Worker-3 (Analytical voice)

3. Extract to `models/voices/` directory

## Model Requirements

- **Format:** MeloTTS-compatible
- **Quantization:** Q5_K_M or Q4_K_M for CPU efficiency
- **Language:** English (US)
- **Sample Rate:** 16kHz
- **Size:** ~50-200MB per model (quantized)

## CPU Optimization

All models are configured for CPU-only inference:

- PyTorch CPU version
- Quantized weights (Q5_K_M or Q4_K_M)
- Optimized for multi-core processing
- No GPU required

## Directory Structure

```
models/
├── download.sh           # Automated download script
├── README.md            # This file
└── voices/              # Voice model files
    ├── melo-en-us-male-deep-q5_k_m/
    ├── melo-en-us-male-calm-q5_k_m/
    ├── melo-en-us-female-warm-q4_k_m/
    ├── melo-en-us-neutral-q4_k_m/
    ├── melo-en-us-female-bright-q4_k_m/
    └── melo-en-us-male-neutral-q4_k_m/
```

## Configuration

After downloading models, update `tts-config.json`:

```json
{
  "voices": {
    "Hiawatha": {
      "model": "models/voices/melo-en-us-male-deep-q5_k_m",
      "speed": 0.9,
      "pitch": -2
    }
  }
}
```

## Verification

Test that models are working:

```bash
# Build and run service
cargo run --release

# Test with CLI
kemosabe-cli speak "Test message" --voice Hiawatha
```

## Troubleshooting

### Models not found

- Ensure models are extracted to correct directory
- Check file permissions
- Verify config paths match actual file locations

### Slow synthesis

- Ensure using quantized models (Q5_K_M or Q4_K_M)
- Check CPU usage (should use multiple cores)
- Verify PyTorch CPU optimizations enabled

### Poor audio quality

- Check model is not corrupted
- Verify sample rate (should be 16kHz)
- Test with different voices

## Custom Models

To add custom MeloTTS models:

1. Train or obtain compatible MeloTTS model
2. Place in `models/voices/<model-name>/`
3. Add to `tts-config.json`
4. Restart service

---

**Built with Good Mind. Built for Seven Generations.** 🌳
