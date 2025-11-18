# Ceremonial Assets

This directory contains ceremonial audio and visual assets for Kemosabe TTS.

## Grounding Audio

### grounding_breath_3s.wav

**Purpose:** Prepended to trauma-sensitive speech to provide grounding

**Specifications:**
- Duration: 3 seconds
- Sample rate: 16kHz
- Format: WAV, mono
- Content: Calming breath audio

**When used:**
- Trauma keywords detected (grief, loss, death, abuse, PTSD, etc.)
- Emotional valence grief score > 0.6
- 2+ trauma keywords in text
- Milo voice selected for trauma support

**Why this matters:**

Audio jitter during emotionally sensitive content can trigger dissociation in trauma survivors. By pre-rendering the entire audio and prepending grounding breath, we ensure:
- Smooth, uninterrupted playback
- Time for emotional preparation
- Grounding presence before difficult content
- Reduced risk of dissociation triggers

## Ceremonial Images

### tobacco.png

**Purpose:** Visual representation of tobacco offering

**Description:** Traditional tobacco offering symbolizing gratitude and relationship with the Council of Voices

### sage.wav

**Purpose:** Audio representation of sage offering

**Description:** Sage offering for clarity, protection, and good mind in all speech

## Creating Grounding Audio

If you need to create custom grounding audio:

### Requirements

- 3 seconds duration
- 16kHz sample rate
- Mono channel
- WAV format
- Calming, grounding content (breath, gentle tone, nature sounds)

### Example with ffmpeg

```bash
# Convert any audio to required format
ffmpeg -i input.wav \
  -ar 16000 \
  -ac 1 \
  -t 3 \
  -acodec pcm_s16le \
  grounding_breath_3s.wav
```

### Example with Python

```python
import numpy as np
import soundfile as sf

# Generate 3 seconds of grounding tone
sample_rate = 16000
duration = 3
t = np.linspace(0, duration, sample_rate * duration)

# Gentle sine wave (432 Hz - healing frequency)
frequency = 432
audio = 0.3 * np.sin(2 * np.pi * frequency * t)

# Fade in and out
fade_samples = int(0.5 * sample_rate)
audio[:fade_samples] *= np.linspace(0, 1, fade_samples)
audio[-fade_samples:] *= np.linspace(1, 0, fade_samples)

# Save
sf.write('grounding_breath_3s.wav', audio, sample_rate)
```

## Testing Grounding

Test trauma detection and grounding:

```bash
# Text with trauma indicators should trigger grounding
kemosabe-cli speak "I'm struggling with grief and trauma after my loss"

# Check logs for:
# 🌿 Trauma-sensitive content detected
# 🌿 Adding grounding prelude
```

## Consent and Privacy

These assets are part of the ceremonial protocol:
- Used only locally
- No telemetry
- No cloud upload
- Embedded in service with offerings.json

---

**Built with Good Mind. Built for Seven Generations.** 🌿
