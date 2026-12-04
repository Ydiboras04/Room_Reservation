import { SESSION_EXPIRED_EVENT, clearSession, loadSession } from '../utils/storage'
import type { TimeSlot } from './types'

const BASE_URL = import.meta.env.VITE_API_URL ?? 'http://127.0.0.1:3000'

/** Error returned by the backend: `{ error, message, alternatives? }`. */
export class ApiError extends Error {
  code: string
  alternatives: TimeSlot[]

  constructor(code: string, message: string, alternatives: TimeSlot[] = []) {
    super(message)
    this.code = code
    this.alternatives = alternatives
  }
}

/** The API refused the token: the session is over, the user must log in again. */
const SESSION_ERRORS = new Set(['missing_token', 'invalid_token', 'unknown_user'])

/** Calls the API as the current user (JWT sent in the `Authorization: Bearer` header). */
export async function request<T>(path: string, options: { method?: string; body?: unknown } = {}): Promise<T> {
  const headers: Record<string, string> = {}
  const session = loadSession()
  if (session) headers.Authorization = `Bearer ${session.token}`
  if (options.body !== undefined) headers['Content-Type'] = 'application/json'

  let response: Response
  try {
    response = await fetch(BASE_URL + path, {
      method: options.method ?? 'GET',
      headers,
      body: options.body === undefined ? undefined : JSON.stringify(options.body),
    })
  } catch {
    throw new ApiError('network_error', `Impossible de joindre l'API (${BASE_URL}). Le serveur est-il lancé ?`)
  }

  const data = await response.json().catch(() => null)
  if (!response.ok) {
    if (response.status === 401 && session && SESSION_ERRORS.has(data?.error)) {
      clearSession()
      window.dispatchEvent(new Event(SESSION_EXPIRED_EVENT))
    }
    throw new ApiError(data?.error ?? 'unknown_error', data?.message ?? `Erreur ${response.status}`, data?.alternatives)
  }
  return data as T
}
