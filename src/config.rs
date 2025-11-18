//! Configuration system for Kemosabe TTS

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Main service configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub service: ServiceConfig,
    pub voices: HashMap<String, VoiceConfig>,
    pub good_mind_router: GoodMindConfig,
    pub ceremony: CeremonyConfig,
    pub audio: AudioConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceConfig {
    pub pipe_name: String,
    pub http_port: u16,
    pub http_enabled: bool,
    pub auto_start: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceConfig {
    pub model: PathBuf,
    pub speed: f32,
    pub pitch: i32,
    pub role: String,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub use_for: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoodMindConfig {
    pub enabled: bool,
    pub model: String,
    pub trauma_detection: bool,
    pub grounding_audio: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CeremonyConfig {
    pub require_headers: bool,
    pub valid_consent_levels: Vec<String>,
    pub offerings_manifest: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub output_device: String,
    pub sample_rate: u32,
    pub buffer_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub log_file: PathBuf,
    pub event_log: bool,
}

impl Config {
    /// Load configuration from file or create default
    pub fn load() -> Result<Self> {
        // Try to load from standard locations
        let config_paths = vec![
            PathBuf::from("tts-config.json"),
            PathBuf::from("C:\\ProgramData\\Kemosabe\\tts-config.json"),
            dirs::config_dir()
                .map(|p| p.join("Kemosabe").join("tts-config.json"))
                .unwrap_or_default(),
        ];

        for path in config_paths {
            if path.exists() {
                let content = std::fs::read_to_string(&path)
                    .with_context(|| format!("Failed to read config from {:?}", path))?;
                let config: Config = serde_json::from_str(&content)
                    .with_context(|| format!("Failed to parse config from {:?}", path))?;
                log::info!("📖 Loaded config from {:?}", path);
                return Ok(config);
            }
        }

        // Return default config
        log::warn!("⚠️  No config found, using defaults");
        Ok(Self::default())
    }

    pub fn http_port(&self) -> u16 {
        self.service.http_port
    }

    pub fn pipe_name(&self) -> &str {
        &self.service.pipe_name
    }
}

impl Default for Config {
    fn default() -> Self {
        let mut voices = HashMap::new();

        voices.insert(
            "Hiawatha".to_string(),
            VoiceConfig {
                model: PathBuf::from("models/melo-en-us-male-deep-q5_k_m"),
                speed: 0.9,
                pitch: -2,
                role: "Elder".to_string(),
                color: "#8b7355".to_string(),
                use_for: vec![
                    "teaching".to_string(),
                    "ceremony".to_string(),
                    "history".to_string(),
                    "grief_support".to_string(),
                ],
            },
        );

        voices.insert(
            "Peacemaker".to_string(),
            VoiceConfig {
                model: PathBuf::from("models/melo-en-us-male-calm-q5_k_m"),
                speed: 1.0,
                pitch: 0,
                role: "Mediator".to_string(),
                color: "#667eea".to_string(),
                use_for: vec![
                    "conflict".to_string(),
                    "decision".to_string(),
                    "mediation".to_string(),
                    "consensus".to_string(),
                ],
            },
        );

        voices.insert(
            "Milo".to_string(),
            VoiceConfig {
                model: PathBuf::from("models/melo-en-us-female-warm-q4_k_m"),
                speed: 1.0,
                pitch: 1,
                role: "Companion".to_string(),
                color: "#10b981".to_string(),
                use_for: vec![
                    "grounding".to_string(),
                    "trauma".to_string(),
                    "comfort".to_string(),
                    "routine".to_string(),
                ],
            },
        );

        voices.insert(
            "Worker-1".to_string(),
            VoiceConfig {
                model: PathBuf::from("models/melo-en-us-neutral-q4_k_m"),
                speed: 1.1,
                pitch: 0,
                role: "General".to_string(),
                color: "#3b82f6".to_string(),
                use_for: vec!["general".to_string(), "technical".to_string(), "factual".to_string()],
            },
        );

        voices.insert(
            "Worker-2".to_string(),
            VoiceConfig {
                model: PathBuf::from("models/melo-en-us-female-bright-q4_k_m"),
                speed: 1.05,
                pitch: 2,
                role: "Creative".to_string(),
                color: "#f59e0b".to_string(),
                use_for: vec![
                    "creative".to_string(),
                    "brainstorm".to_string(),
                    "encouragement".to_string(),
                ],
            },
        );

        voices.insert(
            "Worker-3".to_string(),
            VoiceConfig {
                model: PathBuf::from("models/melo-en-us-male-neutral-q4_k_m"),
                speed: 1.0,
                pitch: -1,
                role: "Analytical".to_string(),
                color: "#8b5cf6".to_string(),
                use_for: vec![
                    "analysis".to_string(),
                    "critique".to_string(),
                    "debugging".to_string(),
                ],
            },
        );

        Self {
            service: ServiceConfig {
                pipe_name: "\\\\.\\pipe\\KemosabeTTS".to_string(),
                http_port: 9877,
                http_enabled: true,
                auto_start: true,
            },
            voices,
            good_mind_router: GoodMindConfig {
                enabled: true,
                model: "distilbert-base-uncased-emotion-quantized".to_string(),
                trauma_detection: true,
                grounding_audio: PathBuf::from("assets/grounding_breath_3s.wav"),
            },
            ceremony: CeremonyConfig {
                require_headers: true,
                valid_consent_levels: vec![
                    "kin".to_string(),
                    "ally".to_string(),
                    "guest".to_string(),
                ],
                offerings_manifest: PathBuf::from("offerings.json"),
            },
            audio: AudioConfig {
                output_device: "default".to_string(),
                sample_rate: 16000,
                buffer_size: 1024,
            },
            logging: LoggingConfig {
                level: "info".to_string(),
                log_file: PathBuf::from("kemosabe-tts.log"),
                event_log: true,
            },
        }
    }
}
