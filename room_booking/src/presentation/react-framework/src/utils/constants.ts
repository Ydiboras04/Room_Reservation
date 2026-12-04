import type { BookingStatus } from '../services/types'

// Opening hours (rule R1 in the backend).
export const OPENING_HOUR = 7
export const CLOSING_HOUR = 19

export const STATUS: Record<BookingStatus, { label: string; className: string }> = {
  requested: { label: 'En attente', className: 'bg-amber/15 text-amber' },
  approved: { label: 'Approuvée', className: 'bg-mint/15 text-mint' },
  declined: { label: 'Refusée', className: 'bg-rose/15 text-rose' },
  cancelled: { label: 'Annulée', className: 'bg-white/8 text-muted' },
  no_show: { label: 'Absent', className: 'bg-white/8 text-muted' },
}

export const ROLE_LABEL = { applicant: 'Demandeur', responsible: 'Responsable' }

/** Demo accounts, created by the backend (migration `login` and in-memory seed). */
export const DEMO_PASSWORD = 'demo1234'
export const DEMO_ACCOUNTS = [
  { email: 'alice@example.com', userId: 'A-001', label: 'Alice · Demandeur' },
  { email: 'bob@example.com', userId: 'A-002', label: 'Bob · Demandeur' },
  { email: 'responsable@example.com', userId: 'RESP-001', label: 'Responsable' },
]

// Check-in window: from 15 min before the start to 15 min after (rule in the backend domain).
export const CHECK_IN_OPENS_BEFORE_MINUTES = 15
export const CHECK_IN_CLOSES_AFTER_MINUTES = 15

// Reason of a booking request: required, at most 500 characters (rule in the backend domain).
export const REASON_MAX_CHARS = 500

// R6: the applicant cancels at the latest 2 days before the start, always with a reason (rule in the backend domain).
export const CANCELLATION_MIN_HOURS = 48
