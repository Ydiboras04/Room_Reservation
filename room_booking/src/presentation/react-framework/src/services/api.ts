import { loadUser } from '../utils/storage'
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

/** Calls the API as the current user (sent in the `X-User-Id` header). */
export async function request<T>(path: string, options: { method?: string; body?: unknown } = {}): Promise<T> {
  const headers: Record<string, string> = {}
  const user = loadUser()
  if (user) headers['X-User-Id'] = user.id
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
    throw new ApiError(data?.error ?? 'unknown_error', data?.message ?? `Erreur ${response.status}`, data?.alternatives)
  }
  return data as T
}
