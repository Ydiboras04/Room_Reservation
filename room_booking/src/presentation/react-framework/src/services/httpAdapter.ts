import { request } from './api'
import type { DataSource } from './port'
import type { LoginResponse } from './types'

/** Adapter for the real backend API. */
export const httpAdapter: DataSource = {
  login: async (email, password) => {
    const res = await request<LoginResponse>('/auth/login', { method: 'POST', body: { email, password } })
    return { token: res.access_token, expiresAt: res.expires_at, user: res.user }
  },
  getRooms: () => request('/rooms'),
  getAvailability: (roomId, date) => request(`/rooms/${roomId}/availability?date=${date}`),
  getUsers: () => request('/users'),
  getMyBookings: () => request('/bookings/mine'),
  getAllBookings: (status) => request(status ? `/bookings?status=${status}` : '/bookings'),
  submitBooking: (booking) => request('/bookings', { method: 'POST', body: booking }),
  bookingAction: (id, action) => request(`/bookings/${id}/${action}`, { method: 'POST' }),
  cancelBooking: (id, reason) => request(`/bookings/${id}/cancel`, { method: 'POST', body: { reason } }),
}
