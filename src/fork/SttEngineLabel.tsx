import type { SttEngineState } from './engine'

export function SttEngineLabel({ status, error }: SttEngineState) {
  return (
    <div className="flex min-h-10 flex-col justify-center text-[14px] leading-5">
      <span className="text-text-primary">TinyASR</span>
      {error ? (
        <span role="alert" className="text-[12px] text-error">
          {error}
        </span>
      ) : (
        <span className="text-[12px] text-text-tertiary">{status?.device ?? '…'}</span>
      )}
    </div>
  )
}
