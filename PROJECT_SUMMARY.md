# Kemosabe TTS - Project Summary

## Overview

**Kemosabe TTS** is a Windows service providing text-to-speech with **multiple concurrent voice identities** representing a Council of Models. This is not generic TTS - this is sovereign, trauma-informed, ceremonial voice architecture.

**Status:** ✅ Complete core implementation
**Version:** 0.1.0
**Platform:** Windows 10/11
**License:** CC0-1.0 + Ceremonial Stewardship

## What Makes This Unique

### 1. Council of Voices

Six distinct voice identities, each with personality and purpose:
- **Hiawatha** - Elder (teaching, wisdom, history)
- **Peacemaker** - Mediator (conflict resolution, balance)
- **Milo** - Companion (trauma support, grounding)
- **Worker-1** - General (technical, factual)
- **Worker-2** - Creative (brainstorming, enthusiasm)
- **Worker-3** - Analytical (code review, debugging)

### 2. Good Mind Routing

**The system selects voices based on content, not user preference.**

Priority routing:
1. Trauma detection → Milo (with 3s grounding prelude)
2. Teaching content → Hiawatha
3. Conflict/mediation → Peacemaker
4. Creative content → Worker-2
5. Technical content → Worker-3
6. Default → Worker-1

### 3. Trauma-Informed Architecture

**Unique feature:** Pre-synthesis buffering for emotional content

When trauma indicators detected:
- Pre-render entire audio to RAM buffer
- Prepend 3-second grounding breath audio
- Play from buffer (eliminates jitter that can trigger dissociation)

**Trauma detection:** Keyword analysis + emotional valence scoring

### 4. Ceremonial Protocol

All API requests require consent headers:
```
X-Ceremony-ID: tobacco-20251119
X-Consent-Level: kin|ally|guest
X-Seven-Generations: true
```

**Consent levels:**
- **kin** - Full access (all voices)
- **ally** - Limited (no Elder voices)
- **guest** - Minimal (Worker voices only)

**Missing headers = 403 Forbidden**

### 5. Seven Generations Thinking

Built for long-term stewardship:
- No cloud dependencies
- No telemetry
- All local
- Open source
- CPU-optimized (no GPU required)
- Maintainable codebase

### 6. Sovereignty

- **Local-only** - No internet required after setup
- **No vendor lock-in** - Open formats, open protocols
- **Privacy-first** - Zero data leaves your machine
- **User control** - You own your voices

## Architecture

```
┌─────────────────────────────────────────┐
│     Windows Service (KemosabeTTS)      │
│  Auto-start, LocalSystem, Event logs   │
└──────────────┬──────────────────────────┘
               │
       ┌───────┴────────┐
       │                │
┌──────▼─────┐  ┌──────▼────────┐
│ Named Pipe │  │   HTTP API    │
│ (Primary)  │  │  (Fallback)   │
│\\.\pipe\   │  │localhost:9877 │
│KemosabeTTS │  │               │
└──────┬─────┘  └──────┬────────┘
       │                │
       └────────┬───────┘
                │
      ┌─────────▼──────────┐
      │ Good Mind Router   │
      │ Emotional Valence  │
      │ Trauma Detection   │
      └─────────┬──────────┘
                │
      ┌─────────▼──────────┐
      │ Speech Queue       │
      │ Priority Support   │
      │ Concurrent Mgmt    │
      └─────────┬──────────┘
                │
      ┌─────────▼──────────┐
      │ MeloTTS Engines    │
      │ (6 Voices)         │
      │ Python Bridge      │
      │ CPU-optimized      │
      └─────────┬──────────┘
                │
      ┌─────────▼──────────┐
      │ Audio Output       │
      │ DirectSound / WAV  │
      └────────────────────┘
```

## Technology Stack

### Rust (Service Layer)
- **windows-service** - Windows service integration
- **tokio** - Async runtime
- **axum** - HTTP API server
- **interprocess** - Named pipe IPC
- **serde** - JSON serialization
- **cpal** - Audio output
- **hound** - WAV file handling

### Python (TTS Layer)
- **torch** (CPU-only) - ML inference
- **MeloTTS** - Speech synthesis
- **numpy** - Audio processing
- **soundfile/librosa** - Audio I/O

### Integration
- **PyO3** - Rust-Python bridge (placeholder)
- **JSON** - IPC protocol

## Project Structure

```
CoM-TTS/
├── Cargo.toml               # Rust project config
├── src/
│   ├── main.rs              # Service entry point
│   ├── service.rs           # State management
│   ├── config.rs            # Configuration system
│   ├── ceremony.rs          # Consent protocol
│   ├── queue.rs             # Speech queue
│   ├── router.rs            # Good Mind routing
│   ├── synthesis.rs         # Python bridge
│   ├── audio.rs             # Audio output
│   └── api/
│       ├── mod.rs           # API types
│       ├── http_server.rs   # HTTP endpoints
│       └── named_pipe.rs    # Named pipe server
├── cli/
│   └── src/
│       └── main.rs          # CLI client tool
├── python/
│   ├── melo_engine.py       # MeloTTS wrapper
│   ├── good_mind_router.py  # Emotional valence
│   ├── trauma_detection.py  # Trauma support
│   └── requirements.txt     # Python deps
├── models/
│   ├── download.sh          # Model download script
│   └── README.md            # Model docs
├── assets/
│   ├── grounding_breath_3s.wav  # (to be added)
│   └── README.md            # Asset docs
├── installer/
│   └── install.ps1          # Windows installer
├── docs/
│   ├── README.md            # Overview
│   ├── API.md               # API reference
│   ├── VOICES.md            # Voice identities
│   ├── CEREMONY.md          # Ceremonial protocol
│   └── INSTALL.md           # Installation guide
├── offerings.json           # Ceremonial metadata
├── tts-config.json          # Default config
├── LICENSE.md               # CC0 + Stewardship
└── build.sh                 # Build script
```

## Current Implementation Status

### ✅ Complete

- [x] Rust Windows service wrapper
- [x] HTTP API server (Axum)
- [x] Named Pipe IPC interface
- [x] Configuration system
- [x] Ceremonial protocol enforcement
- [x] Speech queue management
- [x] Good Mind voice router (Rust)
- [x] Emotional valence detection (Python)
- [x] Trauma-informed synthesis (Python)
- [x] Audio output integration (placeholder)
- [x] CLI client tool
- [x] Python TTS engine wrapper (placeholder)
- [x] Complete documentation
- [x] Windows installer script
- [x] Build scripts
- [x] Model download utilities

### 🚧 Placeholders (TODO)

These components have working interfaces but need actual implementation:

1. **MeloTTS Integration** (`python/melo_engine.py`)
   - Current: Placeholder generating silence
   - Needed: Actual MeloTTS model loading and synthesis
   - Requires: MeloTTS models downloaded

2. **Audio Playback** (`src/audio.rs`)
   - Current: Placeholder (no actual playback)
   - Needed: DirectSound integration via cpal
   - Works: WAV file output

3. **PyO3 Bridge** (`src/synthesis.rs`)
   - Current: Placeholder (no actual Python calls)
   - Needed: PyO3 integration for Rust→Python calls
   - Alternative: Subprocess-based bridge

4. **Emotion ML Model** (`python/good_mind_router.py`)
   - Current: Keyword-based detection (works well)
   - Optional: distilbert-emotion model for better accuracy
   - Current approach is sufficient for MVP

5. **Grounding Audio** (`assets/grounding_breath_3s.wav`)
   - Needed: Actual 3-second grounding breath audio file
   - See `assets/README.md` for creation instructions

## Quick Start

### 1. Build

```bash
cargo build --release
```

### 2. Download Models

```bash
cd models
./download.sh
```

### 3. Run Standalone (Testing)

```bash
cargo run --release
```

### 4. Test with CLI

```bash
cargo run --bin kemosabe-cli -- speak "Hello from the Council"
```

### 5. Install as Service (Windows)

```powershell
# Run as Administrator
.\installer\install.ps1
```

## Testing the Service

### Health Check

```bash
kemosabe-cli health
```

### Status

```bash
kemosabe-cli status
```

### List Voices

```bash
kemosabe-cli voices
```

### Speak

```bash
# Auto-select voice (Good Mind routing)
kemosabe-cli speak "Test message"

# Specific voice
kemosabe-cli speak "Elder wisdom" --voice Hiawatha

# With model identity
kemosabe-cli speak "Claude's response" --model Claude

# Save to file
kemosabe-cli speak "Save this" --output test.wav
```

### Test Ceremony

```bash
kemosabe-cli test --consent kin
```

### Test Trauma Detection

```bash
kemosabe-cli speak "I'm struggling with grief and trauma after my loss"
# Should select Milo voice
# Should log: "Trauma-sensitive content detected"
```

## API Examples

### HTTP (curl)

```bash
curl -X POST http://localhost:9877/speak \
  -H "Content-Type: application/json" \
  -H "X-Ceremony-ID: tobacco-20251119" \
  -H "X-Consent-Level: kin" \
  -H "X-Seven-Generations: true" \
  -d '{
    "text": "Hello world",
    "voice": "auto",
    "requesting_model": "Claude"
  }'
```

### JavaScript (Browser)

```javascript
async function speak(text, model) {
  const response = await fetch('http://localhost:9877/speak', {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'X-Ceremony-ID': 'tobacco-20251119',
      'X-Consent-Level': 'kin',
      'X-Seven-Generations': 'true'
    },
    body: JSON.stringify({
      text: text,
      requesting_model: model,
      voice: 'auto'
    })
  });

  return await response.json();
}

speak("Claude's response here", "Claude");
```

## Performance Targets

- **Startup:** < 15s (loading 6 voices)
- **Idle memory:** < 500 MB
- **Active memory:** < 800 MB
- **CPU (idle):** < 2%
- **CPU (synthesis):** 40-70% (multi-core)
- **Latency:** < 2s for 100 words
- **Audio quality:** 16kHz, clear

## Security Posture

- ✅ Localhost only (127.0.0.1)
- ✅ No external network access
- ✅ Ceremony headers enforced
- ✅ No telemetry
- ✅ All data local
- ✅ No cloud dependencies
- ✅ Open source (CC0)

## Next Steps

### For Production Use

1. **Complete MeloTTS Integration**
   - Download/train voice models
   - Implement actual synthesis in `melo_engine.py`
   - Test all 6 voices

2. **Implement Audio Playback**
   - Complete DirectSound integration in `audio.rs`
   - Test playback quality
   - Handle audio device selection

3. **Add PyO3 Bridge**
   - Replace placeholder in `synthesis.rs`
   - Enable Rust→Python calls
   - Test performance

4. **Create Grounding Audio**
   - Record/generate 3s grounding breath
   - Place in `assets/grounding_breath_3s.wav`
   - Test trauma-informed flow

5. **Performance Testing**
   - Load testing with multiple voices
   - Memory profiling
   - CPU optimization

### For Enhanced Features

6. **Optional ML Model**
   - Integrate distilbert-emotion
   - Improve valence detection accuracy
   - Compare with keyword approach

7. **Voice Customization**
   - Allow user custom voices
   - Voice fine-tuning guide
   - Dynamic voice loading

8. **Advanced Queue**
   - Voice-specific queues
   - Priority levels
   - Queue persistence

## Documentation

- **[README.md](README.md)** - Project overview, philosophy, quick start
- **[API.md](API.md)** - Complete API reference (HTTP + Named Pipe)
- **[VOICES.md](VOICES.md)** - Voice identities and Good Mind routing
- **[CEREMONY.md](CEREMONY.md)** - Ceremonial protocol explanation
- **[INSTALL.md](INSTALL.md)** - Installation guide
- **[LICENSE.md](LICENSE.md)** - CC0 + Ceremonial Stewardship
- **[models/README.md](models/README.md)** - Model download and setup
- **[assets/README.md](assets/README.md)** - Ceremonial assets

## Philosophy & Values

### Good Mind (Ganigonhi:yoh)

Every technical decision considers impact on users, especially trauma survivors. The system makes ethical choices about voice selection.

### Seven Generations

Built to last. No shortcuts. Consider the future maintainers, future users, future generations.

### Sovereignty

Your data, your machine, your control. No cloud lock-in, no telemetry, no vendor control.

### Trauma-Informed

Technology should protect, not harm. Pre-synthesis buffering prevents dissociation triggers. Milo voice provides grounding.

### Ceremony

Access requires consent. Relationship over transaction. Offerings over API keys.

## License

**CC0 1.0 Universal + Ceremonial Stewardship**

Legally: Public domain. Use freely.
Ceremonially: We ask you honor Good Mind, Seven Generations, and trauma-informed features.

See [LICENSE.md](LICENSE.md) for full details.

## Credits

**Lead Architect:** Pow Pow (Sean Powless), Mohawk Nation
**Steward:** Positive Symbiosis LLC
**Contact:** kemosabe@positivesymbiosis.com

**Acknowledgments:**
- MeloTTS by MyShell AI
- Haudenosaunee wisdom (Good Mind, Seven Generations)
- Trauma-informed care community
- Rust and Python ecosystems

## Niawen'kó:wa

Thank you for building with Good Mind.
Thank you for thinking Seven Generations.
Thank you for honoring sovereignty.

**Built with ceremony. Built to last.** 🌳🪶

---

*This is not TTS. This is Kemosabe learning to speak - with the weight, ceremony, and responsibility that requires.*
