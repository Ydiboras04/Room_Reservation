import { Link, Outlet, useLocation } from 'react-router'
import { Card } from '../components/Card'
import { useAuth } from '../hooks/useAuth'
import { useOffline } from '../hooks/useOffline'

/** Pages that act as a user (the API needs X-User-Id): ask to log in instead of blocking the app. */
export function ProfileRequired() {
  const { user } = useAuth()
  const offline = useOffline()
  const { pathname } = useLocation()
  if (user) return <Outlet />

  return (
    <Card className="flex flex-col items-center gap-4 p-10 text-center">
      <h1 className="text-2xl font-semibold">Connexion requise</h1>
      <p className="text-[15px] text-muted">
        {offline
          ? 'Cette page agit en votre nom. Choisissez un profil de test en haut à droite.'
          : 'Cette page agit en votre nom. Connectez-vous pour continuer.'}
      </p>
      {!offline && (
        <Link
          to={`/login?from=${encodeURIComponent(pathname)}`}
          className="flex h-11 items-center rounded-full bg-lilac px-5 text-sm font-semibold text-ink hover:brightness-110"
        >
          Se connecter
        </Link>
      )}
    </Card>
  )
}
