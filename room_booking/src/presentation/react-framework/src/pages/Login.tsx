import { useState, type FormEvent } from 'react'
import { Link, Navigate, useNavigate, useSearchParams } from 'react-router'
import { Alert } from '../components/Alert'
import { Button } from '../components/Button'
import { Glow } from '../components/Glow'
import { Input } from '../components/Input'
import { Logo } from '../components/Logo'
import { useAuth } from '../hooks/useAuth'
import { getUsers } from '../services'
import type { User } from '../services/types'

const HOME = { applicant: '/rooms', responsible: '/requests' }

/*
 * No password yet: the backend has no authentication (it trusts the X-User-Id header).
 * The identifier is checked against the list of users; a password field comes with real auth.
 */
export function Login() {
  const { user, login } = useAuth()
  const navigate = useNavigate()
  const [params] = useSearchParams()
  const [identifier, setIdentifier] = useState('')
  const [checking, setChecking] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const goTo = (u: User) => params.get('from') ?? HOME[u.role]

  if (user) return <Navigate to={goTo(user)} replace />

  const submit = async (e: FormEvent) => {
    e.preventDefault()
    setChecking(true)
    setError(null)
    try {
      const wanted = identifier.trim().toLowerCase()
      const found = (await getUsers()).find((u) => u.id.toLowerCase() === wanted || u.name.toLowerCase() === wanted)
      if (!found) {
        setError('Identifiant inconnu.')
        return
      }
      login(found)
      navigate(goTo(found), { replace: true })
    } catch (err) {
      setError((err as Error).message)
    } finally {
      setChecking(false)
    }
  }

  return (
    <div className="flex min-h-svh items-center justify-center px-4 py-12">
      <Glow />
      <div className="flex w-full max-w-md flex-col items-center gap-8 text-center">
        <Logo size={72} />
        <div className="flex flex-col gap-2">
          <h1 className="text-4xl font-semibold tracking-tight">Bonjour.</h1>
          <p className="text-[15px] text-muted">Connectez-vous pour réserver une salle ou suivre vos demandes.</p>
        </div>

        <form onSubmit={submit} className="flex w-full flex-col gap-4 text-left">
          <Input
            label="Identifiant"
            required
            autoFocus
            autoComplete="username"
            placeholder="Ex. : A-001"
            value={identifier}
            onChange={(e) => setIdentifier(e.target.value)}
          />
          {error && <Alert tone="rose" title="Connexion impossible">{error}</Alert>}
          <Button type="submit" disabled={checking} className="h-13 text-base">
            {checking ? 'Vérification…' : 'Se connecter'}
          </Button>
        </form>

        <p className="text-xs text-muted">
          Comptes de test : A-001 (Alice), A-002 (Bob), RESP-001 (Responsable).
        </p>
        <Link to="/rooms" className="text-sm text-lilac hover:underline">
          Continuer sans compte : voir les salles
        </Link>
      </div>
    </div>
  )
}
