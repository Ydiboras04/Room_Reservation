import type { ReactNode } from 'react'

const TONES = {
  mint: 'border-mint/35 bg-mint/10 [&_h2]:text-mint',
  amber: 'border-amber/35 bg-amber/10 [&_h2]:text-amber',
  rose: 'border-rose/35 bg-rose/10 [&_h2]:text-rose',
}

interface Props {
  tone: keyof typeof TONES
  title: string
  children?: ReactNode
}

export function Alert({ tone, title, children }: Props) {
  return (
    <div role={tone === 'rose' ? 'alert' : 'status'} className={`flex flex-col gap-3 rounded-card border p-6 ${TONES[tone]}`}>
      <h2 className="text-lg font-semibold">{title}</h2>
      {children && <div className="text-sm leading-relaxed">{children}</div>}
    </div>
  )
}
