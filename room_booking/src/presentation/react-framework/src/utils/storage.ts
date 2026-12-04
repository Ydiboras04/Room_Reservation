import type { Session, User } from '../services/types'

// The session (JWT + user) is kept in localStorage so a page reload keeps you logged in.
// `services/api.ts` sends the token in the `Authorization: Bearer` header.
// Trade-off: any script running on the page could read it, so the app must stay free of XSS
// (React escapes everything it renders; never use dangerouslySetInnerHTML with user data).
const KEY = 'room-booking:session'

/** The saved session, or null if there is none or it has expired. */
export function loadSession(): Session | null {
  try {
    const session: Session | null = JSON.parse(localStorage.getItem(KEY) ?? 'null')
    if (!session?.token || !session.user || Date.parse(session.expiresAt) <= Date.now()) return null
    return session
  } catch {
    return null
  }
}

export const loadUser = (): User | null => loadSession()?.user ?? null

export const saveSession = (session: Session) => localStorage.setItem(KEY, JSON.stringify(session))

export const clearSession = () => localStorage.removeItem(KEY)

/** Fired when the API refuses the saved token (expired, server restarted with a new secret…). */
export const SESSION_EXPIRED_EVENT = 'room-booking:session-expired'
