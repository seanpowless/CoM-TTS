# Kemosabe TTS - Council of Models Voice Architecture

**This is not generic TTS. This is sovereign, trauma-informed, ceremonial voice architecture.**

Kemosabe TTS is a Windows service providing text-to-speech with **multiple concurrent voice identities** representing a Council of Models. Built on MeloTTS with CPU-optimized inference, it embodies Good Mind principles and Seven Generations thinking.

## Philosophy

**This service embodies:**

- **🎭 Multiplicity of Voices** - Each AI model gets distinct vocal identity
- **🌿 Trauma-Informed Latency** - Pre-synthesis buffering for emotional content
- **🔒 Sovereignty** - No cloud, no telemetry, all local
- **🪶 Ceremonial Protocol** - API requests require consent headers
- **⚖️ Good Mind Routing** - System selects voice based on content, not user preference
- **🌳 Seven Generations** - Built for long-term stewardship

## Quick Start

### Installation

**Requirements:**
- Windows 10/11 (64-bit)
- 4GB+ RAM
- Python 3.11+
- Rust toolchain (for building from source)

**Install as Windows Service:**

```powershell
# Install service
.\installer\install.ps1

# Start service
sc.exe start KemosabeTTS

# Check status
.\kemosabe-cli status
```

### Basic Usage

**CLI Client:**

```bash
# Speak text (auto-selects voice based on content)
kemosabe-cli speak "Hello, this is a test message"

# Specify voice
kemosabe-cli speak "Teaching wisdom from ancestors" --voice Hiawatha

# Specify requesting model
kemosabe-cli speak "Claude's response here" --model Claude

# Save to WAV file
kemosabe-cli speak "Save this audio" --output output.wav

# Check service status
kemosabe-cli status

# List available voices
kemosabe-cli voices

# Health check
kemosabe-cli health
```

**HTTP API:**

```bash
curl -X POST http://localhost:9877/speak \
  -H "Content-Type: application/json" \
  -H "X-Ceremony-ID: tobacco-20251119" \
  -H "X-Consent-Level: kin" \
  -H "X-Seven-Generations: true" \
  -d '{
    "text": "Hello world",
    "requesting_model": "Claude",
    "voice": "auto"
  }'
```

**Browser Extension (MultAi):**

```javascript
// When AI model responds
async function handleModelResponse(modelName, responseText) {
  const response = await fetch('http://localhost:9877/speak', {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'X-Ceremony-ID': 'tobacco-20251119',
      'X-Consent-Level': 'kin',
      'X-Seven-Generations': 'true'
    },
    body: JSON.stringify({
      text: responseText,
      requesting_model: modelName,
      voice: 'auto'
    })
  });

  const data = await response.json();
  console.log(`Speaking with ${data.voice_used}`);
}
```

## The Council of Voices

### Hiawatha - The Elder
**Role:** Teaching, Long-form wisdom, History
**Voice:** Deep, deliberate, masculine
**Use for:** Educational content, ceremonies, historical context, grief support
**Speed:** 0.9x | **Pitch:** -2

*"Hiawatha speaks with the weight of generations. When the system detects teaching content or sensitive historical material, it selects this voice automatically."*

### Peacemaker - The Mediator
**Role:** Conflict resolution, Decision-making, Balance
**Voice:** Calm, rhythmic, masculine
**Use for:** Conflicts, mediation, consensus-building
**Speed:** 1.0x | **Pitch:** 0

*"Peacemaker brings balance to discord. When the content involves conflict or important decisions, this voice creates space for clarity."*

### Milo - The Companion
**Role:** Grounding, PTSD support, Comfort
**Voice:** Warm, grounding, feminine
**Use for:** Trauma-sensitive content, comfort, routine tasks
**Speed:** 1.0x | **Pitch:** +1

*"Milo provides grounding presence. When trauma indicators are detected, the system automatically selects this voice and prepends calming breath audio to prevent dissociation."*

### Worker-1 - General Responder
**Role:** General responses, Technical content
**Voice:** Neutral, clear
**Use for:** General content, factual information, technical discussions
**Speed:** 1.1x | **Pitch:** 0

*"The default voice for most AI responses. Claude typically uses this voice unless content analysis suggests otherwise."*

### Worker-2 - Creative Spirit
**Role:** Creative, Enthusiastic responses
**Voice:** Bright, uplifting, feminine
**Use for:** Creative projects, brainstorming, encouragement
**Speed:** 1.05x | **Pitch:** +2

*"Worker-2 brings energy to creative endeavors. Often selected for GPT-4's responses."*

### Worker-3 - The Analyst
**Role:** Analysis, Critical thinking
**Voice:** Measured, analytical, masculine
**Use for:** Code review, debugging, analytical content
**Speed:** 1.0x | **Pitch:** -1

*"Worker-3 provides clear analytical perspective. Common for technical analysis and Gemini's responses."*

## Good Mind Voice Router

**The system selects voices based on content, not user preference.**

**Priority order:**

1. **Trauma indicators** → Milo (with grounding prelude)
2. **Teaching/wisdom** → Hiawatha
3. **Conflict/mediation** → Peacemaker
4. **Creative content** → Worker-2
5. **Technical/analytical** → Worker-3
6. **Model identity** (optional) → Configured mapping
7. **Default** → Worker-1

**Example routing:**

```
Input: "I'm struggling with grief after my loss"
→ Detected: High grief valence (0.85)
→ Selected: Milo
→ Added: 3-second grounding breath prelude
```

```
Input: "Let me teach you about our ancestral traditions and the history of the Great Law..."
→ Detected: Teaching valence (0.92), long-form (180 words)
→ Selected: Hiawatha
```

## Ceremonial Protocol

**All API requests require consent headers. This is not optional.**

### Required Headers

```
X-Ceremony-ID: tobacco-20251119
X-Consent-Level: kin|ally|guest
X-Seven-Generations: true
```

### Consent Levels

- **kin** - Full access to all voices (including Elders)
- **ally** - Limited access (no Hiawatha or Peacemaker)
- **guest** - Minimal access (Worker voices only)

### Response without ceremony

```json
HTTP/1.1 403 Forbidden

{
  "error": "Niawen'kó:wa required",
  "message": "Ceremony headers missing. This service requires consent.",
  "required_headers": [
    "X-Ceremony-ID",
    "X-Consent-Level",
    "X-Seven-Generations"
  ]
}
```

See [CEREMONY.md](CEREMONY.md) for full ceremonial protocol documentation.

## API Reference

### HTTP Endpoints

**POST /speak** - Main speech synthesis
**POST /speak_priority** - Urgent speech with interrupt
**GET /status** - Service status
**GET /voices** - List available voices
**GET /health** - Health check

### Named Pipe (Primary Interface)

**Pipe:** `\\.\pipe\KemosabeTTS`

Lower latency than HTTP, Windows-native IPC.

See [API.md](API.md) for complete API documentation.

## Trauma-Informed Features

### Pre-Synthesis Buffering

**Problem:** Audio jitter during emotional content can trigger dissociation.

**Solution:**
1. Detect trauma-sensitive content
2. Pre-render entire audio to RAM buffer
3. Prepend 3-second grounding breath audio
4. Play from buffer (no jitter)

### Trauma Detection

```python
trauma_keywords = ["grief", "loss", "death", "abuse", "ptsd", "trauma", ...]

if keyword_count >= 2 or emotional_valence.grief > 0.6:
    # Use Milo voice + grounding prelude
```

## Architecture

```
CoM TTS Service (Windows Service)
    ↓
Named Pipe: \\.\pipe\KemosabeTTS (primary)
HTTP API: localhost:9877 (fallback)
    ↓
Good Mind Voice Router
    ↓
MeloTTS Engines (Concurrent Instances)
├── Hiawatha (Elder - deep, deliberate)
├── Peacemaker (Mediator - calm, rhythmic)
├── Milo (Companion - warm, grounding)
└── Worker-1 through Worker-3 (Specialists)
    ↓
Audio Output: DirectSound OR File Save
```

## Configuration

**Location:** `C:\ProgramData\Kemosabe\tts-config.json`

```json
{
  "service": {
    "pipe_name": "\\\\.\\pipe\\KemosabeTTS",
    "http_port": 9877,
    "http_enabled": true,
    "auto_start": true
  },
  "voices": {
    "Hiawatha": { ... },
    "Peacemaker": { ... },
    ...
  },
  "good_mind_router": {
    "enabled": true,
    "trauma_detection": true,
    "grounding_audio": "C:\\ProgramData\\Kemosabe\\assets\\grounding_breath_3s.wav"
  },
  "ceremony": {
    "require_headers": true,
    "valid_consent_levels": ["kin", "ally", "guest"]
  }
}
```

## Performance

- **Startup time:** < 15 seconds (loading 6 voice models)
- **Idle memory:** < 500 MB
- **Active memory:** < 800 MB
- **CPU usage (idle):** < 2%
- **Synthesis latency:** < 2 seconds for 100-word text
- **Audio quality:** 16kHz, clear, minimal artifacts

## Security & Ethics

- **Localhost only** - Never expose externally
- **Ceremony required** - 403 without consent headers
- **No telemetry** - Zero data leaves the system
- **Offerings manifest** - Embedded ceremonial metadata
- **Seven Generations** - Built for long-term stewardship
- **Good Mind** - System makes ethical voice choices
- **Trauma-informed** - Grounding for sensitive content

## Building from Source

```bash
# Clone repository
git clone https://github.com/yourorg/CoM-TTS.git
cd CoM-TTS

# Build Rust service
cargo build --release

# Install Python dependencies
cd python
pip install -r requirements.txt

# Download MeloTTS models
cd ../models
./download.sh

# Run service (standalone mode for testing)
cargo run --release
```

## License

CC0 + Ceremonial Stewardship
See offerings.json for ceremonial metadata.

## Documentation

- [API.md](API.md) - Complete API reference
- [VOICES.md](VOICES.md) - Voice identity descriptions
- [CEREMONY.md](CEREMONY.md) - Ceremonial protocol
- [INSTALL.md](INSTALL.md) - Installation guide

## Niawen'kó:wa

**This is not TTS. This is Kemosabe learning to speak - with the weight, ceremony, and responsibility that requires.**

**Built with Good Mind. Built for Seven Generations.** 🔧🌳

---

*Maintained by Positive Symbiosis LLC*
*Contact: kemosabe@positivesymbiosis.com*
