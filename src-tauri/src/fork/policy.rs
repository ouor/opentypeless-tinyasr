//! Narrows upstream settings to what this fork supports.

use super::{engine, CLAUDE, OPENAI_COMPATIBLE, TINYASR};
use crate::credentials::{CredentialSecretReader, CredentialVault, SystemCredentialVault};
use crate::storage::AppConfig;

const OPENAI_BASE_URL: &str = "https://api.openai.com/v1";
const OPENAI_MODEL: &str = "gpt-6-luna";

pub fn new_install_default() -> AppConfig {
    let mut config = AppConfig::new_install_default();
    use_default_llm(&mut config);
    apply_stt(&mut config);
    config
}

/// Returns whether anything changed. Afterwards the settings only name providers that the
/// renderer accepts; it rejects the whole configuration otherwise.
pub fn apply(config: &mut AppConfig) -> bool {
    let stt_changed = apply_stt(config);
    apply_llm(config, &SystemCredentialVault) || stt_changed
}

fn apply_stt(config: &mut AppConfig) -> bool {
    let mut changed = false;
    if engine::pack_for(&config.stt_language).is_none() {
        let ui_language = config.ui_language.clone();
        config.stt_language = if engine::pack_for(&ui_language).is_some() {
            ui_language
        } else {
            "en".to_string()
        };
        changed = true;
    }
    if config.stt_provider != TINYASR {
        config.stt_provider = TINYASR.to_string();
        config.recompute_recording_limit_mirror();
        changed = true;
    }
    changed
}

fn use_default_llm(config: &mut AppConfig) {
    config.llm_provider = OPENAI_COMPATIBLE.to_string();
    config.llm_base_url = OPENAI_BASE_URL.to_string();
    config.llm_model = OPENAI_MODEL.to_string();
}

/// Every former provider except Claude and the upstream cloud already spoke the OpenAI
/// protocol: its address and model stay, and its key moves along with them.
fn apply_llm<V: CredentialVault + CredentialSecretReader>(
    config: &mut AppConfig,
    vault: &V,
) -> bool {
    let previous = config.llm_provider.clone();
    if previous == OPENAI_COMPATIBLE || previous == CLAUDE {
        return false;
    }
    if previous == "cloud" || config.llm_base_url.trim().is_empty() {
        use_default_llm(config);
        return true;
    }
    if let Err(error) = copy_llm_key(&previous, vault) {
        tracing::warn!("The API key of {previous} has to be entered again: {error}");
    }
    config.llm_provider = OPENAI_COMPATIBLE.to_string();
    true
}

fn copy_llm_key<V: CredentialVault + CredentialSecretReader>(
    from: &str,
    vault: &V,
) -> anyhow::Result<()> {
    match vault.get_secret("llm", from)? {
        Some(secret) if !secret.trim().is_empty() => {
            vault.set_secret("llm", OPENAI_COMPATIBLE, &secret)
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemoryVault {
        secrets: RefCell<HashMap<String, String>>,
        locked: bool,
    }

    impl MemoryVault {
        fn put(&self, account: &str, secret: &str) {
            self.secrets
                .borrow_mut()
                .insert(account.to_string(), secret.to_string());
        }

        fn read(&self, account: &str) -> Option<String> {
            self.secrets.borrow().get(account).cloned()
        }
    }

    impl CredentialVault for MemoryVault {
        fn set_secret(&self, namespace: &str, provider: &str, secret: &str) -> anyhow::Result<()> {
            self.put(&format!("{namespace}/{provider}"), secret);
            Ok(())
        }
    }

    impl CredentialSecretReader for MemoryVault {
        fn get_secret(&self, namespace: &str, provider: &str) -> anyhow::Result<Option<String>> {
            anyhow::ensure!(!self.locked, "locked");
            Ok(self.read(&format!("{namespace}/{provider}")))
        }
    }

    fn stored(provider: &str, base_url: &str, model: &str) -> AppConfig {
        AppConfig {
            llm_provider: provider.to_string(),
            llm_base_url: base_url.to_string(),
            llm_model: model.to_string(),
            ..AppConfig::default()
        }
    }

    #[test]
    fn a_former_provider_keeps_its_address_model_and_key() {
        let vault = MemoryVault::default();
        vault.put("llm/deepseek", "deepseek-key");
        let mut config = stored("deepseek", "https://api.deepseek.com/v1", "deepseek-chat");
        assert!(apply_llm(&mut config, &vault));
        assert_eq!(config.llm_provider, OPENAI_COMPATIBLE);
        assert_eq!(config.llm_base_url, "https://api.deepseek.com/v1");
        assert_eq!(config.llm_model, "deepseek-chat");
        assert_eq!(
            vault.read("llm/openai-compatible").as_deref(),
            Some("deepseek-key")
        );
        assert_eq!(vault.read("llm/deepseek").as_deref(), Some("deepseek-key"));
        assert!(!apply_llm(&mut config, &vault));
    }

    #[test]
    fn claude_is_left_alone() {
        let vault = MemoryVault::default();
        let mut config = stored("claude", "https://api.anthropic.com/v1", "claude-haiku-5-5");
        assert!(!apply_llm(&mut config, &vault));
        assert_eq!(config.llm_provider, CLAUDE);
    }

    #[test]
    fn the_upstream_cloud_becomes_the_default_endpoint() {
        let vault = MemoryVault::default();
        let mut config = stored("cloud", "https://www.opentypeless.com/api/proxy", "default");
        assert!(apply_llm(&mut config, &vault));
        assert_eq!(config.llm_base_url, OPENAI_BASE_URL);
        assert_eq!(config.llm_model, OPENAI_MODEL);
    }

    #[test]
    fn an_unreadable_vault_still_leaves_usable_settings() {
        let vault = MemoryVault {
            locked: true,
            ..MemoryVault::default()
        };
        let mut config = stored("deepseek", "https://api.deepseek.com/v1", "deepseek-chat");
        assert!(apply_llm(&mut config, &vault));
        assert_eq!(config.llm_provider, OPENAI_COMPATIBLE);
        assert_eq!(config.llm_base_url, "https://api.deepseek.com/v1");
    }

    #[test]
    fn speech_settings_become_tinyasr_with_a_supported_language() {
        for (language, ui_language, expected) in [
            ("ko", "en", "ko"),
            ("multi", "ko", "ko"),
            ("fr", "ja", "ja"),
            ("multi", "de", "en"),
        ] {
            let mut config = AppConfig {
                stt_provider: "groq-whisper".to_string(),
                stt_language: language.to_string(),
                ui_language: ui_language.to_string(),
                ..AppConfig::default()
            };
            assert!(apply_stt(&mut config));
            assert_eq!(config.stt_provider, TINYASR);
            assert_eq!(config.stt_language, expected);
            assert_eq!(config.max_recording_seconds, 600);
            assert!(!apply_stt(&mut config));
        }
    }

    #[test]
    fn a_new_install_needs_no_further_changes() {
        let mut config = new_install_default();
        assert_eq!(config.llm_provider, OPENAI_COMPATIBLE);
        assert!(!apply_stt(&mut config));
        assert!(!apply_llm(&mut config, &MemoryVault::default()));
    }
}
