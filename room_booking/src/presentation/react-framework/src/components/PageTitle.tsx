import type { ReactNode } from 'react'

export function PageTitle({ title, subtitle, children }: { title: string; subtitle: string; children?: ReactNode }) {
  return (
    <div className="flex flex-wrap items-end justify-between gap-4">
      <div className="flex flex-col gap-1.5">
        <h1 className="text-4xl font-semibold tracking-tight">{title}</h1>
        <p className="text-[15px] text-muted">{subtitle}</p>
      </div>
      {children}
    </div>
  )
}
