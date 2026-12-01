import type { TextareaHTMLAttributes } from 'react'

interface Props extends TextareaHTMLAttributes<HTMLTextAreaElement> {
  label: string
}

export function TextArea({ label, className = '', ...props }: Props) {
  return (
    <label className={`flex flex-col gap-1.5 text-xs uppercase tracking-wider text-muted ${className}`}>
      {label}
      <textarea
        rows={3}
        className="resize-y rounded-field border border-white/12 bg-white/4 px-4 py-3 text-[15px] font-medium normal-case tracking-normal text-fg outline-none placeholder:text-muted/70 focus:border-lilac"
        {...props}
      />
    </label>
  )
}
