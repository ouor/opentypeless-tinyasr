import { invoke } from '@tauri-apps/api/core'
import { useEffect, useState } from 'react'

export interface SttEngineStatus {
  device: string
  onGpu: boolean
}

export interface SttEngineState {
  status: SttEngineStatus | null
  error: string | null
}

/** Loads the recognizer for the saved language and reports where it runs. */
export function useSttEngine(language: string): SttEngineState {
  const [state, setState] = useState<SttEngineState>({ status: null, error: null })
  useEffect(() => {
    let active = true
    invoke<SttEngineStatus>('get_stt_engine_status')
      .then((status) => active && setState({ status, error: null }))
      .catch((error: unknown) => active && setState({ status: null, error: String(error) }))
    return () => {
      active = false
    }
  }, [language])
  return state
}
