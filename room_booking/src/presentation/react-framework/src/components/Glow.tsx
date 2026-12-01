/** Soft lilac/mint light behind the page content. */
export function Glow() {
  return (
    <div aria-hidden="true" className="pointer-events-none fixed inset-0 -z-10 overflow-hidden">
      <div className="absolute -right-48 -top-64 size-160 rounded-full bg-[radial-gradient(circle,rgb(184_166_255/0.32),transparent_65%)]" />
      <div className="absolute -bottom-56 -left-48 size-130 rounded-full bg-[radial-gradient(circle,rgb(127_227_207/0.2),transparent_65%)]" />
    </div>
  )
}
