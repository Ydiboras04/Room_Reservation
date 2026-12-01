import type { Booking } from '../services/types'

/** Who cancelled a booking and why (shown on cancelled bookings). */
export function CancellationNote({ booking }: { booking: Booking }) {
  if (booking.status !== 'cancelled' || !booking.cancellation_reason) return null
  const byApplicant = booking.cancelled_by === booking.applicant_id

  return (
    <p className="rounded-field border border-rose/25 bg-rose/8 px-3 py-2 text-sm leading-relaxed break-words">
      <span className="font-semibold text-rose">{byApplicant ? 'Annulée par le demandeur' : 'Annulée par le responsable'}</span>
      {' : '}
      {booking.cancellation_reason}
    </p>
  )
}
