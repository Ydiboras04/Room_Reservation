import { CANCELLATION_MIN_HOURS, CHECK_IN_CLOSES_AFTER_MINUTES, CHECK_IN_OPENS_BEFORE_MINUTES } from './constants'

/** "09:00:00" → "09:00" */
export const formatTime = (time: string) => time.slice(0, 5)

/** "2026-12-03" → "jeu. 3 déc. 2026" */
export function formatDate(date: string) {
  const [year, month, day] = date.split('-').map(Number)
  return new Date(year, month - 1, day).toLocaleDateString('fr-FR', {
    weekday: 'short',
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  })
}

/** Local date as "YYYY-MM-DD", `daysFromToday` days from now. */
export function isoDate(daysFromToday = 0) {
  const d = new Date()
  d.setDate(d.getDate() + daysFromToday)
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`
}

/** "10:30:00" → 630 (minutes since midnight) */
export function toMinutes(time: string) {
  const [h, m] = time.split(':').map(Number)
  return h * 60 + m
}

/** ["R-101", "R-001"] → "Salle 101 + Amphi A" */
export function roomNames(ids: string[], rooms: { id: string; name: string }[] | null) {
  return ids.map((id) => rooms?.find((room) => room.id === id)?.name ?? id).join(' + ')
}

/** Sorts bookings by event date and start time, soonest first. */
export function byEventDate<T extends { event_date: string; event_start: string }>(items: T[]) {
  return [...items].sort((a, b) => (a.event_date + a.event_start).localeCompare(b.event_date + b.event_start))
}

/** The `count` slots starting closest to `time`, in chronological order. */
export function nearestSlots<T extends { start: string }>(slots: T[], time: string, count = 6) {
  const distance = (slot: T) => Math.abs(toMinutes(slot.start) - toMinutes(time))
  return [...slots]
    .sort((a, b) => distance(a) - distance(b))
    .slice(0, count)
    .sort((a, b) => a.start.localeCompare(b.start))
}

/** Minutes from `now` until the event starting at `date` + `start` (negative once started). */
function minutesUntil(date: string, start: string, now = new Date()) {
  const [year, month, day] = date.split('-').map(Number)
  return (new Date(year, month - 1, day).getTime() + toMinutes(start) * 60_000 - now.getTime()) / 60_000
}

/** R6: the applicant can cancel up to 2 days (48 h) before the start. */
export const applicantCanCancel = (date: string, start: string) => minutesUntil(date, start) >= CANCELLATION_MIN_HOURS * 60

/** Where `now` stands relative to the check-in window of an event starting at `date` + `start`. */
export function checkInWindow(date: string, start: string, now = new Date()) {
  const minutesUntilStart = minutesUntil(date, start, now)
  if (minutesUntilStart > CHECK_IN_OPENS_BEFORE_MINUTES) return 'too_early'
  if (minutesUntilStart < -CHECK_IN_CLOSES_AFTER_MINUTES) return 'too_late'
  return 'open'
}

/** "10:00:00" → "09:45" (time the check-in opens) */
export function checkInOpensAt(start: string) {
  const minutes = toMinutes(start) - CHECK_IN_OPENS_BEFORE_MINUTES
  return `${String(Math.floor(minutes / 60)).padStart(2, '0')}:${String(minutes % 60).padStart(2, '0')}`
}
