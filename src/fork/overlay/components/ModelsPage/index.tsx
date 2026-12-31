import { AudioLines } from 'lucide-react'
import { useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import { PageContainer, PageHeader } from '../../../../components/shared/Page'
import { LlmPane } from '../../../../components/Settings/LlmPane'
import { SettingsSection } from '../../../../components/Settings/shared/SettingsRow'
import { useAutoSaveConfig } from '../../../../components/Settings/shared/useAutoSaveConfig'
import { useAppStore } from '../../../../stores/appStore'
import { SttPane } from '../Settings/SttPane'

/** Upstream's page without the offer for its cloud models. */
export function ModelsPage() {
  const { t } = useTranslation()
  useAutoSaveConfig()

  useEffect(() => {
    const { config, savedConfig, setSavedConfig } = useAppStore.getState()
    if (savedConfig === null) setSavedConfig(config)
  }, [])

  return (
    <PageContainer>
      <div className="models-config max-w-[900px]">
        <PageHeader title={t('nav.models')} />
        <SettingsSection icon={AudioLines} title={t('settings.speechRecognition')}>
          <SttPane grouped />
        </SettingsSection>
        <LlmPane grouped />
      </div>
    </PageContainer>
  )
}
