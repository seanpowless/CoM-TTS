#!/usr/bin/env python3
"""
Good Mind Voice Router

Emotional valence detection using lightweight local models.
No cloud, no telemetry - all inference runs locally.
"""

import logging
from typing import Dict, Optional

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)


class EmotionalValence:
    """Emotional profile of text"""

    def __init__(self, grief=0.0, teaching=0.0, conflict=0.0, technical=0.0, creative=0.0, routine=0.0):
        self.grief = grief
        self.teaching = teaching
        self.conflict = conflict
        self.technical = technical
        self.creative = creative
        self.routine = routine

    def to_dict(self):
        return {
            "grief": self.grief,
            "teaching": self.teaching,
            "conflict": self.conflict,
            "technical": self.technical,
            "creative": self.creative,
            "routine": self.routine,
        }


class GoodMindRouter:
    """
    Good Mind routing logic - selects voice based on content, not user preference.

    Uses local lightweight emotion detection model (distilbert-base-uncased-emotion).
    Falls back to keyword-based detection if model not available.
    """

    def __init__(self, use_ml_model=False):
        self.use_ml_model = use_ml_model
        self.emotion_model = None

        if use_ml_model:
            try:
                self._load_emotion_model()
            except Exception as e:
                logger.warning(f"Failed to load ML model, using keyword fallback: {e}")
                self.use_ml_model = False

    def _load_emotion_model(self):
        """Load local emotion detection model"""
        # TODO: Load distilbert-base-uncased-emotion (quantized)
        # from transformers import pipeline
        # self.emotion_model = pipeline(
        #     "text-classification",
        #     model="distilbert-base-uncased-emotion-quantized",
        #     device=-1  # CPU only
        # )
        logger.info("Emotion model loaded (placeholder)")

    def detect_emotional_valence(self, text: str) -> EmotionalValence:
        """
        Detect emotional valence of text.

        Returns EmotionalValence with scores 0.0-1.0 for each dimension.
        """
        if self.use_ml_model and self.emotion_model:
            return self._detect_ml(text)
        else:
            return self._detect_keywords(text)

    def _detect_ml(self, text: str) -> EmotionalValence:
        """ML-based emotion detection"""
        # TODO: Implement ML model inference
        # results = self.emotion_model(text)
        # Map results to our valence dimensions
        return self._detect_keywords(text)  # Fallback for now

    def _detect_keywords(self, text: str) -> EmotionalValence:
        """Keyword-based emotion detection (fallback)"""
        text_lower = text.lower()
        word_count = max(1, len(text.split()))

        # Trauma/grief indicators
        trauma_keywords = [
            "grief", "loss", "death", "abuse", "ptsd",
            "trauma", "pain", "hurt", "fear", "panic",
            "overwhelm", "flashback", "trigger"
        ]
        grief_score = sum(1 for kw in trauma_keywords if kw in text_lower) / len(trauma_keywords)

        # Teaching indicators
        teaching_keywords = [
            "learn", "understand", "remember", "history",
            "wisdom", "ancestor", "tradition", "teach",
            "knowledge", "story", "ceremony"
        ]
        teaching_score = sum(1 for kw in teaching_keywords if kw in text_lower) / len(teaching_keywords)

        # Long-form bonus for teaching
        if word_count > 100:
            teaching_score = min(1.0, teaching_score + 0.3)

        # Conflict indicators
        conflict_keywords = [
            "conflict", "disagree", "decide", "choose",
            "mediate", "resolution", "consensus", "balance",
            "negotiate", "compromise"
        ]
        conflict_score = sum(1 for kw in conflict_keywords if kw in text_lower) / len(conflict_keywords)

        # Technical indicators
        technical_keywords = [
            "code", "function", "algorithm", "data",
            "system", "error", "debug", "analyze",
            "implementation", "architecture", "api"
        ]
        technical_score = sum(1 for kw in technical_keywords if kw in text_lower) / len(technical_keywords)

        # Creative indicators
        creative_keywords = [
            "create", "imagine", "design", "idea",
            "brainstorm", "innovate", "inspire", "vision",
            "artistic", "creative"
        ]
        creative_score = sum(1 for kw in creative_keywords if kw in text_lower) / len(creative_keywords)

        # Routine/comfort indicators
        routine_keywords = [
            "routine", "daily", "comfort", "calm",
            "relax", "breathe", "grounding", "center",
            "present", "mindful"
        ]
        routine_score = sum(1 for kw in routine_keywords if kw in text_lower) / len(routine_keywords)

        return EmotionalValence(
            grief=min(1.0, grief_score),
            teaching=min(1.0, teaching_score),
            conflict=min(1.0, conflict_score),
            technical=min(1.0, technical_score),
            creative=min(1.0, creative_score),
            routine=min(1.0, routine_score),
        )

    def select_voice(self, text: str, requesting_model: Optional[str] = None) -> str:
        """
        Select appropriate voice using Good Mind routing.

        Priority:
        1. Trauma indicators → Milo (grounding voice)
        2. Teaching/wisdom → Hiawatha (elder voice)
        3. Conflict/decision → Peacemaker (mediator voice)
        4. Requesting model override
        5. Content-based routing
        6. Default → Worker-1
        """
        valence = self.detect_emotional_valence(text)

        logger.debug(
            f"Valence: grief={valence.grief:.2f}, teaching={valence.teaching:.2f}, "
            f"conflict={valence.conflict:.2f}, technical={valence.technical:.2f}, "
            f"creative={valence.creative:.2f}"
        )

        # Trauma-informed priority (highest priority)
        if valence.grief > 0.7 or "ptsd" in text.lower():
            logger.info("🌿 Good Mind selected: Milo (trauma/grounding)")
            return "Milo"

        # Teaching priority
        if valence.teaching > 0.6 or len(text.split()) > 150:
            logger.info("📚 Good Mind selected: Hiawatha (teaching)")
            return "Hiawatha"

        # Conflict/mediation priority
        if valence.conflict > 0.5:
            logger.info("⚖️ Good Mind selected: Peacemaker (mediation)")
            return "Peacemaker"

        # Creative content
        if valence.creative > 0.6:
            logger.info("✨ Good Mind selected: Worker-2 (creative)")
            return "Worker-2"

        # Technical/analytical content
        if valence.technical > 0.6:
            logger.info("🔬 Good Mind selected: Worker-3 (analytical)")
            return "Worker-3"

        # Model-specific routing
        if requesting_model:
            model_voice_map = {
                "Claude": "Worker-1",
                "GPT-4": "Worker-2",
                "ChatGPT": "Worker-2",
                "Gemini": "Worker-3",
                "Bard": "Worker-3",
            }
            if requesting_model in model_voice_map:
                voice = model_voice_map[requesting_model]
                logger.info(f"🤖 Model routing: {requesting_model} → {voice}")
                return voice

        # Default
        logger.info("💼 Default voice: Worker-1")
        return "Worker-1"


if __name__ == "__main__":
    # Test the router
    router = GoodMindRouter()

    test_cases = [
        ("I'm struggling with grief and trauma", "Milo"),
        ("Let me teach you about our ancestral wisdom and history", "Hiawatha"),
        ("We need to mediate this conflict and reach consensus", "Peacemaker"),
        ("Let me analyze this code and debug the error", "Worker-3"),
        ("Let's brainstorm creative ideas", "Worker-2"),
        ("Hello, how are you?", "Worker-1"),
    ]

    for text, expected_voice in test_cases:
        selected = router.select_voice(text)
        status = "✅" if selected == expected_voice else "❌"
        print(f"{status} '{text}' → {selected} (expected: {expected_voice})")
