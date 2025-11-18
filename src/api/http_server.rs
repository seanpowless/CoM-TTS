//! HTTP API server using Axum

use crate::api::*;
use crate::ceremony::{CeremonyContext, CeremonyError, CeremonyErrorResponse};
use crate::queue::{Priority, SpeechRequest};
use crate::router::VoiceRouter;
use crate::service::ServiceState;
use crate::synthesis;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Json, Response},
    routing::{get, post},
    Router,
};
use std::collections::HashMap;
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

pub async fn serve(state: ServiceState) -> Result<(), std::io::Error> {
    let port = state.config().http_port;
    let app = create_router(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    log::info!("🌐 HTTP API listening on http://{}", addr);

    axum::serve(listener, app).await
}

fn create_router(state: ServiceState) -> Router {
    Router::new()
        .route("/speak", post(speak_handler))
        .route("/speak_priority", post(speak_priority_handler))
        .route("/status", get(status_handler))
        .route("/voices", get(voices_handler))
        .route("/health", get(health_handler))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

/// POST /speak - Main speech synthesis endpoint
async fn speak_handler(
    State(state): State<ServiceState>,
    headers: HeaderMap,
    Json(req): Json<SpeakRequest>,
) -> Result<Json<SpeakResponse>, AppError> {
    // Validate ceremony headers
    let ceremony = CeremonyContext::from_headers(
        &headers,
        state.config().ceremony.require_headers,
    )?;

    log::info!("📡 Speak request from: {:?}", req.requesting_model);
    log::debug!("   Ceremony: {} / {:?}", ceremony.ceremony_id, ceremony.consent_level);

    // Select voice using Good Mind router
    let voice = if req.voice == "auto" {
        VoiceRouter::select_voice(&req.text, req.requesting_model.as_deref())
    } else {
        req.voice.clone()
    };

    // Check consent level allows this voice
    if !ceremony.consent_level.can_access_voice(&voice) {
        return Err(AppError::Ceremony(CeremonyError::InvalidConsentLevel(
            format!("Consent level {:?} cannot access voice {}", ceremony.consent_level, voice),
        )));
    }

    // Validate voice exists
    if !state.voice_exists(&voice) {
        return Err(AppError::InvalidVoice(voice));
    }

    // Get voice config
    let voice_config = state.get_voice_config(&voice)
        .ok_or_else(|| AppError::InvalidVoice(voice.clone()))?;

    // Create speech request
    let mut speech_req = SpeechRequest::new(req.text.clone(), voice.clone());
    speech_req.requesting_model = req.requesting_model;
    speech_req.output_file = req.output_file.clone();
    speech_req.priority = if req.priority == "urgent" {
        Priority::Urgent
    } else {
        Priority::Normal
    };

    let session_id = speech_req.id;

    // Add to queue
    {
        let mut queue = state.queue().write();
        queue.add(speech_req)?;
    }

    // Synthesize speech
    let is_trauma = VoiceRouter::is_trauma_sensitive(&req.text);
    let result = synthesis::synthesize_with_grounding(
        &req.text,
        &voice,
        voice_config.speed,
        voice_config.pitch,
        &state.config().good_mind_router.grounding_audio,
        is_trauma,
    )?;

    // Save to file if requested
    let audio_file = if let Some(output_path) = &req.output_file {
        crate::audio::save_wav(&result.audio_data, result.sample_rate, output_path.as_ref())?;
        Some(output_path.clone())
    } else {
        None
    };

    // Play audio (if not saving to file)
    if audio_file.is_none() {
        crate::audio::play_audio(&result.audio_data, result.sample_rate)?;
    }

    // Mark as complete
    {
        let mut queue = state.queue().write();
        queue.complete_current();
    }

    Ok(Json(SpeakResponse {
        status: "success".to_string(),
        voice_used: voice,
        duration_ms: result.duration_ms,
        session_id: session_id.to_string(),
        audio_file,
        audio_data: None,
    }))
}

/// POST /speak_priority - Urgent speech with interrupt
async fn speak_priority_handler(
    State(state): State<ServiceState>,
    headers: HeaderMap,
    Json(mut req): Json<SpeakRequest>,
) -> Result<Json<SpeakResponse>, AppError> {
    req.priority = "urgent".to_string();
    req.interrupt = true;
    speak_handler(State(state), headers, Json(req)).await
}

/// GET /status - Service status
async fn status_handler(State(state): State<ServiceState>) -> Json<StatusResponse> {
    let queue = state.queue().read();

    let (currently_speaking, voice_in_use, speech_progress) = if let Some(current) = queue.current() {
        (
            current.requesting_model.clone(),
            Some(current.voice.clone()),
            0.5, // Placeholder progress
        )
    } else {
        (None, None, 0.0)
    };

    let queue_items: Vec<QueuedSpeech> = queue
        .items()
        .iter()
        .map(|req| QueuedSpeech {
            model: req.requesting_model.clone(),
            voice: req.voice.clone(),
        })
        .collect();

    Json(StatusResponse {
        service_status: "ready".to_string(),
        voices_loaded: state.voices().keys().cloned().collect(),
        currently_speaking,
        voice_in_use,
        speech_progress,
        queue: queue_items,
        uptime_seconds: state.uptime_seconds(),
    })
}

/// GET /voices - List available voices
async fn voices_handler(State(state): State<ServiceState>) -> Json<VoicesResponse> {
    let voices: HashMap<String, VoiceInfo> = state
        .voices()
        .iter()
        .map(|(name, config)| {
            (
                name.clone(),
                VoiceInfo {
                    role: config.role.clone(),
                    loaded: true,
                    model: config.model.to_string_lossy().to_string(),
                },
            )
        })
        .collect();

    Json(VoicesResponse { voices })
}

/// GET /health - Health check
async fn health_handler(State(state): State<ServiceState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        healthy: true,
        all_voices_loaded: !state.voices().is_empty(),
    })
}

/// Application error type
#[derive(Debug)]
enum AppError {
    Ceremony(CeremonyError),
    InvalidVoice(String),
    QueueError(String),
    SynthesisError(anyhow::Error),
}

impl From<CeremonyError> for AppError {
    fn from(err: CeremonyError) -> Self {
        AppError::Ceremony(err)
    }
}

impl From<String> for AppError {
    fn from(err: String) -> Self {
        AppError::QueueError(err)
    }
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        AppError::SynthesisError(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::Ceremony(err) => {
                let status = CeremonyContext::error_to_status(&err);
                let body = Json(CeremonyErrorResponse::from_error(err));
                (status, body).into_response()
            }
            AppError::InvalidVoice(voice) => {
                let body = Json(serde_json::json!({
                    "error": "Invalid voice",
                    "message": format!("Voice '{}' not found", voice),
                }));
                (StatusCode::BAD_REQUEST, body).into_response()
            }
            AppError::QueueError(msg) => {
                let body = Json(serde_json::json!({
                    "error": "Queue error",
                    "message": msg,
                }));
                (StatusCode::SERVICE_UNAVAILABLE, body).into_response()
            }
            AppError::SynthesisError(err) => {
                let body = Json(serde_json::json!({
                    "error": "Synthesis failed",
                    "message": err.to_string(),
                }));
                (StatusCode::INTERNAL_SERVER_ERROR, body).into_response()
            }
        }
    }
}
