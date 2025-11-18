//! Kemosabe TTS CLI Client
//!
//! Test client for the Kemosabe TTS service

use anyhow::Result;
use clap::{Parser, Subcommand};
use serde_json::json;

#[derive(Parser)]
#[command(name = "kemosabe-cli")]
#[command(about = "Kemosabe TTS Command Line Interface", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Use named pipe instead of HTTP
    #[arg(short, long)]
    pipe: bool,

    /// HTTP port (default: 9877)
    #[arg(short = 'P', long, default_value = "9877")]
    port: u16,
}

#[derive(Subcommand)]
enum Commands {
    /// Speak text using TTS
    Speak {
        /// Text to speak
        text: String,

        /// Voice to use (auto, Hiawatha, Peacemaker, Milo, Worker-1, Worker-2, Worker-3)
        #[arg(short, long, default_value = "auto")]
        voice: String,

        /// Requesting model name
        #[arg(short, long)]
        model: Option<String>,

        /// Priority (normal, urgent)
        #[arg(short, long, default_value = "normal")]
        priority: String,

        /// Save to WAV file
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Get service status
    Status,

    /// List available voices
    Voices,

    /// Health check
    Health,

    /// Test ceremonial headers
    Test {
        /// Consent level (kin, ally, guest)
        #[arg(short, long, default_value = "kin")]
        consent: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Speak {
            text,
            voice,
            model,
            priority,
            output,
        } => {
            speak(&text, &voice, model, &priority, output, cli.port).await?;
        }
        Commands::Status => {
            status(cli.port).await?;
        }
        Commands::Voices => {
            voices(cli.port).await?;
        }
        Commands::Health => {
            health(cli.port).await?;
        }
        Commands::Test { consent } => {
            test_ceremony(&consent, cli.port).await?;
        }
    }

    Ok(())
}

async fn speak(
    text: &str,
    voice: &str,
    model: Option<String>,
    priority: &str,
    output: Option<String>,
    port: u16,
) -> Result<()> {
    let client = reqwest::Client::new();

    let request = json!({
        "text": text,
        "voice": voice,
        "requesting_model": model,
        "priority": priority,
        "output_file": output,
    });

    println!("🎤 Speaking...");
    println!("   Text: {}", text);
    println!("   Voice: {}", voice);
    if let Some(ref m) = model {
        println!("   Model: {}", m);
    }

    let response = client
        .post(format!("http://localhost:{}/speak", port))
        .header("X-Ceremony-ID", "tobacco-20251119")
        .header("X-Consent-Level", "kin")
        .header("X-Seven-Generations", "true")
        .json(&request)
        .send()
        .await?;

    if response.status().is_success() {
        let result: serde_json::Value = response.json().await?;
        println!("\n✅ Success!");
        println!("   Voice used: {}", result["voice_used"]);
        println!("   Duration: {}ms", result["duration_ms"]);
        println!("   Session ID: {}", result["session_id"]);
        if let Some(audio_file) = result["audio_file"].as_str() {
            println!("   Saved to: {}", audio_file);
        }
    } else {
        let status = response.status();
        let error_text = response.text().await?;
        println!("\n❌ Error: {} - {}", status, error_text);
    }

    Ok(())
}

async fn status(port: u16) -> Result<()> {
    let client = reqwest::Client::new();

    let response = client
        .get(format!("http://localhost:{}/status", port))
        .send()
        .await?;

    if response.status().is_success() {
        let status: serde_json::Value = response.json().await?;
        println!("📊 Service Status\n");
        println!("   Status: {}", status["service_status"]);
        println!("   Uptime: {}s", status["uptime_seconds"]);
        println!("   Voices loaded: {:?}", status["voices_loaded"]);

        if let Some(speaking) = status["currently_speaking"].as_str() {
            println!("\n   🗣️  Currently speaking: {}", speaking);
            println!("   Voice: {}", status["voice_in_use"].as_str().unwrap_or("unknown"));
            println!("   Progress: {:.0}%", status["speech_progress"].as_f64().unwrap_or(0.0) * 100.0);
        } else {
            println!("\n   ⏸️  Not currently speaking");
        }

        if let Some(queue) = status["queue"].as_array() {
            if !queue.is_empty() {
                println!("\n   📝 Queue ({} items):", queue.len());
                for item in queue {
                    println!("      - {} ({})",
                        item["model"].as_str().unwrap_or("unknown"),
                        item["voice"].as_str().unwrap_or("unknown"));
                }
            }
        }
    } else {
        println!("❌ Error: {}", response.status());
    }

    Ok(())
}

async fn voices(port: u16) -> Result<()> {
    let client = reqwest::Client::new();

    let response = client
        .get(format!("http://localhost:{}/voices", port))
        .send()
        .await?;

    if response.status().is_success() {
        let data: serde_json::Value = response.json().await?;
        println!("🎭 Available Voices\n");

        if let Some(voices) = data["voices"].as_object() {
            for (name, info) in voices {
                println!("   {} - {}", name, info["role"].as_str().unwrap_or("unknown"));
                println!("      Model: {}", info["model"].as_str().unwrap_or("unknown"));
                println!("      Loaded: {}", if info["loaded"].as_bool().unwrap_or(false) { "✅" } else { "❌" });
                println!();
            }
        }
    } else {
        println!("❌ Error: {}", response.status());
    }

    Ok(())
}

async fn health(port: u16) -> Result<()> {
    let client = reqwest::Client::new();

    let response = client
        .get(format!("http://localhost:{}/health", port))
        .send()
        .await?;

    if response.status().is_success() {
        let health: serde_json::Value = response.json().await?;
        let is_healthy = health["healthy"].as_bool().unwrap_or(false);
        let all_loaded = health["all_voices_loaded"].as_bool().unwrap_or(false);

        if is_healthy && all_loaded {
            println!("✅ Service is healthy");
            println!("   All voices loaded: ✅");
        } else {
            println!("⚠️  Service status:");
            println!("   Healthy: {}", if is_healthy { "✅" } else { "❌" });
            println!("   All voices loaded: {}", if all_loaded { "✅" } else { "❌" });
        }
    } else {
        println!("❌ Service not reachable");
    }

    Ok(())
}

async fn test_ceremony(consent: &str, port: u16) -> Result<()> {
    let client = reqwest::Client::new();

    println!("🪶 Testing ceremonial protocol");
    println!("   Consent level: {}\n", consent);

    // Test with headers
    println!("1️⃣  Testing WITH ceremony headers...");
    let response = client
        .post(format!("http://localhost:{}/speak", port))
        .header("X-Ceremony-ID", "tobacco-20251119")
        .header("X-Consent-Level", consent)
        .header("X-Seven-Generations", "true")
        .json(&json!({
            "text": "Test with ceremony",
            "voice": "Worker-1",
        }))
        .send()
        .await?;

    println!("   Status: {}", response.status());
    if response.status().is_success() {
        println!("   ✅ Request accepted\n");
    } else {
        println!("   ❌ Request rejected\n");
        let error = response.text().await?;
        println!("   {}\n", error);
    }

    // Test without headers
    println!("2️⃣  Testing WITHOUT ceremony headers...");
    let response = client
        .post(format!("http://localhost:{}/speak", port))
        .json(&json!({
            "text": "Test without ceremony",
            "voice": "Worker-1",
        }))
        .send()
        .await?;

    println!("   Status: {}", response.status());
    if response.status().is_success() {
        println!("   ⚠️  Request accepted (ceremony not enforced)\n");
    } else {
        println!("   ✅ Request properly rejected\n");
        let error = response.text().await?;
        println!("   {}\n", error);
    }

    Ok(())
}
