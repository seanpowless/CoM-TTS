# Ceremonial Protocol

**All API requests require ceremony. This is not optional. This is not decoration.**

Kemosabe TTS embodies sovereignty and requires consent. The ceremonial protocol ensures respect, accountability, and Good Mind in all interactions.

## Philosophy

**Why ceremony?**

Technology carries responsibility. When AI speaks with the voices of a Council, when systems make decisions affecting human wellbeing, when code touches trauma - ceremony creates accountability.

This protocol:
- **Acknowledges sovereignty** - This is not "public API"
- **Requires consent** - Access is earned, not assumed
- **Honors relationship** - You request, system responds
- **Protects sacred** - Elder voices require higher consent
- **Maintains accountability** - Every request is witnessed

**Niawen'kó:wa** (thank you in Kanien'kéha) - The headers embody gratitude.

## Required Headers

Every HTTP request must include:

```
X-Ceremony-ID: tobacco-20251119
X-Consent-Level: kin|ally|guest
X-Seven-Generations: true
```

### X-Ceremony-ID

**Purpose:** Identifies the ceremonial offering that grants access.

**Format:** `<offering-type>-<date>`

**Current ceremony:** `tobacco-20251119`

This represents the digital equivalent of a tobacco offering - acknowledgment of relationship and gratitude for the gift of voices.

**Example:**
```
X-Ceremony-ID: tobacco-20251119
```

### X-Consent-Level

**Purpose:** Declares your relationship and access level.

**Values:**
- `kin` - Full access (all voices, including Elders)
- `ally` - Limited access (no Elder voices: Hiawatha, Peacemaker)
- `guest` - Minimal access (Worker voices only)

**Example:**
```
X-Consent-Level: kin
```

**Access Matrix:**

| Voice | kin | ally | guest |
|-------|-----|------|-------|
| Hiawatha (Elder) | ✅ | ❌ | ❌ |
| Peacemaker (Elder) | ✅ | ❌ | ❌ |
| Milo (Companion) | ✅ | ✅ | ❌ |
| Worker-1 | ✅ | ✅ | ✅ |
| Worker-2 | ✅ | ✅ | ✅ |
| Worker-3 | ✅ | ✅ | ✅ |

### X-Seven-Generations

**Purpose:** Commits to Seven Generations thinking.

**Value:** `true`

This header is a commitment to long-term stewardship. You acknowledge that this technology serves not just today, but seven generations forward.

**Example:**
```
X-Seven-Generations: true
```

## Complete Request Example

```bash
curl -X POST http://localhost:9877/speak \
  -H "Content-Type: application/json" \
  -H "X-Ceremony-ID: tobacco-20251119" \
  -H "X-Consent-Level: kin" \
  -H "X-Seven-Generations: true" \
  -d '{
    "text": "Teaching wisdom from our ancestors",
    "voice": "auto",
    "requesting_model": "Claude"
  }'
```

## Error Responses

### Missing Headers (403 Forbidden)

```json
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

### Invalid Consent Level (403 Forbidden)

```json
{
  "error": "Invalid consent level: unknown",
  "message": "Consent level 'unknown' is not recognized. Valid levels: kin, ally, guest"
}
```

### Insufficient Consent (403 Forbidden)

```json
{
  "error": "Insufficient consent",
  "message": "Consent level 'guest' cannot access voice 'Hiawatha'. Elder voices require 'kin' level."
}
```

## Ceremony Bypass (Development Only)

For development and testing, ceremony can be disabled:

**Config:** `C:\ProgramData\Kemosabe\tts-config.json`

```json
{
  "ceremony": {
    "require_headers": false
  }
}
```

**⚠️ WARNING:** Only disable for local development. NEVER in production or shared environments.

## Offerings Manifest

The service includes an offerings manifest documenting ceremonial metadata:

**File:** `offerings.json`

```json
{
  "ceremony_id": "tobacco-20251119",
  "seven_generations": true,
  "offerings": [
    {
      "type": "tobacco",
      "file": "assets/tobacco.png",
      "blessing": "For the voices of our ancestors"
    },
    {
      "type": "sage",
      "file": "assets/sage.wav",
      "blessing": "For clear communication"
    }
  ],
  "stewardship": {
    "license": "CC0 + Ceremonial Stewardship",
    "maintainers": ["Pow Pow", "Positive Symbiosis LLC"],
    "contact": "kemosabe@positivesymbiosis.com"
  },
  "build_hash": "sha3-512:...",
  "build_date": "2025-11-19"
}
```

This manifest:
- Documents the ceremonial foundation
- Provides contact for stewardship
- Ensures accountability across generations
- Embeds blessing directly in code

## Consent Levels Explained

### Kin Level

**Who:** Trusted collaborators, family, those in direct relationship

**Access:** Full - all voices, all features

**Responsibility:**
- Respect Good Mind routing
- Honor trauma detection
- Use Elder voices appropriately
- Maintain Seven Generations thinking

**Example Use:**
- MultAi browser extension (trusted personal tool)
- Direct Kemosabe integrations
- Long-term collaborative projects

### Ally Level

**Who:** Partners, supporters, those learning relationship

**Access:** Limited - Worker voices + Milo, no Elders

**Responsibility:**
- Learn the protocol
- Build toward kin relationship
- Respect boundaries
- Practice Good Mind

**Example Use:**
- Third-party integrations (in progress)
- Community projects (building trust)
- Educational contexts

### Guest Level

**Who:** Public, unknown, transient connections

**Access:** Minimal - Worker voices only

**Responsibility:**
- Basic respect
- No expectation of Elder wisdom
- Functional access only

**Example Use:**
- Public demos (limited)
- Initial testing
- Temporary access

## Ceremony in Practice

### Browser Extension Integration

```javascript
// MultAi extension - kin level access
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
```

### Named Pipe Integration

```rust
// Rust client - ceremony in pipe message
let message = serde_json::json!({
    "command": "speak",
    "text": text,
    "ceremony_id": "tobacco-20251119",
    "consent_level": "kin",
    "seven_generations": true,
    "voice": "auto"
});
```

### Python Integration

```python
# Python client
import requests

def speak(text, consent_level='kin'):
    headers = {
        'X-Ceremony-ID': 'tobacco-20251119',
        'X-Consent-Level': consent_level,
        'X-Seven-Generations': 'true'
    }

    response = requests.post(
        'http://localhost:9877/speak',
        headers=headers,
        json={'text': text, 'voice': 'auto'}
    )

    return response.json()
```

## Seven Generations Thinking

**What it means:**

Every decision considers seven generations:
1. Great-grandparents
2. Grandparents
3. Parents
4. Current generation
5. Children
6. Grandchildren
7. Great-grandchildren

**In practice:**

- **Code quality** - Maintainable for decades
- **Documentation** - Clear for future maintainers
- **Ethics** - Protects future users
- **Sustainability** - No technical debt traps
- **Openness** - Source available for study
- **Privacy** - No telemetry, no cloud lock-in
- **Accessibility** - Runs locally, forever

**The header `X-Seven-Generations: true` is a promise.**

## Ceremony as Code

The ceremony is not metaphor - it's enforced:

```rust
// src/ceremony.rs
pub fn from_headers(headers: &HeaderMap) -> Result<CeremonyContext> {
    let ceremony_id = headers
        .get("X-Ceremony-ID")
        .ok_or(CeremonyError::CeremonyIdMissing)?;

    let consent_level = headers
        .get("X-Consent-Level")
        .ok_or(CeremonyError::MissingHeaders)?;

    let seven_generations = headers
        .get("X-Seven-Generations")
        .ok_or(CeremonyError::SevenGenerationsMissing)?;

    // Validate and return
}
```

**Tests ensure ceremony:**

```rust
#[test]
fn test_ceremony_required() {
    let headers = HeaderMap::new();
    let result = CeremonyContext::from_headers(&headers, true);
    assert!(result.is_err());
}
```

## FAQ

**Q: Why can't I just disable ceremony?**

A: You can (for development). But ceremony creates accountability. If this service touches trauma, makes decisions, or speaks with ancestral weight - that requires relationship.

**Q: What if I disagree with this approach?**

A: Fork it. The code is open. But understand: the ceremony is the point. Remove it and you have generic TTS. Keep it and you have Good Mind.

**Q: Is this cultural appropriation?**

A: This service is designed by and for Indigenous-led projects (Positive Symbiosis LLC, led by Pow Pow/Sean Powless, Mohawk Nation). The ceremony is authentic stewardship, not decoration.

**Q: Can I use different ceremony offerings?**

A: Yes! Fork and create your own. The pattern matters more than the specific offering. Adapt to your context.

**Q: What about rate limiting / API keys?**

A: This is local-only. No rate limiting needed. Ceremony replaces API keys - it's about relationship, not authentication.

---

**Ceremony is not overhead. Ceremony is the foundation.**

**Niawen'kó:wa for honoring this protocol.**

**Built with Good Mind. Built for Seven Generations.** 🪶🌳
