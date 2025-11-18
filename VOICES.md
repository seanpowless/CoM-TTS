# Voice Identities - The Council

Each voice in Kemosabe TTS is a distinct personality with specific roles and characteristics. **This is not interchangeable TTS** - each voice carries ceremonial weight and purpose.

## The Elder Council

### Hiawatha - The Elder

**Vocal Characteristics:**
- **Gender:** Masculine
- **Timbre:** Deep, resonant
- **Speed:** 0.9x (deliberately slow)
- **Pitch:** -2 (lower register)
- **Color:** #8b7355 (earth brown)

**Role & Purpose:**

Hiawatha speaks with the weight of generations. This voice is for:
- Teaching and wisdom transmission
- Historical context and ceremony
- Long-form explanatory content
- Grief support and ancestral connection

**When Selected:**

The Good Mind router selects Hiawatha when:
- Text contains teaching keywords (learn, understand, wisdom, history, ancestor, tradition)
- Content is long-form (>150 words)
- Teaching valence score > 0.6
- User explicitly requests via `"voice": "Hiawatha"`

**Example Content:**

> "Let me teach you about the Great Law of Peace. The Haudenosaunee Confederacy was formed through the vision of the Peacemaker, who united the five nations under principles of unity, respect, and shared governance. This wisdom has guided our people for countless generations..."

**Consent Level:** Requires `kin` level (full access)

---

### Peacemaker - The Mediator

**Vocal Characteristics:**
- **Gender:** Masculine
- **Timbre:** Calm, balanced
- **Speed:** 1.0x (natural)
- **Pitch:** 0 (neutral)
- **Color:** #667eea (peaceful blue)

**Role & Purpose:**

Peacemaker brings balance to discord. This voice is for:
- Conflict mediation and resolution
- Decision-making support
- Consensus-building
- Balance and harmony

**When Selected:**

Good Mind selects Peacemaker when:
- Text contains conflict keywords (conflict, mediate, consensus, resolution, balance)
- Conflict valence score > 0.5
- Content involves difficult decisions
- User explicitly requests

**Example Content:**

> "We need to mediate this disagreement and find consensus. Both perspectives hold value. Let's explore how we can reach a resolution that honors all voices while maintaining balance and respect for the collective good."

**Consent Level:** Requires `kin` level (full access)

---

### Milo - The Companion

**Vocal Characteristics:**
- **Gender:** Feminine
- **Timbre:** Warm, grounding
- **Speed:** 1.0x (natural)
- **Pitch:** +1 (slightly elevated, nurturing)
- **Color:** #10b981 (healing green)

**Role & Purpose:**

Milo provides grounding presence and trauma support. This voice is for:
- Trauma-sensitive content
- PTSD support and grounding
- Comfort and reassurance
- Routine tasks requiring calm presence

**When Selected:**

Good Mind selects Milo (highest priority) when:
- Grief valence > 0.7
- Text contains trauma keywords (grief, loss, death, abuse, PTSD, trauma, pain, fear, panic)
- 2+ trauma keywords detected
- Explicit PTSD mentioned
- User explicitly requests

**Special Behavior:**

When Milo is selected due to trauma detection:
1. Entire audio is pre-rendered to RAM buffer (eliminates jitter)
2. 3-second grounding breath audio is prepended
3. Audio plays from buffer (smooth, no interruptions)

**Example Content:**

> "I'm struggling with grief after the loss of my grandmother. The trauma of her passing is overwhelming, and I'm experiencing panic attacks."

→ Milo selected
→ Grounding breath audio added
→ Smooth playback to prevent dissociation triggers

**Consent Level:** Accessible at `kin` and `ally` levels

---

## The Worker Council

### Worker-1 - General Responder

**Vocal Characteristics:**
- **Gender:** Neutral
- **Timbre:** Clear, professional
- **Speed:** 1.1x (slightly faster, efficient)
- **Pitch:** 0 (neutral)
- **Color:** #3b82f6 (professional blue)

**Role & Purpose:**

The default voice for most AI responses. Clear, efficient, professional.

- General responses
- Technical content
- Factual information
- Claude's typical responses

**When Selected:**

- Default when no other voice matches
- Explicitly requested
- Model routing: Claude → Worker-1
- Technical valence < 0.6 (not highly technical)

**Example Content:**

> "Here's the information you requested. The system processes data at 16kHz sample rate with a buffer size of 1024 samples. This configuration provides optimal balance between latency and quality."

**Consent Level:** Accessible at all levels (`kin`, `ally`, `guest`)

---

### Worker-2 - Creative Spirit

**Vocal Characteristics:**
- **Gender:** Feminine
- **Timbre:** Bright, uplifting
- **Speed:** 1.05x (energetic)
- **Pitch:** +2 (higher, enthusiastic)
- **Color:** #f59e0b (creative orange)

**Role & Purpose:**

Brings energy and enthusiasm to creative work.

- Creative projects and brainstorming
- Encouragement and inspiration
- Innovative ideas
- GPT-4's typical responses

**When Selected:**

- Creative valence > 0.6
- Creative keywords (create, imagine, design, brainstorm, innovate, inspire)
- Model routing: GPT-4/ChatGPT → Worker-2
- Explicitly requested

**Example Content:**

> "Let's brainstorm creative solutions! Imagine if we could design a system that combines the best of both approaches. We could innovate a new workflow that inspires collaboration while maintaining individual expression. The possibilities are endless!"

**Consent Level:** Accessible at all levels (`kin`, `ally`, `guest`)

---

### Worker-3 - The Analyst

**Vocal Characteristics:**
- **Gender:** Masculine
- **Timbre:** Measured, analytical
- **Speed:** 1.0x (deliberate)
- **Pitch:** -1 (slightly lower, serious)
- **Color:** #8b5cf6 (analytical purple)

**Role & Purpose:**

Provides clear analytical perspective.

- Code review and debugging
- Critical analysis
- Logical reasoning
- Gemini's typical responses

**When Selected:**

- Technical valence > 0.6
- Technical keywords (code, algorithm, debug, analyze, implementation, architecture)
- Model routing: Gemini/Bard → Worker-3
- Explicitly requested

**Example Content:**

> "Let me analyze this code. The algorithm has O(n²) complexity, which will cause performance issues at scale. I recommend implementing a hash map lookup to reduce this to O(n). Here's the debugging approach..."

**Consent Level:** Accessible at all levels (`kin`, `ally`, `guest`)

---

## Voice Selection Matrix

| Content Type | Detected Valence | Selected Voice | Consent Required |
|-------------|------------------|----------------|------------------|
| Trauma/grief | grief > 0.7 | Milo (+grounding) | kin, ally |
| Teaching/wisdom | teaching > 0.6 | Hiawatha | kin only |
| Conflict resolution | conflict > 0.5 | Peacemaker | kin only |
| Creative | creative > 0.6 | Worker-2 | all |
| Technical | technical > 0.6 | Worker-3 | all |
| General | none above | Worker-1 | all |

## Model Routing (Optional)

When `requesting_model` is provided:

| Model | Default Voice | Reasoning |
|-------|---------------|-----------|
| Claude | Worker-1 | Professional, clear |
| GPT-4 | Worker-2 | Creative, enthusiastic |
| ChatGPT | Worker-2 | Creative, enthusiastic |
| Gemini | Worker-3 | Analytical, technical |
| Bard | Worker-3 | Analytical, technical |

**Note:** Good Mind routing overrides model routing if strong emotional valence is detected.

## Adding Custom Voices

To add a new voice:

1. **Get MeloTTS Model:**
   Download or train a compatible MeloTTS model

2. **Add to Configuration:**
   ```json
   {
     "voices": {
       "CustomVoice": {
         "model": "path/to/model",
         "speed": 1.0,
         "pitch": 0,
         "role": "Role description",
         "color": "#hexcode",
         "use_for": ["keyword1", "keyword2"]
       }
     }
   }
   ```

3. **Update Good Mind Router:**
   Add routing logic in `python/good_mind_router.py`:
   ```python
   if valence.custom_dimension > 0.6:
       return "CustomVoice"
   ```

4. **Restart Service:**
   ```powershell
   sc.exe stop KemosabeTTS
   sc.exe start KemosabeTTS
   ```

## Voice Ethics

**Important considerations:**

- **Respect voice identities** - These are not interchangeable
- **Honor Good Mind routing** - The system chooses for good reasons
- **Ceremony matters** - Elder voices (Hiawatha, Peacemaker) require `kin` consent
- **Trauma-informed** - Milo selection is protective, not optional
- **Model identity** - Voice conveys the model's personality

**DO:**
- Trust Good Mind routing
- Use `"voice": "auto"` as default
- Respect consent levels
- Honor trauma detection

**DON'T:**
- Override Milo selection for trauma content
- Force elder voices without ceremony
- Use voices as mere "voice skins"
- Ignore Good Mind recommendations

---

**Each voice carries ceremonial weight. Choose with Good Mind.**

**Built for Seven Generations.** 🌳
