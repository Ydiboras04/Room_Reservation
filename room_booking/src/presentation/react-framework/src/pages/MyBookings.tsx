import { useState } from 'react'
import { useNavigate } from 'react-router'
import { Alert } from '../components/Alert'
import { Button } from '../components/Button'
import { CancelDialog } from '../components/CancelDialog'
import { CancellationNote } from '../components/CancellationNote'
import { Card } from '../components/Card'
import { PageTitle } from '../components/PageTitle'
import { StatusBadge } from '../components/StatusBadge'
import { useFetch } from '../hooks/useFetch'
import { bookingAction, cancelBooking, getMyBookings, getRooms } from '../services'
import type { Booking } from '../services/types'
import {
  applicantCanCancel,
  byEventDate,
  checkInOpensAt,
  checkInWindow,
  formatDate,
  formatTime,
  roomNames,
} from '../utils/format'

export function MyBookings() {
  const navigate = useNavigate()
  const { data: bookings, error, loading, reload } = useFetch(getMyBookings)
  const { data: rooms } = useFetch(getRooms)
  const [actionError, setActionError] = useState<string | null>(null)
  const [cancelling, setCancelling] = useState<Booking | null>(null)

  const run = async (id: string, action: 'check-in') => {
    try {
      await bookingAction(id, action)
      setActionError(null)
      reload()
    } catch (err) {
      setActionError((err as Error).message)
    }
  }

  return (
    <>
      <PageTitle
        title="Mes réservations"
        subtitle="Annulation avec un motif, jusqu'à 2 jours avant · check-in de 15 min avant à 15 min après le début."
      />

      {loading && <p className="text-muted">Chargement…</p>}
      {error && <Alert tone="rose" title="Erreur">{error}</Alert>}
      {actionError && <Alert tone="rose" title="Action impossible">{actionError}</Alert>}

      {bookings?.length === 0 && (
        <div className="flex flex-col items-center gap-3 p-8 text-center">
          <p className="text-sm text-muted">Aucune réservation pour le moment.</p>
          <Button onClick={() => navigate('/book')}>Réserver une salle</Button>
        </div>
      )}

      <div className="grid grid-cols-[repeat(auto-fill,minmax(300px,1fr))] gap-5">
        {bookings &&
          byEventDate(bookings).map((b) => {
            const active = b.status === 'requested' || b.status === 'approved'
            return (
              <Card key={b.id} className={`flex flex-col gap-4 ${active ? '' : 'opacity-60'}`}>
                <div className="flex items-start justify-between gap-3">
                  <h2 className="text-xl font-semibold">{roomNames(b.room_ids, rooms)}</h2>
                  <StatusBadge booking={b} />
                </div>
                <p className="text-3xl font-semibold tracking-tight">
                  {formatTime(b.event_start)} – {formatTime(b.event_end)}
                </p>
                <p className="text-sm text-muted">
                  {formatDate(b.event_date)} · {b.participants} participants
                  {b.checked_in && ' · présence confirmée'}
                </p>
                <p className="text-sm leading-relaxed break-words">{b.reason}</p>
                <CancellationNote booking={b} />
                {active && (
                  <div className="flex flex-wrap items-center gap-2.5">
                    {b.status === 'approved' && !b.checked_in && checkInWindow(b.event_date, b.event_start) === 'open' && (
                      <Button variant="success" onClick={() => run(b.id, 'check-in')}>Check-in</Button>
                    )}
                    {applicantCanCancel(b.event_date, b.event_start) ? (
                      <Button variant="secondary" onClick={() => setCancelling(b)}>Annuler</Button>
                    ) : (
                      <span className="text-[13px] text-muted">Annulation impossible moins de 2 jours avant</span>
                    )}
                    {b.status === 'approved' && !b.checked_in && checkInWindow(b.event_date, b.event_start) === 'too_early' && (
                      <span className="text-[13px] text-muted">Check-in à partir de {checkInOpensAt(b.event_start)}</span>
                    )}
                  </div>
                )}
              </Card>
            )
          })}
      </div>

      {cancelling && (
        <CancelDialog
          summary={`${roomNames(cancelling.room_ids, rooms)} · ${formatDate(cancelling.event_date)} · ${formatTime(cancelling.event_start)}–${formatTime(cancelling.event_end)}`}
          onClose={() => setCancelling(null)}
          onConfirm={async (reason) => {
            await cancelBooking(cancelling.id, reason)
            setCancelling(null)
            setActionError(null)
            reload()
          }}
        />
      )}
    </>
  )
}
