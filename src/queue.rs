//! Speech queue management
//!
//! Handles concurrent speech requests with priority support

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Priority {
    Normal,
    Urgent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeechRequest {
    pub id: Uuid,
    pub text: String,
    pub voice: String,
    pub requesting_model: Option<String>,
    pub priority: Priority,
    pub output_file: Option<String>,
    pub callback_pipe: Option<String>,
}

impl SpeechRequest {
    pub fn new(text: String, voice: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            text,
            voice,
            requesting_model: None,
            priority: Priority::Normal,
            output_file: None,
            callback_pipe: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeechStatus {
    pub id: Uuid,
    pub status: String,
    pub progress: f32,
    pub voice_used: String,
}

pub struct SpeechQueue {
    current: Option<SpeechRequest>,
    queue: VecDeque<SpeechRequest>,
    max_size: usize,
    current_status: Option<SpeechStatus>,
}

impl SpeechQueue {
    pub fn new(max_size: usize) -> Self {
        Self {
            current: None,
            queue: VecDeque::new(),
            max_size,
            current_status: None,
        }
    }

    /// Add a speech request to the queue
    pub fn add(&mut self, mut request: SpeechRequest) -> Result<Uuid, String> {
        let id = request.id;

        if request.priority == Priority::Urgent {
            // Interrupt current speech
            log::info!("🚨 Urgent request, interrupting current speech");
            if let Some(current) = self.current.take() {
                // Push interrupted request back to front of queue
                self.queue.push_front(current);
            }
            self.current = Some(request);
        } else {
            if self.queue.len() >= self.max_size {
                return Err("Queue full".to_string());
            }
            self.queue.push_back(request);
            log::info!("📝 Added to queue (size: {})", self.queue.len());
        }

        Ok(id)
    }

    /// Get the next speech request
    pub fn next(&mut self) -> Option<SpeechRequest> {
        if self.current.is_none() {
            self.current = self.queue.pop_front();
        }
        self.current.clone()
    }

    /// Mark current request as completed
    pub fn complete_current(&mut self) {
        self.current = None;
        self.current_status = None;
    }

    /// Get current speech status
    pub fn current_status(&self) -> Option<&SpeechStatus> {
        self.current_status.as_ref()
    }

    /// Update current status
    pub fn update_status(&mut self, status: SpeechStatus) {
        self.current_status = Some(status);
    }

    /// Get queue size
    pub fn size(&self) -> usize {
        self.queue.len()
    }

    /// Get queue items
    pub fn items(&self) -> Vec<SpeechRequest> {
        self.queue.iter().cloned().collect()
    }

    /// Check if currently speaking
    pub fn is_speaking(&self) -> bool {
        self.current.is_some()
    }

    /// Get currently speaking request
    pub fn current(&self) -> Option<&SpeechRequest> {
        self.current.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_queue_normal_priority() {
        let mut queue = SpeechQueue::new(10);

        let req1 = SpeechRequest::new("Hello".to_string(), "Worker-1".to_string());
        let req2 = SpeechRequest::new("World".to_string(), "Worker-2".to_string());

        queue.add(req1).unwrap();
        queue.add(req2).unwrap();

        assert_eq!(queue.size(), 2);
    }

    #[test]
    fn test_queue_urgent_priority() {
        let mut queue = SpeechQueue::new(10);

        let mut req1 = SpeechRequest::new("Hello".to_string(), "Worker-1".to_string());
        let mut req2 = SpeechRequest::new("URGENT".to_string(), "Peacemaker".to_string());
        req2.priority = Priority::Urgent;

        queue.add(req1.clone()).unwrap();
        queue.add(req2).unwrap();

        // Urgent request should be current
        let current = queue.current().unwrap();
        assert_eq!(current.text, "URGENT");
    }

    #[test]
    fn test_queue_max_size() {
        let mut queue = SpeechQueue::new(2);

        let req1 = SpeechRequest::new("1".to_string(), "Worker-1".to_string());
        let req2 = SpeechRequest::new("2".to_string(), "Worker-1".to_string());
        let req3 = SpeechRequest::new("3".to_string(), "Worker-1".to_string());

        assert!(queue.add(req1).is_ok());
        assert!(queue.add(req2).is_ok());
        assert!(queue.add(req3).is_err());
    }
}
