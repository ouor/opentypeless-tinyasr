import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { SettingsRow } from '../../../../components/Settings/shared/SettingsRow'
import { Select } from '../../../../components/shared/Select'
import { LANGUAGES } from '../../lib/constants'
import { getSttRecordingCapability, type ResolvedSttRecordingLimit } from '../../../../lib/tauri'
import { useAppStore } from '../../../../stores/appStore'
import { useSttEngine } from '../../../engine'
import { SttEngineLabel } from '../../../SttEngineLabel'

const DURATIONS = [30, 60, 120, 300, 600, 1800, 3600]

export function SttPane(_props: { grouped?: boolean }) {
  const { t } = useTranslation()
  const config = useAppStore((state) => state.config)
  const savedLanguage = useAppStore((state) => state.savedConfig?.stt_language)
  const updateConfig = useAppStore((state) => state.updateConfig)
  const engine = useSttEngine(savedLanguage ?? config.stt_language)
  const [limit, setLimit] = useState<ResolvedSttRecordingLimit | null>(null)
  const { recording_limit_mode: mode, custom_recording_limit_seconds: seconds } = config

  useEffect(() => {
    let active = true
    getSttRecordingCapability(config.stt_provider, mode, seconds)
      .then((next) => active && setLimit(next))
      .catch(() => active && setLimit(null))
    return () => {
      active = false
    }
  }, [config.stt_provider, mode, seconds])

  const duration = (value: number) => {
    if (value === 60) return t('recordingLimits.durationMinute', { count: 1 })
    if (value % 60 === 0) return t('recordingLimits.durationMinutes', { count: value / 60 })
    return t('recordingLimits.durationSeconds', { count: value })
  }
  const custom = limit && mode === 'custom' ? limit.effectiveMaxSeconds : null
  const durations =
    custom && !DURATIONS.includes(custom)
      ? [...DURATIONS, custom].sort((left, right) => left - right)
      : DURATIONS

  return (
    <div>
      <SettingsRow title={t('settings.provider')}>
        <SttEngineLabel {...engine} />
      </SettingsRow>
      <SettingsRow title={t('settings.sttLanguage')}>
        <Select
          aria-label={t('settings.sttLanguage')}
          value={config.stt_language}
          options={LANGUAGES.map((item) => ({
            value: item.value,
            label: item.label ?? item.value,
          }))}
          onChange={(next) => updateConfig({ stt_language: next })}
        />
      </SettingsRow>
      <SettingsRow title={t('settings.maxRecordingDuration')}>
        {limit && (
          <Select
            aria-label={t('settings.maxRecordingDuration')}
            value={custom ? String(custom) : 'auto'}
            options={[
              {
                value: 'auto',
                label: t('recordingLimits.auto', {
                  duration: duration(limit.capability.recommendedMaxSeconds),
                }),
              },
              ...durations
                .filter((value) => value <= limit.capability.hardMaxSeconds)
                .map((value) => ({ value: String(value), label: duration(value) })),
            ]}
            onChange={(next) =>
              updateConfig(
                next === 'auto'
                  ? { recording_limit_mode: 'auto' }
                  : {
                      recording_limit_mode: 'custom',
                      custom_recording_limit_seconds: Number(next),
                    },
              )
            }
          />
        )}
      </SettingsRow>
    </div>
  )
}
