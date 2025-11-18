#!/usr/bin/env python3
"""
Trauma-Informed Detection

Detects trauma-sensitive content and provides grounding support.
This module ensures audio jitter doesn't trigger dissociation.
"""

import numpy as np
import logging

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)


class TraumaDetector:
    """Detect trauma-sensitive content"""

    # Keywords that indicate trauma-sensitive content
    TRAUMA_KEYWORDS = [
        "grief", "loss", "death", "die", "dying",
        "abuse", "abusive", "abused",
        "ptsd", "trauma", "traumatic", "traumatized",
        "pain", "painful", "hurt", "hurting",
        "fear", "afraid", "scared", "terrified",
        "panic", "panicking", "anxiety",
        "overwhelm", "overwhelmed", "overwhelming",
        "flashback", "trigger", "triggered",
        "dissociate", "dissociation",
        "suicide", "suicidal",
        "self-harm", "self harm",
        "violence", "violent",
    ]

    def __init__(self, threshold=2):
        """
        Initialize trauma detector.

        Args:
            threshold: Number of trauma keywords required to flag content
        """
        self.threshold = threshold

    def is_trauma_sensitive(self, text: str) -> bool:
        """
        Check if text contains trauma-sensitive content.

        Args:
            text: Text to analyze

        Returns:
            True if trauma-sensitive, False otherwise
        """
        text_lower = text.lower()

        # Count trauma keywords
        keyword_count = sum(1 for kw in self.TRAUMA_KEYWORDS if kw in text_lower)

        # Also check emotional valence
        from good_mind_router import GoodMindRouter
        router = GoodMindRouter()
        valence = router.detect_emotional_valence(text)

        is_sensitive = keyword_count >= self.threshold or valence.grief > 0.6

        if is_sensitive:
            logger.info(f"⚠️  Trauma-sensitive content detected (keywords={keyword_count}, grief={valence.grief:.2f})")

        return is_sensitive

    def get_trauma_risk_score(self, text: str) -> float:
        """
        Get trauma risk score (0.0-1.0).

        Args:
            text: Text to analyze

        Returns:
            Risk score from 0.0 (no risk) to 1.0 (high risk)
        """
        text_lower = text.lower()

        # Keyword score
        keyword_count = sum(1 for kw in self.TRAUMA_KEYWORDS if kw in text_lower)
        keyword_score = min(1.0, keyword_count / 5.0)

        # Emotional valence score
        from good_mind_router import GoodMindRouter
        router = GoodMindRouter()
        valence = router.detect_emotional_valence(text)

        # Combine scores
        risk_score = max(keyword_score, valence.grief)

        return risk_score


def add_grounding_prelude(audio: np.ndarray, grounding_audio: np.ndarray) -> np.ndarray:
    """
    Add grounding breath audio before main content.

    This prevents audio jitter during emotional content that could trigger dissociation.

    Args:
        audio: Main audio content
        grounding_audio: Grounding breath audio (typically 3 seconds)

    Returns:
        Combined audio with grounding prelude
    """
    logger.info("🌿 Adding grounding prelude")
    return np.concatenate([grounding_audio, audio])


def synthesize_with_trauma_support(
    text: str,
    voice: str,
    synthesize_fn,
    grounding_audio: np.ndarray,
    detector: TraumaDetector = None
) -> np.ndarray:
    """
    Synthesize speech with trauma-informed support.

    If trauma-sensitive content is detected:
    1. Pre-render entire audio to buffer (no jitter)
    2. Prepend 3-second grounding breath
    3. Return buffered audio

    Args:
        text: Text to synthesize
        voice: Voice to use
        synthesize_fn: Function to synthesize audio
        grounding_audio: Grounding breath audio
        detector: TraumaDetector instance (creates new if None)

    Returns:
        Audio samples with grounding support if needed
    """
    if detector is None:
        detector = TraumaDetector()

    # Check if trauma-sensitive
    is_sensitive = detector.is_trauma_sensitive(text)

    # Synthesize main audio
    audio = synthesize_fn(text, voice)

    # Add grounding if needed
    if is_sensitive:
        risk_score = detector.get_trauma_risk_score(text)
        logger.info(f"🌿 Trauma risk: {risk_score:.2f} - adding grounding support")
        audio = add_grounding_prelude(audio, grounding_audio)

    return audio


if __name__ == "__main__":
    # Test trauma detection
    detector = TraumaDetector()

    test_cases = [
        ("I'm struggling with grief and trauma after my loss", True),
        ("The pain and fear from the abuse is overwhelming", True),
        ("Let me teach you about history", False),
        ("Hello, how are you today?", False),
        ("I'm having ptsd flashbacks and panic attacks", True),
    ]

    for text, expected in test_cases:
        result = detector.is_trauma_sensitive(text)
        risk = detector.get_trauma_risk_score(text)
        status = "✅" if result == expected else "❌"
        print(f"{status} '{text}' → {result} (risk={risk:.2f}, expected={expected})")
