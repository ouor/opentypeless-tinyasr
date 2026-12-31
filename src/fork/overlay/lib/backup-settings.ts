import type { AppConfig } from '../../../stores/appStore'
import { mergeBackupSettings as mergeUpstream } from '../../../lib/backup-settings'
import { LANGUAGES, LLM_DEFAULT_CONFIG, LLM_PROVIDERS, UPSTREAM_LLM_PROVIDERS } from './constants'

export * from '../../../lib/backup-settings'

const has = (list: { value: string }[], value: unknown) => list.some((item) => item.value === value)

/** Backups made with other providers keep their endpoint and model, like settings on disk do. */
function narrow(backup: Record<string, unknown>): Record<string, unknown> {
  const next = { ...backup }
  if (!has(LANGUAGES, next.stt_language)) delete next.stt_language
  if (!has(LLM_PROVIDERS, next.llm_provider)) {
    if (next.llm_provider === 'cloud') {
      next.llm_base_url = LLM_DEFAULT_CONFIG['openai-compatible'].baseUrl
      next.llm_model = LLM_DEFAULT_CONFIG['openai-compatible'].model
    }
    if (has(UPSTREAM_LLM_PROVIDERS, next.llm_provider)) {
      next.llm_provider = 'openai-compatible'
    } else {
      delete next.llm_provider
      delete next.llm_base_url
      delete next.llm_model
    }
  }
  return next
}

export function mergeBackupSettings(current: AppConfig, backup: unknown): AppConfig {
  const isObject = backup !== null && typeof backup === 'object' && !Array.isArray(backup)
  return mergeUpstream(current, isObject ? narrow(backup as Record<string, unknown>) : backup)
}
