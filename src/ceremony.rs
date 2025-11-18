//! Ceremonial protocol enforcement
//!
//! All API requests require consent headers. This is not optional.
//! This service embodies sovereignty and requires ceremony.

use axum::http::{HeaderMap, StatusCode};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CeremonyError {
    #[error("Niawen'kó:wa required - Ceremony headers missing")]
    MissingHeaders,

    #[error("Invalid consent level: {0}")]
    InvalidConsentLevel(String),

    #[error("Seven Generations commitment required")]
    SevenGenerationsMissing,

    #[error("Ceremony ID required")]
    CeremonyIdMissing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConsentLevel {
    Kin,
    Ally,
    Guest,
}

impl ConsentLevel {
    pub fn from_str(s: &str) -> Result<Self, CeremonyError> {
        match s.to_lowercase().as_str() {
            "kin" => Ok(Self::Kin),
            "ally" => Ok(Self::Ally),
            "guest" => Ok(Self::Guest),
            other => Err(CeremonyError::InvalidConsentLevel(other.to_string())),
        }
    }

    pub fn can_access_voice(&self, voice: &str) -> bool {
        match self {
            ConsentLevel::Kin => true, // Full access to all voices
            ConsentLevel::Ally => {
                // Limited access - no elder voices
                !matches!(voice, "Hiawatha" | "Peacemaker")
            }
            ConsentLevel::Guest => {
                // Minimal access - only worker voices
                matches!(voice, "Worker-1" | "Worker-2" | "Worker-3")
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct CeremonyContext {
    pub ceremony_id: String,
    pub consent_level: ConsentLevel,
    pub seven_generations: bool,
}

impl CeremonyContext {
    /// Validate and extract ceremony context from HTTP headers
    pub fn from_headers(headers: &HeaderMap, require_ceremony: bool) -> Result<Self, CeremonyError> {
        if !require_ceremony {
            // Ceremony not required, return default context
            return Ok(Self {
                ceremony_id: "bypass".to_string(),
                consent_level: ConsentLevel::Kin,
                seven_generations: true,
            });
        }

        // Extract ceremony ID
        let ceremony_id = headers
            .get("X-Ceremony-ID")
            .and_then(|v| v.to_str().ok())
            .ok_or(CeremonyError::CeremonyIdMissing)?
            .to_string();

        // Extract consent level
        let consent_str = headers
            .get("X-Consent-Level")
            .and_then(|v| v.to_str().ok())
            .ok_or(CeremonyError::MissingHeaders)?;
        let consent_level = ConsentLevel::from_str(consent_str)?;

        // Extract seven generations commitment
        let seven_generations = headers
            .get("X-Seven-Generations")
            .and_then(|v| v.to_str().ok())
            .map(|v| v.to_lowercase() == "true")
            .ok_or(CeremonyError::SevenGenerationsMissing)?;

        Ok(Self {
            ceremony_id,
            consent_level,
            seven_generations,
        })
    }

    /// Convert ceremony error to HTTP status code
    pub fn error_to_status(error: &CeremonyError) -> StatusCode {
        match error {
            CeremonyError::MissingHeaders
            | CeremonyError::InvalidConsentLevel(_)
            | CeremonyError::SevenGenerationsMissing
            | CeremonyError::CeremonyIdMissing => StatusCode::FORBIDDEN,
        }
    }
}

/// Error response for missing ceremony
#[derive(Debug, Serialize)]
pub struct CeremonyErrorResponse {
    pub error: String,
    pub message: String,
    pub required_headers: Vec<String>,
}

impl CeremonyErrorResponse {
    pub fn from_error(error: CeremonyError) -> Self {
        Self {
            error: "Niawen'kó:wa required".to_string(),
            message: error.to_string(),
            required_headers: vec![
                "X-Ceremony-ID".to_string(),
                "X-Consent-Level".to_string(),
                "X-Seven-Generations".to_string(),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn test_valid_ceremony_headers() {
        let mut headers = HeaderMap::new();
        headers.insert("X-Ceremony-ID", HeaderValue::from_static("tobacco-20251119"));
        headers.insert("X-Consent-Level", HeaderValue::from_static("kin"));
        headers.insert("X-Seven-Generations", HeaderValue::from_static("true"));

        let context = CeremonyContext::from_headers(&headers, true).unwrap();
        assert_eq!(context.ceremony_id, "tobacco-20251119");
        assert_eq!(context.consent_level, ConsentLevel::Kin);
        assert!(context.seven_generations);
    }

    #[test]
    fn test_missing_ceremony_headers() {
        let headers = HeaderMap::new();
        let result = CeremonyContext::from_headers(&headers, true);
        assert!(result.is_err());
    }

    #[test]
    fn test_consent_level_permissions() {
        assert!(ConsentLevel::Kin.can_access_voice("Hiawatha"));
        assert!(ConsentLevel::Kin.can_access_voice("Worker-1"));

        assert!(!ConsentLevel::Ally.can_access_voice("Hiawatha"));
        assert!(ConsentLevel::Ally.can_access_voice("Milo"));

        assert!(!ConsentLevel::Guest.can_access_voice("Hiawatha"));
        assert!(ConsentLevel::Guest.can_access_voice("Worker-1"));
    }
}
