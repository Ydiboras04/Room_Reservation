// Shapes of the backend JSON (see src/infrastructure/http/dto.rs).

export type UserRole = 'applicant' | 'responsible'

export interface User {
  id: string
  name: string
  role: UserRole
}

/** Result of a login: the token to send with every call, until `expiresAt`. */
export interface Session {
  token: string
  expiresAt: string // ISO date
  user: User
}

/** Body of `POST /auth/login` (see LoginResponse in dto.rs). */
export interface LoginResponse {
  access_token: string
  token_type: 'Bearer'
  expires_at: string
  user: User
}

export interface Room {
  id: string
  name: string
  capacity: number
  kind: 'standard' | 'amphi'
}

export type BookingStatus = 'requested' | 'approved' | 'declined' | 'cancelled' | 'no_show'

export interface Booking {
  id: string
  applicant_id: string
  room_ids: string[]
  participants: number
  event_date: string // "2026-12-01"
  event_start: string // "10:00:00"
  event_end: string
  status: BookingStatus
  requested_at: string
  expired: boolean
  checked_in: boolean
  reason: string
  cancelled_by: string | null // id of the user who cancelled (applicant or responsible)
  cancellation_reason: string | null
}

export interface TimeSlot {
  start: string
  end: string
}

export interface Availability {
  room: Room
  date: string
  opening: TimeSlot
  busy: (TimeSlot & { status: BookingStatus; reason?: string })[] // `reason` missing on an older API
}

export interface NewBooking {
  room_ids: string[]
  participants: number
  event_date: string
  event_start: string
  event_end: string
  reason: string
}

export interface SubmitResult {
  outcome: 'confirmed' | 'pending_approval'
  booking: Booking
}
