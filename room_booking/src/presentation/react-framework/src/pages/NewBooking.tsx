import { useState, type FormEvent } from 'react'
import { useSearchParams } from 'react-router'
import { Alert } from '../components/Alert'
import { Button } from '../components/Button'
import { Card } from '../components/Card'
import { Input } from '../components/Input'
import { TextArea } from '../components/TextArea'
import { useFetch } from '../hooks/useFetch'
import { ApiError, getRooms, submitBooking } from '../services'
import type { SubmitResult } from '../services/types'
import { REASON_MAX_CHARS } from '../utils/constants'
import { formatDate, formatTime, isoDate, nearestSlots, roomNames } from '../utils/format'

export function NewBooking() {
  const [params] = useSearchParams()
  const { data: rooms } = useFetch(getRooms)

  const preselected = params.get('room')
  const [roomIds, setRoomIds] = useState<string[]>(preselected ? [preselected] : [])
  const [date, setDate] = useState(params.get('date') ?? isoDate(2))
  const [participants, setParticipants] = useState(10)
  const [start, setStart] = useState('09:00')
  const [end, setEnd] = useState('10:00')
  const [reason, setReason] = useState('')

  const [sending, setSending] = useState(false)
  const [result, setResult] = useState<SubmitResult | null>(null)
  const [error, setError] = useState<ApiError | null>(null)
  // The last request sent: the button stays disabled until the form changes,
  // so the same request can't be sent twice (after a success or an error).
  const [lastSent, setLastSent] = useState<string | null>(null)

  const booking = { room_ids: roomIds, participants, event_date: date, event_start: start, event_end: end, reason }
  const alreadySent = lastSent === JSON.stringify(booking)

  const toggleRoom = (id: string) =>
    setRoomIds((ids) => (ids.includes(id) ? ids.filter((x) => x !== id) : [...ids, id]))

  const submit = async (e: FormEvent) => {
    e.preventDefault()
    if (sending || alreadySent) return
    setSending(true)
    setResult(null)
    setError(null)
    setLastSent(JSON.stringify(booking))
    try {
      setResult(await submitBooking(booking))
    } catch (err) {
      setError(err as ApiError)
    } finally {
      setSending(false)
    }
  }

  let buttonLabel = 'Envoyer la demande'
  if (sending) buttonLabel = 'Envoi…'
  else if (alreadySent && result) buttonLabel = 'Demande envoyée'
  else if (alreadySent && error) buttonLabel = 'Modifiez la demande pour réessayer'

  return (
    <div className="flex flex-wrap items-start gap-7">
      <Card className="flex min-w-0 flex-[999_1_560px] flex-col gap-6 p-8">
        <div className="flex flex-col gap-1.5">
          <h1 className="text-4xl font-semibold tracking-tight">Nouvelle réservation</h1>
          <p className="text-[15px] text-muted">Entre 24 h et 30 jours à l'avance · de 30 min à 4 h · par pas de 30 min.</p>
        </div>

        <form onSubmit={submit} className="flex flex-col gap-6">
          <fieldset className="flex flex-col gap-2.5">
            <legend className="mb-2.5 text-xs uppercase tracking-wider text-muted">Salles</legend>
            <div className="flex flex-wrap gap-2.5">
              {rooms?.map((room) => {
                const checked = roomIds.includes(room.id)
                return (
                  <label
                    key={room.id}
                    className={`flex cursor-pointer items-center gap-2.5 rounded-full border px-4 py-3 text-sm font-semibold ${checked ? 'border-lilac/60 bg-lilac/15' : 'border-white/12 bg-white/4'}`}
                  >
                    <input type="checkbox" checked={checked} onChange={() => toggleRoom(room.id)} className="accent-lilac" />
                    {room.name} · {room.capacity}
                  </label>
                )
              })}
            </div>
          </fieldset>

          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <Input label="Date" type="date" required value={date} onChange={(e) => setDate(e.target.value)} />
            <Input
              label="Participants"
              type="number"
              min={1}
              max={255}
              required
              value={participants}
              onChange={(e) => setParticipants(Number(e.target.value))}
            />
            <Input label="Début" type="time" step={1800} required value={start} onChange={(e) => setStart(e.target.value)} />
            <Input label="Fin" type="time" step={1800} required value={end} onChange={(e) => setEnd(e.target.value)} />
          </div>

          <TextArea
            label="Raison"
            required
            maxLength={REASON_MAX_CHARS}
            placeholder="Ex. : soutenance de projet, réunion d'équipe…"
            value={reason}
            onChange={(e) => setReason(e.target.value)}
          />

          <Button
            type="submit"
            disabled={sending || alreadySent || roomIds.length === 0}
            variant={alreadySent && result ? 'success' : 'primary'}
            className="h-13 self-start px-8 text-base"
          >
            {buttonLabel}
          </Button>
        </form>
      </Card>

      <aside className="flex min-w-0 flex-[1_1_320px] flex-col gap-4">
        {result?.outcome === 'confirmed' && (
          <Alert tone="mint" title="Réservation confirmée">
            {roomNames(result.booking.room_ids, rooms)} le {formatDate(result.booking.event_date)}, de{' '}
            {formatTime(result.booking.event_start)} à {formatTime(result.booking.event_end)}. Pensez au check-in dans les
            15 min après le début.
          </Alert>
        )}
        {result?.outcome === 'pending_approval' && (
          <Alert tone="amber" title="En attente de validation">
            Amphithéâtre : un responsable doit valider votre demande sous 24 h.
          </Alert>
        )}
        {error && (
          <Alert tone="rose" title={error.code === 'slot_unavailable' ? 'Créneau indisponible' : 'Demande refusée'}>
            <p>{error.message}</p>
            {error.alternatives.length > 0 && (
              <>
                <p className="mt-2">Ces créneaux sont libres le même jour :</p>
                <div className="mt-3 flex flex-wrap gap-2">
                  {nearestSlots(error.alternatives, start).map((slot) => (
                    <Button
                      key={slot.start}
                      variant="secondary"
                      onClick={() => {
                        setStart(formatTime(slot.start))
                        setEnd(formatTime(slot.end))
                        setError(null)
                      }}
                    >
                      {formatTime(slot.start)}–{formatTime(slot.end)}
                    </Button>
                  ))}
                </div>
              </>
            )}
          </Alert>
        )}
      </aside>
    </div>
  )
}
