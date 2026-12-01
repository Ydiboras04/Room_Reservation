import { useState, type FormEvent } from 'react'
import { REASON_MAX_CHARS } from '../utils/constants'
import { Alert } from './Alert'
import { Button } from './Button'
import { TextArea } from './TextArea'

interface Props {
  /** What is being cancelled, e.g. "Salle 101 · jeu. 3 déc. 2026 · 09:00–10:00". */
  summary: string
  /** Sends the cancellation; throws with a readable message on failure. */
  onConfirm: (reason: string) => Promise<void>
  onClose: () => void
}

/** Asks for the reason of a cancellation (required for applicants and responsible users). */
export function CancelDialog({ summary, onConfirm, onClose }: Props) {
  const [reason, setReason] = useState('')
  const [sending, setSending] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const submit = async (e: FormEvent) => {
    e.preventDefault()
    setSending(true)
    setError(null)
    try {
      await onConfirm(reason)
    } catch (err) {
      setError((err as Error).message)
      setSending(false)
    }
  }

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-ink/70 px-4 backdrop-blur-sm">
      <form
        role="dialog"
        aria-modal="true"
        aria-labelledby="cancel-title"
        onSubmit={submit}
        className="flex w-full max-w-lg flex-col gap-5 rounded-card border border-white/10 bg-panel p-7"
      >
        <div className="flex flex-col gap-1.5">
          <h2 id="cancel-title" className="text-2xl font-semibold tracking-tight">
            Annuler la réservation
          </h2>
          <p className="text-sm text-muted">{summary}</p>
        </div>
        <TextArea
          label="Motif"
          required
          autoFocus
          maxLength={REASON_MAX_CHARS}
          placeholder="Ex. : salle indisponible, événement reporté…"
          value={reason}
          onChange={(e) => setReason(e.target.value)}
        />
        {error && <Alert tone="rose" title="Annulation impossible">{error}</Alert>}
        <div className="flex flex-wrap justify-end gap-2.5">
          <Button variant="secondary" onClick={onClose}>
            Retour
          </Button>
          <Button type="submit" variant="danger" disabled={sending || !reason.trim()}>
            {sending ? 'Annulation…' : "Confirmer l'annulation"}
          </Button>
        </div>
      </form>
    </div>
  )
}
