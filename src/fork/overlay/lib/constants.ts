import {
  LANGUAGES as UPSTREAM_LANGUAGES,
  LLM_DEFAULT_CONFIG as UPSTREAM,
} from '../../../lib/constants'

export * from '../../../lib/constants'
export { LLM_PROVIDERS as UPSTREAM_LLM_PROVIDERS } from '../../../lib/constants'

export const STT_PROVIDERS: { value: string; labelKey: string }[] = [
  { value: 'tinyasr', labelKey: 'TinyASR' },
]
export const ONBOARDING_STT_PROVIDERS = STT_PROVIDERS

export const LLM_PROVIDERS: { value: string; labelKey: string }[] = [
  { value: 'openai-compatible', labelKey: 'OpenAI Compatible' },
  { value: 'claude', labelKey: 'Claude' },
]
export const ONBOARDING_LLM_PROVIDERS = LLM_PROVIDERS

export const LLM_DEFAULT_CONFIG: Record<string, { baseUrl: string; model: string }> = {
  'openai-compatible': UPSTREAM.openai,
  claude: { baseUrl: UPSTREAM.claude.baseUrl, model: 'claude-haiku-5-5' },
}

const STT_LANGUAGES = ['ko', 'en', 'ja', 'zh', 'ru', 'uk']
const languageLabels = new Map(UPSTREAM_LANGUAGES.map((item) => [item.value, item.label]))
languageLabels.set('uk', 'Українська')

export const LANGUAGES: { value: string; label?: string; labelKey?: string }[] = STT_LANGUAGES.map(
  (value) => ({ value, label: languageLabels.get(value) ?? value }),
)
