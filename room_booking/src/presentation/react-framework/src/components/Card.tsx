import type { HTMLAttributes } from 'react'

/** Frosted-glass surface used for every block of content. */
export function Card({ className = '', ...props }: HTMLAttributes<HTMLElement>) {
  return <section className={`rounded-card border border-white/10 bg-white/6 p-6 ${className}`} {...props} />
}
