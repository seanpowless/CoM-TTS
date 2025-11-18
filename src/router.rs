//! Good Mind Voice Router
//!
//! Selects appropriate voice based on content analysis, not user choice.
//! This is trauma-informed AI - the system chooses voices based on Good Mind.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmotionalValence {
    pub grief: f32,
    pub teaching: f32,
    pub conflict: f32,
    pub technical: f32,
    pub creative: f32,
    pub routine: f32,
}

impl EmotionalValence {
    /// Detect emotional valence from text (simplified version)
    /// In production, this would use a local ML model (distilbert-emotion)
    pub fn detect(text: &str) -> Self {
        let text_lower = text.to_lowercase();
        let word_count = text.split_whitespace().count() as f32;

        // Trauma/grief indicators
        let trauma_keywords = ["grief", "loss", "death", "abuse", "ptsd", "trauma", "pain", "hurt", "fear", "panic"];
        let grief_score = trauma_keywords.iter()
            .filter(|kw| text_lower.contains(*kw))
            .count() as f32 / trauma_keywords.len() as f32;

        // Teaching indicators
        let teaching_keywords = ["learn", "understand", "remember", "history", "wisdom", "ancestor", "tradition"];
        let teaching_score = teaching_keywords.iter()
            .filter(|kw| text_lower.contains(*kw))
            .count() as f32 / teaching_keywords.len() as f32;

        // Long-form content is often teaching
        let length_teaching_bonus = if word_count > 100.0 { 0.3 } else { 0.0 };

        // Conflict indicators
        let conflict_keywords = ["conflict", "disagree", "decide", "choose", "mediate", "resolution", "consensus"];
        let conflict_score = conflict_keywords.iter()
            .filter(|kw| text_lower.contains(*kw))
            .count() as f32 / conflict_keywords.len() as f32;

        // Technical indicators
        let technical_keywords = ["code", "function", "algorithm", "data", "system", "error", "debug", "analyze"];
        let technical_score = technical_keywords.iter()
            .filter(|kw| text_lower.contains(*kw))
            .count() as f32 / technical_keywords.len() as f32;

        // Creative indicators
        let creative_keywords = ["create", "imagine", "design", "idea", "brainstorm", "innovate", "inspire"];
        let creative_score = creative_keywords.iter()
            .filter(|kw| text_lower.contains(*kw))
            .count() as f32 / creative_keywords.len() as f32;

        // Routine/comfort indicators
        let routine_keywords = ["routine", "daily", "comfort", "calm", "relax", "breathe", "grounding"];
        let routine_score = routine_keywords.iter()
            .filter(|kw| text_lower.contains(*kw))
            .count() as f32 / routine_keywords.len() as f32;

        Self {
            grief: grief_score.min(1.0),
            teaching: (teaching_score + length_teaching_bonus).min(1.0),
            conflict: conflict_score.min(1.0),
            technical: technical_score.min(1.0),
            creative: creative_score.min(1.0),
            routine: routine_score.min(1.0),
        }
    }
}

pub struct VoiceRouter;

impl VoiceRouter {
    /// Select appropriate voice using Good Mind routing
    ///
    /// Priority:
    /// 1. Trauma indicators → Milo (grounding voice)
    /// 2. Teaching/wisdom → Hiawatha (elder voice)
    /// 3. Conflict/decision → Peacemaker (mediator voice)
    /// 4. Requesting model override (optional)
    /// 5. Content-based routing
    /// 6. Default → Worker-1
    pub fn select_voice(text: &str, requesting_model: Option<&str>) -> String {
        let valence = EmotionalValence::detect(text);

        log::debug!("Emotional valence: grief={:.2}, teaching={:.2}, conflict={:.2}, technical={:.2}, creative={:.2}",
            valence.grief, valence.teaching, valence.conflict, valence.technical, valence.creative);

        // Trauma-informed priority (highest priority)
        if valence.grief > 0.7 || text.to_lowercase().contains("ptsd") {
            log::info!("🌿 Good Mind selected: Milo (trauma/grounding support)");
            return "Milo".to_string();
        }

        // Teaching priority
        if valence.teaching > 0.6 || text.split_whitespace().count() > 150 {
            log::info!("📚 Good Mind selected: Hiawatha (teaching/wisdom)");
            return "Hiawatha".to_string();
        }

        // Conflict/mediation priority
        if valence.conflict > 0.5 {
            log::info!("⚖️  Good Mind selected: Peacemaker (mediation)");
            return "Peacemaker".to_string();
        }

        // Creative content
        if valence.creative > 0.6 {
            log::info!("✨ Good Mind selected: Worker-2 (creative)");
            return "Worker-2".to_string();
        }

        // Technical/analytical content
        if valence.technical > 0.6 {
            log::info!("🔬 Good Mind selected: Worker-3 (analytical)");
            return "Worker-3".to_string();
        }

        // Model-specific routing (optional)
        if let Some(model) = requesting_model {
            let voice = match model {
                "Claude" => "Worker-1",
                "GPT-4" | "ChatGPT" => "Worker-2",
                "Gemini" | "Bard" => "Worker-3",
                _ => "Worker-1",
            };
            log::info!("🤖 Model routing: {} → {}", model, voice);
            return voice.to_string();
        }

        // Default
        log::info!("💼 Default voice: Worker-1");
        "Worker-1".to_string()
    }

    /// Check if text contains trauma-sensitive content
    pub fn is_trauma_sensitive(text: &str) -> bool {
        let valence = EmotionalValence::detect(text);
        let trauma_keywords = ["grief", "loss", "death", "abuse", "ptsd", "trauma"];

        let keyword_count = trauma_keywords.iter()
            .filter(|kw| text.to_lowercase().contains(*kw))
            .count();

        keyword_count >= 2 || valence.grief > 0.6
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trauma_detection() {
        let text = "I'm struggling with grief and loss after my trauma";
        assert!(VoiceRouter::is_trauma_sensitive(text));

        let voice = VoiceRouter::select_voice(text, None);
        assert_eq!(voice, "Milo");
    }

    #[test]
    fn test_teaching_detection() {
        let text = "Let me teach you about the history and wisdom of our ancestors. \
                    This is an important tradition to understand and remember. \
                    The elders shared this knowledge across many generations.";
        let voice = VoiceRouter::select_voice(text, None);
        assert_eq!(voice, "Hiawatha");
    }

    #[test]
    fn test_conflict_detection() {
        let text = "We need to mediate this conflict and reach consensus through resolution";
        let voice = VoiceRouter::select_voice(text, None);
        assert_eq!(voice, "Peacemaker");
    }

    #[test]
    fn test_technical_detection() {
        let text = "Let me analyze this code and debug the error in the algorithm";
        let voice = VoiceRouter::select_voice(text, None);
        assert_eq!(voice, "Worker-3");
    }

    #[test]
    fn test_creative_detection() {
        let text = "Let's brainstorm creative ideas and imagine innovative designs";
        let voice = VoiceRouter::select_voice(text, None);
        assert_eq!(voice, "Worker-2");
    }

    #[test]
    fn test_model_routing() {
        let text = "Hello world";
        let voice = VoiceRouter::select_voice(text, Some("Claude"));
        assert_eq!(voice, "Worker-1");
    }
}
