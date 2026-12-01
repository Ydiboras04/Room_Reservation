import { request } from './api'
import type { DataSource } from './port'

/** Adapter for the real backend API. */
export const httpAdapter: DataSource = {
  getRooms: () => request('/rooms'),
  getAvailability: (roomId, date) => request(`/rooms/${roomId}/availability?date=${date}`),
  getUsers: () => request('/users'),
  getMyBookings: () => request('/bookings/mine'),
  getAllBookings: (status) => request(status ? `/bookings?status=${status}` : '/bookings'),
  submitBooking: (booking) => request('/bookings', { method: 'POST', body: booking }),
  bookingAction: (id, action) => request(`/bookings/${id}/${action}`, { method: 'POST' }),
  cancelBooking: (id, reason) => request(`/bookings/${id}/cancel`, { method: 'POST', body: { reason } }),
}
