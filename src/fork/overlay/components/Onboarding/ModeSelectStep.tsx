import { useLayoutEffect } from 'react'
import { useAppStore } from '../../../../stores/appStore'

const ACCOUNT = 1
const SPEECH = 3

let previousStep = 0
useAppStore.subscribe((state, before) => {
  if (state.onboardingStep !== before.onboardingStep) previousStep = before.onboardingStep
})

/** There is no cloud mode to choose, so this step passes through in either direction. */
export function ModeSelectStep() {
  const setStep = useAppStore((state) => state.setOnboardingStep)
  const setMode = useAppStore((state) => state.setOnboardingMode)
  useLayoutEffect(() => {
    const back = previousStep >= SPEECH
    setMode('byok')
    setStep(back ? ACCOUNT : SPEECH)
  }, [setMode, setStep])
  return null
}
