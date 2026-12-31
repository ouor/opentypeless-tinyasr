//! Everything this fork adds on top of upstream OpenTypeless.
//!
//! Upstream files only contain one-line calls into this module, so that a new
//! upstream release can be merged with few conflicts. See `FORK.md`.

pub mod engine;
#[cfg(test)]
mod live_tests;
pub mod policy;
pub mod provider;

use std::time::Duration;

/// The only speech recognizer this fork offers.
pub const TINYASR: &str = "tinyasr";
/// Any endpoint that speaks the OpenAI chat completions protocol.
pub const OPENAI_COMPATIBLE: &str = "openai-compatible";
pub const CLAUDE: &str = "claude";

/// Upper bound for transcribing the longest allowed recording, on the CPU as well.
pub const FINALIZE_TIMEOUT: Duration = Duration::from_secs(600);

/// Rejects every upstream recognizer in the shipped app. Upstream's own unit tests
/// still exercise its factory, so the check is compiled out for tests.
#[inline]
pub fn ensure_stt_allowed(provider: &str) -> Result<(), crate::error::AppError> {
    if cfg!(test) || provider == TINYASR {
        Ok(())
    } else {
        Err(crate::error::AppError::Config(format!(
            "Speech recognition provider is not supported: {provider}"
        )))
    }
}

/// Upstream adapts requests for OpenAI's own endpoint only when the provider is "openai".
pub fn openai_alias(provider: &str) -> &str {
    if provider == OPENAI_COMPATIBLE {
        "openai"
    } else {
        provider
    }
}

/// Finds the bundled language packs and loads the configured one in the background.
pub fn start(app: &tauri::AppHandle, language: &str) {
    use tauri::Manager;
    match app.path().resource_dir() {
        Ok(dir) => engine::set_pack_dir(dir.join("tinyasr")),
        Err(error) => {
            tracing::error!("Could not locate the TinyASR language packs: {error}");
            return;
        }
    }
    let language = language.to_string();
    std::thread::spawn(move || match engine::prepare(&language) {
        Ok(status) => tracing::info!("TinyASR ready on {}", status.device),
        Err(error) => tracing::error!("TinyASR could not be loaded: {error}"),
    });
}

/// Loads the recognizer for the saved language if needed and reports where it runs.
#[tauri::command]
pub async fn get_stt_engine_status(
    state: tauri::State<'_, crate::storage::ConfigManager>,
) -> Result<engine::EngineStatus, String> {
    let config = state.load().await.map_err(|error| error.to_string())?;
    tokio::task::spawn_blocking(move || engine::prepare(&config.stt_language))
        .await
        .map_err(|error| error.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::protocol::request_timeout;

    #[test]
    fn openai_itself_is_handled_like_upstream_handles_it() {
        let base = "https://api.openai.com/v1";
        for model in ["gpt-5", "gpt-6-luna"] {
            assert_eq!(
                request_timeout(OPENAI_COMPATIBLE, base, model),
                request_timeout("openai", base, model)
            );
        }
    }

    #[test]
    fn tinyasr_needs_no_key_and_can_retry_history() {
        assert!(!crate::stt::config::stt_provider_requires_api_key(TINYASR));
        let provider = crate::stt::create_provider(TINYASR, None, None).unwrap();
        assert_eq!(provider.name(), TINYASR);
        assert_eq!(
            crate::stt_finalize::finalize_timeout(TINYASR, Duration::from_secs(1)),
            FINALIZE_TIMEOUT
        );
    }
}
