//! Service state management

use crate::config::{Config, VoiceConfig};
use crate::queue::SpeechQueue;
use anyhow::Result;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;

/// Shared service state
#[derive(Clone)]
pub struct ServiceState {
    inner: Arc<ServiceStateInner>,
}

struct ServiceStateInner {
    config: Config,
    queue: RwLock<SpeechQueue>,
    voices: HashMap<String, VoiceConfig>,
    uptime_start: std::time::Instant,
}

impl ServiceState {
    pub async fn new(config: Config) -> Result<Self> {
        log::info!("🔧 Initializing Kemosabe TTS Service");

        // Clone voices for initialization
        let voices = config.voices.clone();

        // Validate voice models exist
        for (name, voice_config) in &voices {
            if !voice_config.model.exists() && !voice_config.model.to_string_lossy().starts_with("models/") {
                log::warn!("⚠️  Voice model not found: {} at {:?}", name, voice_config.model);
            } else {
                log::info!("   ✅ Loaded voice: {} ({})", name, voice_config.role);
            }
        }

        let inner = ServiceStateInner {
            config,
            queue: RwLock::new(SpeechQueue::new(10)),
            voices,
            uptime_start: std::time::Instant::now(),
        };

        Ok(Self {
            inner: Arc::new(inner),
        })
    }

    pub fn config(&self) -> &Config {
        &self.inner.config
    }

    pub fn queue(&self) -> &RwLock<SpeechQueue> {
        &self.inner.queue
    }

    pub fn voices(&self) -> &HashMap<String, VoiceConfig> {
        &self.inner.voices
    }

    pub fn uptime_seconds(&self) -> u64 {
        self.inner.uptime_start.elapsed().as_secs()
    }

    pub fn voice_exists(&self, voice_name: &str) -> bool {
        self.inner.voices.contains_key(voice_name)
    }

    pub fn get_voice_config(&self, voice_name: &str) -> Option<&VoiceConfig> {
        self.inner.voices.get(voice_name)
    }
}
