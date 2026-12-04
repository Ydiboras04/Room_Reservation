import { CLOSING_HOUR, DEMO_ACCOUNTS, DEMO_PASSWORD, OPENING_HOUR, REASON_MAX_CHARS } from '../utils/constants'
import { applicantCanCancel, checkInWindow, isoDate, toMinutes } from '../utils/format'
import { loadUser } from '../utils/storage'
import { ApiError } from './api'
import type { DataSource } from './port'
import type { Booking, Room, TimeSlot, User } from './types'

/*
 * Adapter with test data kept in memory (lost on page reload).
 * Same seed as the backend (main.rs). The rules are simplified: room, reason, capacity, conflicts,
 * statuses, the check-in window and cancellation (2 days, reason). The 24h-ahead limit is left to the backend.
 *
 * Login: only the demo accounts, with the demo password. The token is a placeholder that the real
 * API refuses, so when the API is back the user is asked to log in again for real.
 */

const users: User[] = [
  { id: 'A-001', name: 'Alice', role: 'applicant' },
  { id: 'A-002', name: 'Bob', role: 'applicant' },
  { id: 'RESP-001', name: 'Responsable', role: 'responsible' },
]

const rooms: Room[] = [
  { id: 'R-101', name: 'Salle 101', capacity: 30, kind: 'standard' },
  { id: 'R-102', name: 'Salle 102', capacity: 20, kind: 'standard' },
  { id: 'R-001', name: 'Amphi A', capacity: 100, kind: 'amphi' },
]

function makeBooking(fields: Pick<Booking, 'applicant_id' | 'room_ids' | 'participants' | 'event_date' | 'event_start' | 'event_end' | 'status' | 'reason'>): Booking {
  return {
    ...fields,
    id: crypto.randomUUID(),
    requested_at: new Date().toISOString(),
    expired: false,
    checked_in: false,
    cancelled_by: null,
    cancellation_reason: null,
  }
}

const bookings: Booking[] = [
  makeBooking({ applicant_id: 'A-001', room_ids: ['R-101'], participants: 20, event_date: isoDate(2), event_start: '09:00:00', event_end: '11:00:00', status: 'approved', reason: "Réunion d'équipe" }),
  makeBooking({ applicant_id: 'A-002', room_ids: ['R-102'], participants: 12, event_date: isoDate(2), event_start: '14:00:00', event_end: '15:30:00', status: 'approved', reason: 'Atelier de révision' }),
  makeBooking({ applicant_id: 'A-002', room_ids: ['R-001'], participants: 80, event_date: isoDate(3), event_start: '10:00:00', event_end: '12:00:00', status: 'requested', reason: 'Conférence invitée en génie logiciel' }),
  makeBooking({ applicant_id: 'A-001', room_ids: ['R-001'], participants: 60, event_date: isoDate(5), event_start: '13:00:00', event_end: '15:00:00', status: 'requested', reason: 'Soutenances de projets de fin d\'année' }),
]

// ---------- helpers ----------

const withSeconds = (time: string) => (time.length === 5 ? `${time}:00` : time)
const isActive = (b: Booking) => b.status === 'requested' || b.status === 'approved'
const overlaps = (a: TimeSlot, b: TimeSlot) => toMinutes(a.start) < toMinutes(b.end) && toMinutes(b.start) < toMinutes(a.end)
const copy = <T>(value: T): T => structuredClone(value)

function currentUser(): User {
  const user = users.find((u) => u.id === loadUser()?.id)
  if (!user) throw new ApiError('missing_token', 'connectez-vous pour continuer')
  return user
}

const OFFLINE_SESSION_HOURS = 8

function findBooking(id: string): Booking {
  const booking = bookings.find((b) => b.id === id)
  if (!booking) throw new ApiError('booking_not_found', `aucune réservation trouvée avec l'id ${id}`)
  return booking
}

function busySlots(roomIds: string[], date: string) {
  return bookings.filter((b) => isActive(b) && b.event_date === date && b.room_ids.some((id) => roomIds.includes(id)))
}

/** Free slots of the same duration on that day, every 30 min (like the backend). */
function alternatives(roomIds: string[], date: string, wanted: TimeSlot): TimeSlot[] {
  const duration = toMinutes(wanted.end) - toMinutes(wanted.start)
  const taken = busySlots(roomIds, date).map((b) => ({ start: b.event_start, end: b.event_end }))
  const slots: TimeSlot[] = []
  for (let start = OPENING_HOUR * 60; start + duration <= CLOSING_HOUR * 60; start += 30) {
    const slot = { start: toTime(start), end: toTime(start + duration) }
    if (!taken.some((t) => overlaps(t, slot))) slots.push(slot)
  }
  return slots
}

function toTime(minutes: number) {
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${pad(Math.floor(minutes / 60))}:${pad(minutes % 60)}:00`
}

// ---------- adapter ----------

export const memoryAdapter: DataSource = {
  login: async (email, password) => {
    const account = DEMO_ACCOUNTS.find((a) => a.email === email.trim().toLowerCase())
    const user = users.find((u) => u.id === account?.userId)
    if (!user || password !== DEMO_PASSWORD) throw new ApiError('invalid_credentials', 'email ou mot de passe incorrect')
    const expiresAt = new Date(Date.now() + OFFLINE_SESSION_HOURS * 3600_000).toISOString()
    return { token: 'offline-demo', expiresAt, user: copy(user) }
  },

  getRooms: async () => copy(rooms),

  getUsers: async () => {
    if (currentUser().role !== 'responsible') throw new ApiError('missing_role', "vous n'avez pas le rôle Responsable")
    return copy(users)
  },

  getAvailability: async (roomId, date) => {
    const room = rooms.find((r) => r.id === roomId)
    if (!room) throw new ApiError('room_not_found', `aucune salle trouvée avec l'id ${roomId}`)
    const busy = busySlots([roomId], date)
      .map((b) => ({ start: b.event_start, end: b.event_end, status: b.status, reason: b.reason }))
      .sort((a, b) => a.start.localeCompare(b.start))
    return copy({
      room,
      date,
      opening: { start: toTime(OPENING_HOUR * 60), end: toTime(CLOSING_HOUR * 60) },
      busy,
    })
  },

  getMyBookings: async () => {
    const user = currentUser()
    return copy(bookings.filter((b) => b.applicant_id === user.id))
  },

  getAllBookings: async (status) => {
    if (currentUser().role !== 'responsible') throw new ApiError('missing_role', "vous n'avez pas le rôle Responsable")
    return copy(status ? bookings.filter((b) => b.status === status) : bookings)
  },

  submitBooking: async (request) => {
    const user = currentUser()
    if (user.role !== 'applicant') throw new ApiError('missing_role', "seul un demandeur peut réserver")
    if (request.room_ids.length === 0) throw new ApiError('no_room_selected', 'une réservation doit contenir au moins une salle')
    const reason = request.reason.trim()
    if (!reason || reason.length > REASON_MAX_CHARS) {
      throw new ApiError('invalid_reason', `la raison de la demande est obligatoire (${REASON_MAX_CHARS} caractères au plus)`)
    }

    const selected = request.room_ids.map((id) => {
      const room = rooms.find((r) => r.id === id)
      if (!room) throw new ApiError('room_not_found', `aucune salle trouvée avec l'id ${id}`)
      return room
    })
    const slot = { start: withSeconds(request.event_start), end: withSeconds(request.event_end) }
    if (toMinutes(slot.end) <= toMinutes(slot.start)) {
      throw new ApiError('end_before_start', "l'heure de fin doit être supérieure à l'heure de début")
    }
    if (request.participants > selected.reduce((sum, r) => sum + r.capacity, 0)) {
      throw new ApiError('capacity_exceeded', 'le nombre de participants ne doit pas excéder la capacité de la salle')
    }
    const conflict = busySlots(request.room_ids, request.event_date).some((b) =>
      overlaps({ start: b.event_start, end: b.event_end }, slot),
    )
    if (conflict) {
      const free = alternatives(request.room_ids, request.event_date, slot)
      throw new ApiError('slot_unavailable', `le créneau n'est pas disponible (${free.length} créneau(x) alternatif(s) proposé(s))`, free)
    }

    const needsApproval = selected.some((r) => r.kind === 'amphi')
    const booking = makeBooking({
      applicant_id: user.id,
      room_ids: request.room_ids,
      participants: request.participants,
      event_date: request.event_date,
      event_start: slot.start,
      event_end: slot.end,
      status: needsApproval ? 'requested' : 'approved',
      reason,
    })
    bookings.push(booking)
    return copy({ outcome: needsApproval ? 'pending_approval' : 'confirmed', booking })
  },

  bookingAction: async (id, action) => {
    const user = currentUser()
    const booking = findBooking(id)

    if (action === 'validate' || action === 'decline') {
      if (user.role !== 'responsible') throw new ApiError('missing_role', "vous n'avez pas le rôle Responsable")
      if (booking.status !== 'requested') throw new ApiError('booking_not_requested', 'seule une demande en attente peut être traitée')
      booking.status = action === 'validate' ? 'approved' : 'declined'
    } else {
      if (booking.applicant_id !== user.id) throw new ApiError('not_booking_owner', "vous n'êtes pas l'auteur de cette réservation")
      if (booking.status !== 'approved') throw new ApiError('check_in_not_approved', "le check-in n'est possible que pour une réservation approuvée")
      if (booking.checked_in) throw new ApiError('already_checked_in', 'le check-in a déjà été effectué')
      const timing = checkInWindow(booking.event_date, booking.event_start)
      if (timing === 'too_early') {
        throw new ApiError('check_in_too_early', "le check-in n'est pas encore ouvert : il ouvre 15 min avant le début de l'événement")
      }
      if (timing === 'too_late') {
        booking.status = 'no_show'
        throw new ApiError('check_in_too_late', "le check-in est fermé : plus de 15 min après le début de l'événement")
      }
      booking.checked_in = true
    }
    return copy(booking)
  },

  cancelBooking: async (id, reason) => {
    const user = currentUser()
    const booking = findBooking(id)

    // A responsible user can cancel any booking, at any time; an applicant only their own, up to 2 days before.
    if (user.role !== 'responsible') {
      if (booking.applicant_id !== user.id) throw new ApiError('not_booking_owner', "vous n'êtes pas l'auteur de cette réservation")
    }
    if (!isActive(booking)) throw new ApiError('cannot_cancel', 'seule une réservation en attente ou approuvée peut être annulée')
    if (user.role !== 'responsible' && !applicantCanCancel(booking.event_date, booking.event_start)) {
      throw new ApiError('cancellation_too_late', "annulation possible seulement jusqu'à 2 jours avant le début")
    }
    const cleaned = reason.trim()
    if (!cleaned || cleaned.length > REASON_MAX_CHARS) {
      throw new ApiError('invalid_cancellation_reason', `le motif d'annulation est obligatoire (${REASON_MAX_CHARS} caractères au plus)`)
    }
    booking.status = 'cancelled'
    booking.cancelled_by = user.id
    booking.cancellation_reason = cleaned
    return copy(booking)
  },
}
