# Kemosabe TTS API Reference

Complete API documentation for HTTP and Named Pipe interfaces.

## HTTP API

**Base URL:** `http://localhost:9877`

### Authentication

All requests require ceremonial headers:

```
X-Ceremony-ID: tobacco-20251119
X-Consent-Level: kin|ally|guest
X-Seven-Generations: true
```

## Endpoints

### POST /speak

Main speech synthesis endpoint.

**Request:**

```json
{
  "text": "Text to speak",
  "requesting_model": "Claude",
  "voice": "auto",
  "priority": "normal",
  "output_file": null
}
```

**Headers:**
```
Content-Type: application/json
X-Ceremony-ID: tobacco-20251119
X-Consent-Level: kin
X-Seven-Generations: true
```

**Response (200 OK):**

```json
{
  "status": "success",
  "voice_used": "Worker-1",
  "duration_ms": 1500,
  "session_id": "uuid-here",
  "audio_file": null
}
```

**Error Response (403 Forbidden):**

```json
{
  "error": "Niawen'kó:wa required",
  "message": "Ceremony headers missing",
  "required_headers": [
    "X-Ceremony-ID",
    "X-Consent-Level",
    "X-Seven-Generations"
  ]
}
```

**Parameters:**

- `text` (required) - Text to synthesize
- `requesting_model` (optional) - Name of requesting AI model
- `voice` (optional, default: "auto") - Voice to use or "auto" for Good Mind routing
- `priority` (optional, default: "normal") - "normal" or "urgent"
- `output_file` (optional) - Path to save WAV file

### POST /speak_priority

Urgent speech with interrupt capability.

**Request:**

```json
{
  "text": "URGENT: System alert",
  "interrupt": true,
  "voice": "Peacemaker"
}
```

Same response format as `/speak`.

This endpoint:
- Interrupts currently playing speech
- Plays urgent message immediately
- Queues interrupted speech for later

### GET /status

Service status and queue information.

**Response:**

```json
{
  "service_status": "ready",
  "voices_loaded": ["Hiawatha", "Peacemaker", "Milo", "Worker-1", "Worker-2", "Worker-3"],
  "currently_speaking": "Claude",
  "voice_in_use": "Worker-1",
  "speech_progress": 0.45,
  "queue": [
    {
      "model": "GPT-4",
      "voice": "Worker-2"
    }
  ],
  "uptime_seconds": 3600
}
```

**Fields:**

- `service_status` - "ready", "busy", "error"
- `voices_loaded` - Array of loaded voice names
- `currently_speaking` - Model name currently speaking (null if idle)
- `voice_in_use` - Voice currently in use (null if idle)
- `speech_progress` - Progress 0.0-1.0 (0 if idle)
- `queue` - Array of queued speech requests
- `uptime_seconds` - Service uptime in seconds

### GET /voices

List available voices and their configurations.

**Response:**

```json
{
  "voices": {
    "Hiawatha": {
      "role": "Elder",
      "loaded": true,
      "model": "melo-en-us-male-deep-q5_k_m"
    },
    "Peacemaker": {
      "role": "Mediator",
      "loaded": true,
      "model": "melo-en-us-male-calm-q5_k_m"
    },
    "Milo": {
      "role": "Companion",
      "loaded": true,
      "model": "melo-en-us-female-warm-q4_k_m"
    },
    "Worker-1": {
      "role": "General",
      "loaded": true,
      "model": "melo-en-us-neutral-q4_k_m"
    },
    "Worker-2": {
      "role": "Creative",
      "loaded": true,
      "model": "melo-en-us-female-bright-q4_k_m"
    },
    "Worker-3": {
      "role": "Analytical",
      "loaded": true,
      "model": "melo-en-us-male-neutral-q4_k_m"
    }
  }
}
```

### GET /health

Health check endpoint.

**Response:**

```json
{
  "healthy": true,
  "all_voices_loaded": true
}
```

## Named Pipe Interface

**Pipe Name:** `\\.\pipe\KemosabeTTS`

Lower latency than HTTP. Windows-native IPC.

### Message Protocol

**Request:**

```json
{
  "command": "speak",
  "text": "Hello world",
  "voice": "auto",
  "requesting_model": "Claude",
  "ceremony_id": "tobacco-20251119",
  "consent_level": "kin",
  "seven_generations": true,
  "callback_pipe": null
}
```

**Response:**

```json
{
  "status": "success",
  "voice_used": "Milo",
  "duration_ms": 2340,
  "session_id": "uuid-here",
  "audio_file": null
}
```

### Rust Client Example

```rust
use interprocess::local_socket::LocalSocketStream;
use std::io::{Read, Write};

fn send_to_tts(text: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut conn = LocalSocketStream::connect("\\\\.\\pipe\\KemosabeTTS")?;

    let message = serde_json::json!({
        "command": "speak",
        "text": text,
        "voice": "auto",
        "requesting_model": "MyApp",
        "ceremony_id": "tobacco-20251119",
        "consent_level": "kin",
        "seven_generations": true
    });

    conn.write_all(message.to_string().as_bytes())?;

    let mut response = String::new();
    conn.read_to_string(&mut response)?;

    println!("Response: {}", response);
    Ok(())
}
```

### Python Client Example

```python
import win32pipe
import win32file
import json

def speak_via_pipe(text, voice="auto"):
    pipe = win32file.CreateFile(
        r'\\.\pipe\KemosabeTTS',
        win32file.GENERIC_READ | win32file.GENERIC_WRITE,
        0,
        None,
        win32file.OPEN_EXISTING,
        0,
        None
    )

    message = json.dumps({
        "command": "speak",
        "text": text,
        "voice": voice,
        "ceremony_id": "tobacco-20251119",
        "consent_level": "kin",
        "seven_generations": True
    })

    win32file.WriteFile(pipe, message.encode())

    result = win32file.ReadFile(pipe, 4096)
    response = json.loads(result[1].decode())

    win32file.CloseHandle(pipe)

    return response
```

### JavaScript/Node.js Client Example

```javascript
const net = require('net');

function speak(text, voice = 'auto') {
  return new Promise((resolve, reject) => {
    const client = net.connect('\\\\.\\pipe\\KemosabeTTS', () => {
      const message = JSON.stringify({
        command: 'speak',
        text: text,
        voice: voice,
        ceremony_id: 'tobacco-20251119',
        consent_level: 'kin',
        seven_generations: true
      });

      client.write(message);
    });

    client.on('data', (data) => {
      const response = JSON.parse(data.toString());
      client.end();
      resolve(response);
    });

    client.on('error', reject);
  });
}

// Usage
speak('Hello from JavaScript').then(response => {
  console.log(`Spoke with ${response.voice_used}`);
});
```

## Good Mind Voice Selection

When `voice: "auto"`, the system uses Good Mind routing:

### Priority Order

1. **Trauma detection** (grief > 0.7 OR trauma keywords)
   - → Milo
   - Adds 3-second grounding prelude

2. **Teaching content** (teaching > 0.6 OR > 150 words)
   - → Hiawatha

3. **Conflict/mediation** (conflict > 0.5)
   - → Peacemaker

4. **Creative content** (creative > 0.6)
   - → Worker-2

5. **Technical content** (technical > 0.6)
   - → Worker-3

6. **Model routing** (optional)
   - Claude → Worker-1
   - GPT-4 → Worker-2
   - Gemini → Worker-3

7. **Default** → Worker-1

### Examples

```json
{
  "text": "I'm struggling with grief and trauma",
  "voice": "auto"
}
// → Milo (trauma detected, adds grounding)
```

```json
{
  "text": "Let me teach you about the Great Law of Peace and the Confederacy...",
  "voice": "auto"
}
// → Hiawatha (teaching + long-form)
```

```json
{
  "text": "We need to mediate this conflict and find consensus",
  "voice": "auto"
}
// → Peacemaker (conflict detected)
```

## Error Codes

### HTTP Status Codes

- `200 OK` - Success
- `400 Bad Request` - Invalid voice or parameters
- `403 Forbidden` - Missing or invalid ceremony headers
- `500 Internal Server Error` - Synthesis error
- `503 Service Unavailable` - Queue full

### Error Response Format

```json
{
  "error": "Error type",
  "message": "Detailed error message"
}
```

## Rate Limiting

- Queue max size: 10 requests
- If queue full, returns `503 Service Unavailable`
- Urgent requests bypass queue (interrupt current)

## Performance

- **HTTP latency:** ~50-100ms overhead
- **Named Pipe latency:** ~5-10ms overhead
- **Synthesis time:** ~1-2s for 100 words
- **Total response time:** < 2.5s for typical request

## Browser Extension Integration

```javascript
// MultAi browser extension example
async function sendToKemosabe(modelName, responseText) {
  try {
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

    if (!response.ok) {
      console.error('TTS failed:', await response.text());
      return;
    }

    const data = await response.json();
    console.log(`Speaking with ${data.voice_used} (${data.duration_ms}ms)`);

    // Show notification
    showNotification(`📡 ${modelName} → ${data.voice_used}`);

  } catch (error) {
    console.error('Kemosabe TTS error:', error);
  }
}
```

## Testing

```bash
# Health check
curl http://localhost:9877/health

# Status
curl http://localhost:9877/status

# List voices
curl http://localhost:9877/voices

# Speak (with ceremony)
curl -X POST http://localhost:9877/speak \
  -H "Content-Type: application/json" \
  -H "X-Ceremony-ID: tobacco-20251119" \
  -H "X-Consent-Level: kin" \
  -H "X-Seven-Generations: true" \
  -d '{"text": "Test message", "voice": "auto"}'

# Speak (without ceremony - should fail)
curl -X POST http://localhost:9877/speak \
  -H "Content-Type: application/json" \
  -d '{"text": "Test message"}'
```

## Notes

- Service must be running for API to work
- Default port 9877 (configurable)
- Localhost only - do NOT expose externally
- Ceremony headers are enforced (can be disabled in config)
- Good Mind routing is default - respect it

---

**Built with Good Mind. Built for Seven Generations.** 🔧
