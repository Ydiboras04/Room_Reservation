import { connectionStore } from '../store/connectionStore'
import { ApiError } from './api'
import { httpAdapter } from './httpAdapter'
import { memoryAdapter } from './memoryAdapter'
import type { DataSource } from './port'

/**
 * Each call goes to the real API first. If the API cannot be reached,
 * the same call is answered by the in-memory adapter (test data).
 * The API is tried again on every call, so the app switches back as soon as the server is up.
 */
function withFallback(primary: DataSource, fallback: DataSource): DataSource {
  const wrapped: Record<string, unknown> = {}
  for (const key of Object.keys(primary) as (keyof DataSource)[]) {
    wrapped[key] = async (...args: unknown[]) => {
      const call = (source: DataSource) => (source[key] as (...a: unknown[]) => Promise<unknown>)(...args)
      try {
        const result = await call(primary)
        connectionStore.setOffline(false)
        return result
      } catch (error) {
        if (!(error instanceof ApiError && error.code === 'network_error')) throw error
        connectionStore.setOffline(true)
        return call(fallback)
      }
    }
  }
  return wrapped as unknown as DataSource
}

export const {
  login,
  getRooms,
  getAvailability,
  getUsers,
  getMyBookings,
  getAllBookings,
  submitBooking,
  bookingAction,
  cancelBooking,
} = withFallback(httpAdapter, memoryAdapter)

export { ApiError }
