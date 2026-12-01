import { useState } from 'react'
import { useNavigate } from 'react-router'
import { Alert } from '../components/Alert'
import { Button } from '../components/Button'
import { Card } from '../components/Card'
import { Input } from '../components/Input'
import { PageTitle } from '../components/PageTitle'
import { Timeline } from '../components/Timeline'
import { useAuth } from '../hooks/useAuth'
import { useFetch } from '../hooks/useFetch'
import { getAvailability, getRooms } from '../services'
import { isoDate } from '../utils/format'

const KIND_LABEL = {
  standard: 'Standard, confirmation immédiate',
  amphi: 'Amphithéâtre, validation par un responsable',
}

export function Rooms() {
  const { user } = useAuth()
  const navigate = useNavigate()
  const [date, setDate] = useState(isoDate())

  const { data: days, error, loading } = useFetch(async () => {
    const rooms = await getRooms()
    return Promise.all(rooms.map((room) => getAvailability(room.id, date)))
  }, date)

  return (
    <>
      <PageTitle title="Disponibilités" subtitle="Ouvert de 7h à 19h. Choisissez un jour pour voir les créneaux pris.">
        <Input label="Jour" type="date" value={date} onChange={(e) => setDate(e.target.value)} />
      </PageTitle>

      <div className="flex flex-wrap gap-5 text-[13px] text-muted">
        <span className="flex items-center gap-2"><span className="size-3 rounded bg-mint" />Confirmé</span>
        <span className="flex items-center gap-2"><span className="size-3 rounded bg-amber" />En attente</span>
        <span className="flex items-center gap-2"><span className="size-3 rounded border border-dashed border-white/30" />Libre</span>
      </div>

      {loading && <p className="text-muted">Chargement…</p>}
      {error && <Alert tone="rose" title="Erreur">{error}</Alert>}

      {days?.map(({ room, busy }) => (
        <Card key={room.id} className="flex flex-col gap-4">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex flex-col gap-1">
              <h2 className="text-xl font-semibold">{room.name}</h2>
              <span className="text-[13px] text-muted">
                {room.id} · {room.capacity} places · {KIND_LABEL[room.kind]}
              </span>
            </div>
            {user?.role !== 'responsible' && (
              <Button onClick={() => navigate(`/book?room=${room.id}&date=${date}`)}>Réserver</Button>
            )}
          </div>
          <Timeline busy={busy} />
        </Card>
      ))}
    </>
  )
}
