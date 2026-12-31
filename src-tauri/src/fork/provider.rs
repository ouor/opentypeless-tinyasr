//! TinyASR as an upstream `SttProvider`: buffers the recording, transcribes on disconnect.

use super::engine;
use crate::error::AppError;
use crate::stt::{SttConfig, SttProvider, TranscriptEvent};
use async_trait::async_trait;

/// One hour of 16 kHz mono 16-bit audio plus a minute of slack.
const MAX_AUDIO_BYTES: usize = 3_660 * engine::SAMPLE_RATE as usize * 2;

#[derive(Default)]
pub struct TinyAsrProvider {
    language: Option<String>,
    audio: Vec<u8>,
}

#[async_trait]
impl SttProvider for TinyAsrProvider {
    async fn connect(&mut self, config: &SttConfig) -> Result<(), AppError> {
        if config.sample_rate != engine::SAMPLE_RATE {
            return Err(AppError::Config(format!(
                "TinyASR needs 16 kHz audio, got {} Hz",
                config.sample_rate
            )));
        }
        let language = config.language.clone().unwrap_or_default();
        if engine::pack_for(&language).is_none() {
            return Err(AppError::Config(format!(
                "TinyASR does not support the language: {language}"
            )));
        }
        self.audio.clear();
        self.language = Some(language);
        Ok(())
    }

    async fn send_audio(&mut self, chunk: &[u8]) -> Result<(), AppError> {
        if self.audio.len() + chunk.len() > MAX_AUDIO_BYTES {
            return Err(AppError::Config(
                "Recording is longer than one hour".to_string(),
            ));
        }
        self.audio.extend_from_slice(chunk);
        Ok(())
    }

    async fn recv_transcript(&mut self) -> Result<Option<TranscriptEvent>, AppError> {
        // The text arrives in disconnect(). Staying pending keeps select loops idle.
        std::future::pending().await
    }

    async fn disconnect(&mut self) -> Result<Option<String>, AppError> {
        let Some(language) = self.language.take() else {
            return Ok(None);
        };
        let audio = std::mem::take(&mut self.audio);
        if audio.is_empty() {
            return Ok(None);
        }
        let started = std::time::Instant::now();
        let seconds = audio.len() / (engine::SAMPLE_RATE as usize * 2);
        let text = tokio::task::spawn_blocking(move || engine::transcribe(&audio, &language))
            .await
            .map_err(|error| AppError::Config(error.to_string()))?
            .map_err(AppError::Config)?;
        tracing::info!(
            "TinyASR transcribed {seconds}s of audio in {} ms",
            started.elapsed().as_millis()
        );
        Ok((!text.is_empty()).then_some(text))
    }

    fn name(&self) -> &str {
        super::TINYASR
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(language: Option<&str>) -> SttConfig {
        SttConfig {
            language: language.map(str::to_string),
            ..SttConfig::default()
        }
    }

    #[tokio::test]
    async fn accepts_only_bundled_languages_and_the_capture_rate() {
        let mut provider = TinyAsrProvider::default();
        for language in ["ko", "ja", "zh", "en", "ru", "uk"] {
            assert!(provider.connect(&config(Some(language))).await.is_ok());
        }
        assert!(provider.connect(&config(None)).await.is_err());
        assert!(provider.connect(&config(Some("fr"))).await.is_err());
        let other_rate = SttConfig {
            sample_rate: 48_000,
            ..config(Some("ko"))
        };
        assert!(provider.connect(&other_rate).await.is_err());
    }

    #[tokio::test]
    async fn an_empty_recording_has_no_transcript() {
        let mut provider = TinyAsrProvider::default();
        assert_eq!(provider.disconnect().await.unwrap(), None);
        provider.connect(&config(Some("ko"))).await.unwrap();
        assert_eq!(provider.disconnect().await.unwrap(), None);
    }

    #[tokio::test]
    async fn a_recording_over_an_hour_is_refused() {
        let mut provider = TinyAsrProvider::default();
        provider.connect(&config(Some("ko"))).await.unwrap();
        provider
            .send_audio(&vec![0; MAX_AUDIO_BYTES])
            .await
            .unwrap();
        assert!(provider.send_audio(&[0, 0]).await.is_err());
    }
}
