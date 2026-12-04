import { createContext } from 'react'
import type { Session, User } from '../services/types'

export interface AuthState {
  user: User | null
  /** Keeps the session returned by `login()` (services) and makes the user current. */
  login: (session: Session) => void
  logout: () => void
}

export const AuthContext = createContext<AuthState | null>(null)
