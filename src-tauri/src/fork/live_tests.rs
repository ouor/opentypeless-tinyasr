//! Runs against real services and recordings. Ignored unless asked for:
//! `cargo test --lib fork::live_tests -- --ignored --nocapture`

use super::*;
use crate::llm::{LlmConfig, PolishRequest};

/// LIVE_LLM_PROVIDER, LIVE_LLM_BASE_URL, LIVE_LLM_MODEL and LIVE_LLM_KEY_ENV (the name of the
/// environment variable that holds the key) select the service.
#[tokio::test]
#[ignore = "calls a real language model"]
async fn polishes_with_a_real_language_model() {
    let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
    let provider = var("LIVE_LLM_PROVIDER");
    assert!([OPENAI_COMPATIBLE, CLAUDE].contains(&provider.as_str()));
    let config = LlmConfig {
        provider: provider.clone(),
        api_key: var(&var("LIVE_LLM_KEY_ENV")),
        model: var("LIVE_LLM_MODEL"),
        base_url: var("LIVE_LLM_BASE_URL"),
        max_tokens: 1024,
        temperature: 0.3,
    };
    let request = PolishRequest {
        preferred_language: "ko".to_string(),
        personal_style_prompt: String::new(),
        language_variants: Default::default(),
        raw_text: "어 그 내일 음 오후 세 시에 회의실에서 보자 아니 네 시에".to_string(),
        context: crate::app_detector::types::ContextProfile::general_native().summary(),
        dictionary: Vec::new(),
        correction_rules: Vec::new(),
        polish_style: "clean".to_string(),
        mapped_scene_prompt: String::new(),
        active_scene_prompt: String::new(),
        polish_custom_prompt: String::new(),
        translate_enabled: false,
        target_lang: String::new(),
        selected_text: None,
        operation_id: None,
        voice_intent: crate::voice_intent::VoiceIntent {
            kind: crate::voice_intent::VoiceIntentKind::DictateInsert,
            placement: crate::voice_intent::VoiceOutputPlacement::InsertAtCursor,
            confidence: 1.0,
            search_provider: None,
            payload: None,
            grammar_locale: None,
            fallback_reason: None,
        },
    };
    let polished = crate::llm::create_provider(&provider, None)
        .polish(&config, &request, None)
        .await
        .unwrap()
        .polished_text;
    println!("{provider}: {polished}");
    assert!(polished.contains("회의실"));
}

/// TINYASR_TEST_PACKS is the pack folder, TINYASR_TEST_WAVS a folder of Korean 16 kHz WAVs.
#[cfg(windows)]
#[tokio::test]
#[ignore = "needs language packs and local recordings"]
async fn transcribes_real_recordings() {
    use crate::stt::SttConfig;

    engine::set_pack_dir(std::env::var_os("TINYASR_TEST_PACKS").unwrap().into());
    let mut files: Vec<_> = std::fs::read_dir(std::env::var_os("TINYASR_TEST_WAVS").unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "wav"))
        .collect();
    files.sort();
    assert!(!files.is_empty());
    for language in ["ja", "zh", "en", "ko"] {
        println!("{language}: {:?}", engine::prepare(language).unwrap());
    }
    let config = SttConfig {
        language: Some("ko".to_string()),
        ..SttConfig::default()
    };
    for path in files {
        let wav = std::fs::read(&path).unwrap();
        let pcm = crate::audio::archive::decode_archive_wav(&wav).unwrap();
        let mut provider = crate::stt::create_provider(TINYASR, None, None).unwrap();
        provider.connect(&config).await.unwrap();
        for chunk in pcm.chunks(3_200) {
            provider.send_audio(chunk).await.unwrap();
        }
        let started = std::time::Instant::now();
        let text = provider.disconnect().await.unwrap().unwrap_or_default();
        println!(
            "{}\t{}\t{text}",
            path.file_stem().unwrap().to_string_lossy(),
            started.elapsed().as_millis()
        );
    }
}
