import { Outlet } from 'react-router'
import { Glow } from '../components/Glow'
import { Navbar } from '../components/Navbar'
import { useAuth } from '../hooks/useAuth'
import { useOffline } from '../hooks/useOffline'

/** Wrapper of every page: background, navbar, content. No profile required. */
export function MainLayout() {
  const { user } = useAuth()
  const offline = useOffline()

  return (
    <>
      <Glow />
      {offline && (
        <div role="status" className="border-b border-amber/30 bg-amber/10 px-4 py-2.5 text-center text-sm text-amber">
          Mode démo : l'API est injoignable, les données affichées sont des données de test en mémoire (perdues au
          rechargement).
        </div>
      )}
      <Navbar />
      <main className="mx-auto flex max-w-6xl flex-col gap-7 px-4 pt-6 pb-16">
        {/* `key`: switching profile reloads the page's data for the new user. */}
        <Outlet key={user?.id ?? 'visitor'} />
      </main>
    </>
  )
}
