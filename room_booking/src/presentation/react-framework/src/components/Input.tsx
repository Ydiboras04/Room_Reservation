import type { InputHTMLAttributes } from 'react'

interface Props extends InputHTMLAttributes<HTMLInputElement> {
  label: string
}

export function Input({ label, className = '', ...props }: Props) {
  return (
    <label className={`flex flex-col gap-1.5 text-xs uppercase tracking-wider text-muted ${className}`}>
      {label}
      <input
        className="h-12 rounded-field border border-white/12 bg-white/4 px-4 text-[15px] font-medium normal-case tracking-normal text-fg outline-none focus:border-lilac"
        {...props}
      />
    </label>
  )
}
