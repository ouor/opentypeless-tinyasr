//! One TinyASR engine shared by dictation, Ask, practice and history retry.

use std::path::PathBuf;
use std::sync::OnceLock;

pub const SAMPLE_RATE: u32 = 16_000;

static PACK_DIR: OnceLock<PathBuf> = OnceLock::new();

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub device: String,
    pub on_gpu: bool,
}

pub fn set_pack_dir(dir: PathBuf) {
    let _ = PACK_DIR.set(dir);
}

/// The bundled language pack that recognizes a language.
pub fn pack_for(language: &str) -> Option<&'static str> {
    match language {
        "ko" => Some("ko.tzf"),
        "ja" => Some("ja.tzf"),
        "zh" => Some("zh.tzf"),
        "en" | "ru" | "uk" => Some("en-ru-uk.tzf"),
        _ => None,
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn join_segments<'a>(segments: impl Iterator<Item = &'a str>, language: &str) -> String {
    let separator = if matches!(language, "ja" | "zh") {
        ""
    } else {
        " "
    };
    segments
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(separator)
}

/// Loads the engine for a language. Blocks; call it off the async runtime.
pub fn prepare(language: &str) -> Result<EngineStatus, String> {
    native::with_engine(language, |_| Ok(()), native::Loaded::status).map(|(_, status)| status)
}

/// Transcribes 16 kHz mono 16-bit PCM. Blocks; call it off the async runtime.
pub fn transcribe(pcm: &[u8], language: &str) -> Result<String, String> {
    native::transcribe(pcm, language)
}

#[cfg(windows)]
mod native {
    use super::*;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::sync::Mutex;
    use tinyasr_rust::{Audio, Device, Transcriber};

    static ENGINE: Mutex<Option<Loaded>> = Mutex::new(None);

    pub struct Loaded {
        pack: &'static str,
        transcriber: Transcriber,
    }

    impl Loaded {
        fn open(pack: &'static str) -> Result<Self, String> {
            let path = PACK_DIR
                .get()
                .ok_or("TinyASR language packs are not available yet")?
                .join(pack);
            if !path.is_file() {
                return Err(format!("TinyASR language pack is missing: {pack}"));
            }
            let transcriber = Transcriber::open(&path, Device::Auto)?;
            if let Some(reason) = &transcriber.why_cpu {
                tracing::warn!("TinyASR runs on the CPU: {reason}");
            }
            Ok(Self { pack, transcriber })
        }

        pub fn status(&self) -> EngineStatus {
            EngineStatus {
                device: self.transcriber.device(),
                on_gpu: self.transcriber.on_gpu(),
            }
        }
    }

    /// Runs `work` on the engine for `language`. A failed engine is dropped, so the
    /// next recording starts from a clean load instead of a broken state.
    pub fn with_engine<T, S>(
        language: &str,
        work: impl FnOnce(&mut Transcriber) -> Result<T, String>,
        after: impl FnOnce(&Loaded) -> S,
    ) -> Result<(T, S), String> {
        let pack = pack_for(language)
            .ok_or_else(|| format!("TinyASR does not support the language: {language}"))?;
        let mut slot = ENGINE.lock().unwrap_or_else(|error| error.into_inner());
        let result = catch_unwind(AssertUnwindSafe(|| {
            if slot.as_ref().is_none_or(|loaded| loaded.pack != pack) {
                *slot = None;
                *slot = Some(Loaded::open(pack)?);
            }
            let loaded = slot.as_mut().ok_or("TinyASR is not loaded")?;
            let output = work(&mut loaded.transcriber)?;
            Ok((output, after(loaded)))
        }))
        .unwrap_or_else(|_| Err("TinyASR stopped unexpectedly".to_string()));
        if result.is_err() {
            *slot = None;
        }
        result
    }

    pub fn transcribe(pcm: &[u8], language: &str) -> Result<String, String> {
        let samples: Vec<i16> = pcm
            .chunks_exact(2)
            .map(|bytes| i16::from_le_bytes([bytes[0], bytes[1]]))
            .collect();
        with_engine(
            language,
            |engine| {
                let segments = engine.transcribe(Audio::I16(&samples), Some(language))?;
                Ok(join_segments(
                    segments.iter().map(|segment| segment.text.as_str()),
                    language,
                ))
            },
            |_| (),
        )
        .map(|(text, ())| text)
    }
}

#[cfg(not(windows))]
mod native {
    use super::*;

    const UNSUPPORTED: &str = "TinyASR is only available on Windows";

    pub struct Loaded;

    impl Loaded {
        pub fn status(&self) -> EngineStatus {
            EngineStatus {
                device: String::new(),
                on_gpu: false,
            }
        }
    }

    pub fn with_engine<T, S>(
        _language: &str,
        _work: impl FnOnce(&mut ()) -> Result<T, String>,
        _after: impl FnOnce(&Loaded) -> S,
    ) -> Result<(T, S), String> {
        Err(UNSUPPORTED.to_string())
    }

    pub fn transcribe(_pcm: &[u8], _language: &str) -> Result<String, String> {
        Err(UNSUPPORTED.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_are_joined_the_way_the_language_is_written() {
        let parts = [" 안녕하세요 ", "", "반갑습니다"];
        assert_eq!(
            join_segments(parts.into_iter(), "ko"),
            "안녕하세요 반갑습니다"
        );
        assert_eq!(
            join_segments(["今日は", "晴れです"].into_iter(), "ja"),
            "今日は晴れです"
        );
    }

    #[test]
    fn unsupported_languages_are_rejected_without_loading_anything() {
        assert!(prepare("fr").is_err());
        assert!(transcribe(&[0; 640], "multi").is_err());
    }
}
