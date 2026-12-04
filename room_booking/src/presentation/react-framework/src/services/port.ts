import type { Availability, Booking, BookingStatus, NewBooking, Room, Session, SubmitResult, User } from './types'

export type BookingAction = 'validate' | 'decline' | 'check-in'

/**
 * Port: everything the pages need from the backend.
 * Two adapters implement it: `httpAdapter` (real API) and `memoryAdapter` (test data).
 */
export interface DataSource {
  /** Email + password. Fails with `invalid_credentials` (same error for an unknown email). */
  login(email: string, password: string): Promise<Session>
  getRooms(): Promise<Room[]>
  getAvailability(roomId: string, date: string): Promise<Availability>
  /** Responsible only (names of the applicants). */
  getUsers(): Promise<User[]>
  getMyBookings(): Promise<Booking[]>
  getAllBookings(status?: BookingStatus): Promise<Booking[]>
  submitBooking(booking: NewBooking): Promise<SubmitResult>
  bookingAction(id: string, action: BookingAction): Promise<Booking>
  /** Applicant: own booking, up to 2 days before. Responsible: any booking, any time. Reason required. */
  cancelBooking(id: string, reason: string): Promise<Booking>
}
