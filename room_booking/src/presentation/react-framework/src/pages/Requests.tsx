import { useState } from 'react'
import { Alert } from '../components/Alert'
import { Button } from '../components/Button'
import { CancelDialog } from '../components/CancelDialog'
import { CancellationNote } from '../components/CancellationNote'
import { Card } from '../components/Card'
import { PageTitle } from '../components/PageTitle'
import { StatusBadge } from '../components/StatusBadge'
import { useFetch } from '../hooks/useFetch'
import { bookingAction, cancelBooking, getAllBookings, getRooms, getUsers } from '../services'
import type { Booking } from '../services/types'
import { byEventDate, formatDate, formatTime, roomNames } from '../utils/format'

type Filter = 'requested' | 'approved' | 'all'

const FILTER_LABEL: Record<Filter, string> = { requested: 'En attente', approved: 'Approuvées', all: 'Toutes' }

export function Requests() {
  const [filter, setFilter] = useState<Filter>('requested')
  const { data: bookings, error, loading, reload } = useFetch(
    () => getAllBookings(filter === 'all' ? undefined : filter),
    filter,
  )
  const { data: rooms } = useFetch(getRooms)
  const { data: users } = useFetch(getUsers)
  const [actionError, setActionError] = useState<string | null>(null)
  const [cancelling, setCancelling] = useState<Booking | null>(null)

  const run = async (id: string, action: 'validate' | 'decline') => {
    try {
      await bookingAction(id, action)
      setActionError(null)
      reload()
    } catch (err) {
      setActionError((err as Error).message)
    }
  }

  const userName = (id: string) => users?.find((u) => u.id === id)?.name ?? id

  return (
    <>
      <PageTitle
        title="Réservations"
        subtitle="Validez les demandes d'amphithéâtre (sans réponse sous 24 h, elles expirent). Vous pouvez annuler toute réservation, même approuvée."
      >
        <div className="flex gap-1 rounded-full border border-white/10 bg-white/6 p-1">
          {(['requested', 'approved', 'all'] as const).map((f) => (
            <button
              key={f}
              type="button"
              onClick={() => setFilter(f)}
              className={`h-10 cursor-pointer rounded-full px-4 text-[13px] font-semibold ${filter === f ? 'bg-fg text-ink' : 'text-fg'}`}
            >
              {FILTER_LABEL[f]}
            </button>
          ))}
        </div>
      </PageTitle>

      {loading && <p className="text-muted">Chargement…</p>}
      {error && <Alert tone="rose" title="Erreur">{error}</Alert>}
      {actionError && <Alert tone="rose" title="Action impossible">{actionError}</Alert>}
      {bookings?.length === 0 && <p className="text-sm text-muted">Aucune demande.</p>}

      <div className="flex flex-col gap-3.5">
        {bookings &&
          byEventDate(bookings).map((b) => (
            <Card key={b.id} className="flex flex-wrap items-center gap-5 px-6 py-5">
              <div className="flex flex-[1_1_260px] flex-col gap-1">
                <div className="flex flex-wrap items-center gap-2.5">
                  <h2 className="text-lg font-semibold">{roomNames(b.room_ids, rooms)}</h2>
                  <StatusBadge booking={b} />
                </div>
                <span className="text-sm text-muted">
                  {userName(b.applicant_id)} ({b.applicant_id}) · {b.participants} participants
                </span>
                <p className="mt-1 text-sm leading-relaxed break-words">
                  <span className="text-muted">Raison : </span>
                  {b.reason}
                </p>
                <CancellationNote booking={b} />
              </div>
              <p className="flex-[1_1_200px] text-lg font-semibold">
                {formatDate(b.event_date)} · {formatTime(b.event_start)}–{formatTime(b.event_end)}
              </p>
              {b.status === 'requested' && (
                <div className="flex gap-2.5">
                  {!b.expired && <Button variant="success" onClick={() => run(b.id, 'validate')}>Valider</Button>}
                  <Button variant="danger" onClick={() => run(b.id, 'decline')}>Refuser</Button>
                </div>
              )}
              {b.status === 'approved' && (
                <Button variant="danger" onClick={() => setCancelling(b)}>Annuler</Button>
              )}
            </Card>
          ))}
      </div>

      {cancelling && (
        <CancelDialog
          summary={`${roomNames(cancelling.room_ids, rooms)} · ${formatDate(cancelling.event_date)} · ${formatTime(cancelling.event_start)}–${formatTime(cancelling.event_end)} · ${userName(cancelling.applicant_id)}`}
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
