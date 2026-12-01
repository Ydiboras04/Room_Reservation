import type { Booking } from '../services/types'
import { STATUS } from '../utils/constants'

export function StatusBadge({ booking }: { booking: Booking }) {
  // A request left unanswered for 24h keeps the status `requested` but is flagged `expired`.
  const { label, className } =
    booking.status === 'requested' && booking.expired
      ? { label: 'Expirée', className: 'bg-rose/15 text-rose' }
      : STATUS[booking.status]

  return <span className={`whitespace-nowrap rounded-full px-3 py-1 text-xs font-semibold ${className}`}>{label}</span>
}
