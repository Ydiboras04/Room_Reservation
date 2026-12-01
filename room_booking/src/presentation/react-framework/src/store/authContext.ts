import { createContext } from 'react'
import type { User } from '../services/types'

export interface AuthState {
  user: User | null
  login: (user: User) => void
  logout: () => void
}

export const AuthContext = createContext<AuthState | null>(null)
