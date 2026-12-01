/** The glowing orb used as the app's logo. */
export function Logo({ size = 32 }: { size?: number }) {
  return (
    <span
      aria-hidden="true"
      className="block shrink-0 rounded-full bg-[radial-gradient(circle_at_30%_30%,#fff,var(--color-lilac)_45%,var(--color-mint))]"
      style={{ width: size, height: size }}
    />
  )
}
