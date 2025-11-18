//! Named Pipe IPC server (Windows primary interface)

use crate::api::*;
use crate::queue::{Priority, SpeechRequest};
use crate::router::VoiceRouter;
use crate::service::ServiceState;
use crate::synthesis;
use serde::{Deserialize, Serialize};

#[cfg(windows)]
use interprocess::local_socket::{LocalSocketListener, LocalSocketStream};

#[derive(Debug, Deserialize)]
struct PipeRequest {
    command: String,
    text: String,
    #[serde(default)]
    voice: String,
    #[serde(default)]
    requesting_model: Option<String>,
    #[serde(default)]
    ceremony_id: String,
    #[serde(default)]
    consent_level: String,
    #[serde(default)]
    seven_generations: bool,
    #[serde(default)]
    callback_pipe: Option<String>,
}

#[derive(Debug, Serialize)]
struct PipeResponse {
    status: String,
    voice_used: String,
    duration_ms: u64,
    session_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    audio_file: Option<String>,
}

pub async fn serve(state: ServiceState) -> Result<(), std::io::Error> {
    #[cfg(windows)]
    {
        serve_windows(state).await
    }

    #[cfg(not(windows))]
    {
        log::warn!("Named pipe server only available on Windows");
        // Keep task alive
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
        }
    }
}

#[cfg(windows)]
async fn serve_windows(state: ServiceState) -> Result<(), std::io::Error> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let pipe_name = state.config().pipe_name.clone();
    log::info!("🔌 Named pipe server starting: {}", pipe_name);

    // Convert to local socket name format
    let socket_name = pipe_name
        .strip_prefix("\\\\.\\pipe\\")
        .unwrap_or(&pipe_name);

    loop {
        // Create listener
        let listener = match LocalSocketListener::bind(socket_name) {
            Ok(l) => l,
            Err(e) => {
                log::error!("Failed to bind named pipe: {}", e);
                tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                continue;
            }
        };

        log::info!("✅ Named pipe listening");

        // Accept connections
        loop {
            match listener.accept() {
                Ok(stream) => {
                    let state = state.clone();
                    tokio::spawn(async move {
                        if let Err(e) = handle_connection(stream, state).await {
                            log::error!("Pipe connection error: {}", e);
                        }
                    });
                }
                Err(e) => {
                    log::error!("Failed to accept connection: {}", e);
                    break;
                }
            }
        }
    }
}

#[cfg(windows)]
async fn handle_connection(
    mut stream: LocalSocketStream,
    state: ServiceState,
) -> Result<(), Box<dyn std::error::Error>> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    // Read request
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 1024];

    loop {
        let n = stream.read(&mut chunk).await?;
        if n == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..n]);

        // Check if we have a complete JSON message
        if buffer.ends_with(b"}") {
            break;
        }
    }

    let request: PipeRequest = serde_json::from_slice(&buffer)?;

    log::info!("📨 Pipe request: {}", request.command);

    // Handle command
    let response = match request.command.as_str() {
        "speak" => handle_speak(request, &state).await,
        _ => PipeResponse {
            status: "error".to_string(),
            voice_used: "".to_string(),
            duration_ms: 0,
            session_id: "".to_string(),
            audio_file: None,
        },
    };

    // Send response
    let response_json = serde_json::to_vec(&response)?;
    stream.write_all(&response_json).await?;

    Ok(())
}

#[cfg(windows)]
async fn handle_speak(request: PipeRequest, state: &ServiceState) -> PipeResponse {
    // Select voice
    let voice = if request.voice.is_empty() || request.voice == "auto" {
        VoiceRouter::select_voice(&request.text, request.requesting_model.as_deref())
    } else {
        request.voice
    };

    // Validate voice
    if !state.voice_exists(&voice) {
        return PipeResponse {
            status: "error".to_string(),
            voice_used: voice,
            duration_ms: 0,
            session_id: "".to_string(),
            audio_file: None,
        };
    }

    // Get voice config
    let voice_config = match state.get_voice_config(&voice) {
        Some(config) => config,
        None => {
            return PipeResponse {
                status: "error".to_string(),
                voice_used: voice,
                duration_ms: 0,
                session_id: "".to_string(),
                audio_file: None,
            }
        }
    };

    // Create speech request
    let speech_req = SpeechRequest::new(request.text.clone(), voice.clone());
    let session_id = speech_req.id;

    // Add to queue
    {
        let mut queue = state.queue().write();
        if let Err(e) = queue.add(speech_req) {
            return PipeResponse {
                status: format!("error: {}", e),
                voice_used: voice,
                duration_ms: 0,
                session_id: session_id.to_string(),
                audio_file: None,
            };
        }
    }

    // Synthesize
    let is_trauma = VoiceRouter::is_trauma_sensitive(&request.text);
    let result = match synthesis::synthesize_with_grounding(
        &request.text,
        &voice,
        voice_config.speed,
        voice_config.pitch,
        &state.config().good_mind_router.grounding_audio,
        is_trauma,
    ) {
        Ok(r) => r,
        Err(e) => {
            return PipeResponse {
                status: format!("synthesis error: {}", e),
                voice_used: voice,
                duration_ms: 0,
                session_id: session_id.to_string(),
                audio_file: None,
            }
        }
    };

    // Play audio
    if let Err(e) = crate::audio::play_audio(&result.audio_data, result.sample_rate) {
        log::error!("Audio playback error: {}", e);
    }

    // Mark complete
    {
        let mut queue = state.queue().write();
        queue.complete_current();
    }

    PipeResponse {
        status: "success".to_string(),
        voice_used: voice,
        duration_ms: result.duration_ms,
        session_id: session_id.to_string(),
        audio_file: None,
    }
}
