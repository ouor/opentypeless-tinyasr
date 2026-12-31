import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { invoke } from '@tauri-apps/api/core'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { Onboarding } from '../../components/Onboarding'
import { LlmPane } from '../../components/Settings/LlmPane'
import { SttPane } from '../../components/Settings/SttPane'
import { isAppConfigSnapshot } from '../../lib/appConfigSnapshot'
import { mergeBackupSettings } from '../../lib/backup-settings'
import { LLM_PROVIDERS, STT_PROVIDERS } from '../../lib/constants'
import { useAppStore, type AppConfig } from '../../stores/appStore'
import '../../i18n'

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))

const initial = useAppStore.getState()
const forkConfig = {
  ...initial.config,
  stt_provider: 'tinyasr',
  stt_language: 'ko',
  llm_provider: 'openai-compatible',
  llm_base_url: 'https://api.deepseek.com/v1',
  llm_model: 'deepseek-chat',
} as unknown as AppConfig

let engine: () => Promise<unknown>

beforeEach(() => {
  engine = () => Promise.resolve({ device: 'NVIDIA GeForce RTX 3090', onGpu: true })
  useAppStore.setState({ ...initial, config: forkConfig }, true)
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === 'get_stt_engine_status') return engine()
    if (command === 'get_stt_recording_capability') {
      const { mode, customSeconds } = args as { mode: string; customSeconds: number }
      return {
        capability: { recommendedMaxSeconds: 600, hardMaxSeconds: 3600 },
        mode,
        requestedSeconds: customSeconds,
        effectiveMaxSeconds: mode === 'auto' ? 600 : customSeconds,
      }
    }
    if (command === 'save_onboarding_config') return (args as { config: AppConfig }).config
    return null
  })
})
afterEach(cleanup)

it('offers one recognizer and two language model providers', () => {
  expect(STT_PROVIDERS.map((item) => item.value)).toEqual(['tinyasr'])
  expect(LLM_PROVIDERS.map((item) => item.value)).toEqual(['openai-compatible', 'claude'])
})

it('accepts the settings the app stores and rejects removed providers', () => {
  expect(isAppConfigSnapshot(forkConfig)).toBe(true)
  expect(isAppConfigSnapshot({ ...forkConfig, stt_provider: 'deepgram' })).toBe(false)
  expect(isAppConfigSnapshot({ ...forkConfig, llm_provider: 'deepseek' })).toBe(false)
})

it('shows where the recognizer runs and only its languages', async () => {
  render(<SttPane grouped />)
  expect(await screen.findByText('NVIDIA GeForce RTX 3090')).toBeTruthy()
  fireEvent.click(screen.getByRole('combobox', { name: /language/i }))
  expect(screen.getAllByRole('option').map((option) => option.textContent)).toEqual([
    '한국어',
    'English',
    '日本語',
    '中文',
    'Русский',
    'Українська',
  ])
})

it('shows why the recognizer cannot be used', async () => {
  engine = () => Promise.reject('TinyASR language pack is missing: ko.tzf')
  render(<SttPane grouped />)
  expect((await screen.findByRole('alert')).textContent).toContain('ko.tzf')
})

it('switching the language model provider fills in its address', async () => {
  render(<LlmPane grouped />)
  const provider = screen.getAllByRole('combobox')[0]
  fireEvent.click(provider)
  expect(screen.getAllByRole('option').map((option) => option.textContent)).toEqual([
    'OpenAI Compatible',
    'Claude',
  ])
  fireEvent.click(screen.getByRole('option', { name: 'Claude' }))
  await waitFor(() => {
    expect(useAppStore.getState().config).toMatchObject({
      llm_provider: 'claude',
      llm_base_url: 'https://api.anthropic.com/v1',
      llm_model: 'claude-haiku-5-5',
    })
  })
})

it.each([
  [ACCOUNT_TO_SPEECH(), 3],
  [SPEECH_TO_ACCOUNT(), 1],
])('onboarding passes through the removed mode step (%j)', async ([from, to], expected) => {
  act(() => useAppStore.getState().setOnboardingStep(from))
  render(<Onboarding />)
  act(() => useAppStore.getState().setOnboardingStep(to))
  await waitFor(() => expect(useAppStore.getState().onboardingStep).toBe(expected))
  expect(useAppStore.getState().onboardingMode).toBe('byok')
})

function ACCOUNT_TO_SPEECH(): [number, number] {
  return [1, 2]
}
function SPEECH_TO_ACCOUNT(): [number, number] {
  return [3, 2]
}

it('onboarding continues only when the recognizer works', async () => {
  let fail = true
  engine = () =>
    fail ? Promise.reject('broken') : Promise.resolve({ device: 'CPU', onGpu: false })
  act(() => useAppStore.getState().setOnboardingStep(3))
  const view = render(<Onboarding />)
  await waitFor(() => expect(useAppStore.getState().sttTestStatus).toBe('error'))
  view.unmount()
  fail = false
  render(<Onboarding />)
  await waitFor(() => expect(useAppStore.getState().sttTestStatus).toBe('success'))
})

it('a backup from another provider keeps its endpoint and never touches speech settings', () => {
  const merged = mergeBackupSettings({ ...forkConfig, llm_provider: 'claude' } as AppConfig, {
    stt_provider: 'groq-whisper',
    stt_language: 'multi',
    llm_provider: 'groq',
    llm_base_url: 'https://api.groq.com/openai/v1',
    llm_model: 'llama-3.3-70b-versatile',
  })
  expect(merged).toMatchObject({
    stt_provider: 'tinyasr',
    stt_language: 'ko',
    llm_provider: 'openai-compatible',
    llm_base_url: 'https://api.groq.com/openai/v1',
    llm_model: 'llama-3.3-70b-versatile',
  })
})

it('a backup made with the upstream cloud falls back to the default endpoint', () => {
  const merged = mergeBackupSettings(forkConfig, { llm_provider: 'cloud', llm_model: 'default' })
  expect(merged).toMatchObject({
    llm_provider: 'openai-compatible',
    llm_base_url: 'https://api.openai.com/v1',
    llm_model: 'gpt-6-luna',
  })
})
