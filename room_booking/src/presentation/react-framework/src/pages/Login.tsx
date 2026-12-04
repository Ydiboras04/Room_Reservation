import { useState, type FormEvent } from 'react'
import { Link, Navigate, useNavigate, useSearchParams } from 'react-router'
import { Alert } from '../components/Alert'
import { Button } from '../components/Button'
import { Glow } from '../components/Glow'
import { Input } from '../components/Input'
import { Logo } from '../components/Logo'
import { useAuth } from '../hooks/useAuth'
import { login as loginRequest } from '../services'
import type { User } from '../services/types'
import { DEMO_ACCOUNTS, DEMO_PASSWORD } from '../utils/constants'

const HOME = { applicant: '/rooms', responsible: '/requests' }

/*
 * Email + password, checked by the API (POST /auth/login), which returns a JWT.
 * If the API is unreachable, the demo accounts still work with the test data (memory adapter).
 */
export function Login() {
  const { user, login } = useAuth()
  const navigate = useNavigate()
  const [params] = useSearchParams()
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [checking, setChecking] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const goTo = (u: User) => params.get('from') ?? HOME[u.role]

  if (user) return <Navigate to={goTo(user)} replace />

  const submit = async (e: FormEvent) => {
    e.preventDefault()
    setChecking(true)
    setError(null)
    try {
      const session = await loginRequest(email, password)
      login(session)
      navigate(goTo(session.user), { replace: true })
    } catch (err) {
      setError((err as Error).message)
      setPassword('')
    } finally {
      setChecking(false)
    }
  }

  const fillDemo = (demoEmail: string) => {
    setEmail(demoEmail)
    setPassword(DEMO_PASSWORD)
    setError(null)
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
            label="Email"
            type="email"
            required
            autoFocus
            autoComplete="username"
            placeholder="vous@example.com"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
          />
          <Input
            label="Mot de passe"
            type="password"
            required
            autoComplete="current-password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
          />
          {error && <Alert tone="rose" title="Connexion impossible">{error}</Alert>}
          <Button type="submit" disabled={checking} className="h-13 text-base">
            {checking ? 'Vérification…' : 'Se connecter'}
          </Button>
        </form>

        <div className="flex flex-col gap-2 text-xs text-muted">
          Comptes de démonstration (mot de passe {DEMO_PASSWORD}) :
          <div className="flex flex-wrap justify-center gap-2">
            {DEMO_ACCOUNTS.map((account) => (
              <button
                key={account.email}
                type="button"
                onClick={() => fillDemo(account.email)}
                className="cursor-pointer rounded-full border border-white/12 px-3 py-1.5 text-fg hover:border-lilac"
              >
                {account.label}
              </button>
            ))}
          </div>
        </div>
        <Link to="/rooms" className="text-sm text-lilac hover:underline">
          Continuer sans compte : voir les salles
        </Link>
      </div>
    </div>
  )
}
