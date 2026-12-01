import type { User } from '../services/types'

// No real authentication yet: the chosen user is kept in localStorage,
// and `services/api.ts` sends its id in the X-User-Id header.
const KEY = 'room-booking:user'

export function loadUser(): User | null {
  try {
    return JSON.parse(localStorage.getItem(KEY) ?? 'null')
  } catch {
    return null
  }
}

export const saveUser = (user: User) => localStorage.setItem(KEY, JSON.stringify(user))

export const clearUser = () => localStorage.removeItem(KEY)
