import { useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import { Select } from '../../../../components/shared/Select'
import { LANGUAGES } from '../../lib/constants'
import { useAppStore } from '../../../../stores/appStore'
import { useSttEngine } from '../../../engine'
import { SttEngineLabel } from '../../../SttEngineLabel'

export function SttSetupStep() {
  const { t } = useTranslation()
  const language = useAppStore((state) => state.config.stt_language)
  const updateConfig = useAppStore((state) => state.updateConfig)
  const setSttTestStatus = useAppStore((state) => state.setSttTestStatus)
  const engine = useSttEngine(language)

  // Onboarding only moves on once speech recognition is known to work.
  useEffect(() => {
    setSttTestStatus(engine.error ? 'error' : engine.status ? 'success' : 'testing')
  }, [engine.error, engine.status, language, setSttTestStatus])

  return (
    <div className="space-y-5">
      <div>
        <div className="mb-2 text-[13px] font-medium text-text-secondary">
          {t('settings.sttLanguage')}
        </div>
        <Select
          aria-label={t('settings.sttLanguage')}
          value={language}
          options={LANGUAGES.map((item) => ({
            value: item.value,
            label: item.label ?? item.value,
          }))}
          onChange={(next) => updateConfig({ stt_language: next })}
        />
      </div>
      <SttEngineLabel {...engine} />
    </div>
  )
}
