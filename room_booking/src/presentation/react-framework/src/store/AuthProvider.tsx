import { useState, type ReactNode } from 'react'
import type { User } from '../services/types'
import { clearUser, loadUser, saveUser } from '../utils/storage'
import { AuthContext } from './authContext'

export function AuthProvider({ children }: { children: ReactNode }) {
  const [user, setUser] = useState<User | null>(loadUser)

  const login = (next: User) => {
    saveUser(next)
    setUser(next)
  }

  const logout = () => {
    clearUser()
    setUser(null)
  }

  return <AuthContext value={{ user, login, logout }}>{children}</AuthContext>
}
