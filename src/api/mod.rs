//! API layer for Kemosabe TTS

pub mod http_server;
pub mod named_pipe;

use serde::{Deserialize, Serialize};

/// Common API request structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeakRequest {
    pub text: String,
    #[serde(default)]
    pub requesting_model: Option<String>,
    #[serde(default = "default_voice")]
    pub voice: String,
    #[serde(default)]
    pub priority: String,
    #[serde(default)]
    pub output_file: Option<String>,
    #[serde(default)]
    pub interrupt: bool,
}

fn default_voice() -> String {
    "auto".to_string()
}

/// API response structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeakResponse {
    pub status: String,
    pub voice_used: String,
    pub duration_ms: u64,
    pub session_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_data: Option<String>,
}

/// Status response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusResponse {
    pub service_status: String,
    pub voices_loaded: Vec<String>,
    pub currently_speaking: Option<String>,
    pub voice_in_use: Option<String>,
    pub speech_progress: f32,
    pub queue: Vec<QueuedSpeech>,
    pub uptime_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuedSpeech {
    pub model: Option<String>,
    pub voice: String,
}

/// Voice info response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoicesResponse {
    pub voices: std::collections::HashMap<String, VoiceInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceInfo {
    pub role: String,
    pub loaded: bool,
    pub model: String,
}

/// Health check response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub healthy: bool,
    pub all_voices_loaded: bool,
}
