import { useEffect, useState, type ReactNode } from 'react'
import type { Session, User } from '../services/types'
import { SESSION_EXPIRED_EVENT, clearSession, loadSession, saveSession } from '../utils/storage'
import { AuthContext } from './authContext'

export function AuthProvider({ children }: { children: ReactNode }) {
  const [session, setSession] = useState<Session | null>(loadSession)
  const user: User | null = session?.user ?? null

  // The API refused the token (see services/api.ts): forget the session.
  useEffect(() => {
    const onExpired = () => setSession(null)
    window.addEventListener(SESSION_EXPIRED_EVENT, onExpired)
    return () => window.removeEventListener(SESSION_EXPIRED_EVENT, onExpired)
  }, [])

  // Log out by itself when the token expires, instead of failing on the next call.
  useEffect(() => {
    if (!session) return
    const timer = setTimeout(() => {
      clearSession()
      setSession(null)
    }, Math.max(0, Date.parse(session.expiresAt) - Date.now()))
    return () => clearTimeout(timer)
  }, [session])

  const login = (next: Session) => {
    saveSession(next)
    setSession(next)
  }

  const logout = () => {
    clearSession()
    setSession(null)
  }

  return <AuthContext value={{ user, login, logout }}>{children}</AuthContext>
}
