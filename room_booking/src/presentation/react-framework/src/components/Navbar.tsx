import { Link, NavLink, useLocation, useNavigate } from 'react-router'
import { useAuth } from '../hooks/useAuth'
import type { User } from '../services/types'
import { Logo } from './Logo'

const LINKS = {
  applicant: [
    { to: '/rooms', label: 'Salles' },
    { to: '/book', label: 'Réserver' },
    { to: '/my-bookings', label: 'Mes réservations' },
  ],
  responsible: [
    { to: '/rooms', label: 'Salles' },
    { to: '/requests', label: 'Réservations' },
  ],
}

export function Navbar() {
  const { user } = useAuth()

  return (
    <header className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-4 px-4 py-6">
      <div className="flex items-center gap-3">
        <Logo />
        <span className="text-lg font-bold tracking-tight">Salles</span>
      </div>

      <nav className="flex flex-wrap gap-1 rounded-full border border-white/10 bg-white/6 p-1">
        {LINKS[user?.role ?? 'applicant'].map((link) => (
          <NavLink
            key={link.to}
            to={link.to}
            className={({ isActive }) =>
              `rounded-full px-4 py-2.5 text-sm font-semibold transition ${isActive ? 'bg-fg text-ink' : 'text-fg hover:bg-white/8'}`
            }
          >
            {link.label}
          </NavLink>
        ))}
      </nav>

      <Account user={user} />
    </header>
  )
}

function Account({ user }: { user: User | null }) {
  const { logout } = useAuth()
  const navigate = useNavigate()
  const { pathname } = useLocation()

  if (!user) {
    return (
      <Link
        to={`/login?from=${encodeURIComponent(pathname)}`}
        className="flex h-11 items-center rounded-full bg-lilac px-5 text-sm font-semibold text-ink hover:brightness-110"
      >
        Se connecter
      </Link>
    )
  }

  return (
    <div className="flex items-center gap-3 text-sm">
      <span aria-hidden="true" className="flex size-9 items-center justify-center rounded-full bg-lilac font-bold text-ink">
        {user.name[0]}
      </span>
      {user.name}
      <button
        type="button"
        onClick={() => {
          logout()
          navigate('/rooms')
        }}
        className="cursor-pointer text-[13px] text-lilac hover:underline"
      >
        Se déconnecter
      </button>
    </div>
  )
}
