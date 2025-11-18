//! Kemosabe TTS - Council of Models Text-to-Speech Service
//!
//! This is not generic TTS. This is sovereign, trauma-informed, ceremonial
//! voice architecture representing a Council of Models.
//!
//! Built with Good Mind. Built for Seven Generations.

use anyhow::Result;
use log::{error, info};
use std::ffi::OsString;
use tokio::runtime::Runtime;

#[cfg(windows)]
use windows_service::{
    define_windows_service,
    service::{
        ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus,
        ServiceType,
    },
    service_dispatcher,
};

mod api;
mod audio;
mod ceremony;
mod config;
mod queue;
mod router;
mod service;
mod synthesis;

use crate::config::Config;
use crate::service::ServiceState as AppState;

const SERVICE_NAME: &str = "KemosabeTTS";
const SERVICE_TYPE: ServiceType = ServiceType::OWN_PROCESS;

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    info!("🔧 Kemosabe TTS starting...");
    info!("   Council of Models Voice Architecture");
    info!("   Built with Good Mind. Seven Generations.");

    // Check if running as service or standalone
    #[cfg(windows)]
    {
        // Try to run as Windows service
        if let Err(e) = service_dispatcher::start(SERVICE_NAME, ffi_service_main) {
            // If service dispatch fails, run in standalone mode
            info!("Not running as service, starting in standalone mode");
            run_standalone()?;
        }
    }

    #[cfg(not(windows))]
    {
        // On non-Windows, always run standalone
        run_standalone()?;
    }

    Ok(())
}

/// Run service in standalone mode (for testing/development)
fn run_standalone() -> Result<()> {
    let runtime = Runtime::new()?;
    runtime.block_on(async {
        let config = Config::load()?;
        let state = AppState::new(config).await?;

        info!("✅ All voices loaded");
        info!("🎤 HTTP API: http://localhost:{}", state.config().http_port);
        info!("🔌 Named Pipe: {}", state.config().pipe_name);

        // Start API servers
        let http_handle = tokio::spawn(api::http_server::serve(state.clone()));
        let pipe_handle = tokio::spawn(api::named_pipe::serve(state.clone()));

        // Wait for shutdown signal
        tokio::signal::ctrl_c().await?;

        info!("🛑 Shutting down...");
        http_handle.abort();
        pipe_handle.abort();

        Ok::<(), anyhow::Error>(())
    })?;

    Ok(())
}

#[cfg(windows)]
define_windows_service!(ffi_service_main, service_main);

#[cfg(windows)]
fn service_main(_arguments: Vec<OsString>) {
    if let Err(e) = run_service() {
        error!("Service error: {}", e);
    }
}

#[cfg(windows)]
fn run_service() -> Result<()> {
    use std::sync::mpsc;
    use std::time::Duration;

    let (shutdown_tx, shutdown_rx) = mpsc::channel();

    let event_handler = move |control_event| -> windows_service::Result<ServiceControlAccept> {
        match control_event {
            ServiceControl::Stop | ServiceControl::Interrogate => {
                shutdown_tx.send(()).ok();
                Ok(ServiceControlAccept::STOP)
            }
            _ => Ok(ServiceControlAccept::empty()),
        }
    };

    // Set service status to running
    let status_handle = windows_service::service_control_handler::register(
        SERVICE_NAME,
        event_handler,
    )?;

    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    })?;

    // Run the actual service
    let runtime = Runtime::new()?;
    runtime.block_on(async {
        let config = Config::load()?;
        let state = AppState::new(config).await?;

        info!("✅ Kemosabe TTS Service Running");

        // Start API servers
        let http_handle = tokio::spawn(api::http_server::serve(state.clone()));
        let pipe_handle = tokio::spawn(api::named_pipe::serve(state.clone()));

        // Wait for shutdown signal
        shutdown_rx.recv().ok();

        info!("🛑 Service stopping...");
        http_handle.abort();
        pipe_handle.abort();

        Ok::<(), anyhow::Error>(())
    })?;

    // Set service status to stopped
    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::Stopped,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    })?;

    Ok(())
}
