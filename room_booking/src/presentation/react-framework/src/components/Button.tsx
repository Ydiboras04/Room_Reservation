import type { ButtonHTMLAttributes } from 'react'

const VARIANTS = {
  primary: 'bg-lilac text-ink',
  success: 'bg-mint text-ink',
  secondary: 'border border-white/15 bg-white/6 text-fg',
  danger: 'border border-rose/40 bg-rose/10 text-rose',
}

interface Props extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: keyof typeof VARIANTS
}

export function Button({ variant = 'primary', className = '', ...props }: Props) {
  return (
    <button
      type="button"
      className={`h-11 cursor-pointer rounded-full px-5 text-sm font-semibold transition hover:brightness-110 disabled:cursor-not-allowed disabled:opacity-50 ${VARIANTS[variant]} ${className}`}
      {...props}
    />
  )
}
