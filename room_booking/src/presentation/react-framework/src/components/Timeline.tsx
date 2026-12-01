import type { Availability } from '../services/types'
import { CLOSING_HOUR, OPENING_HOUR, STATUS } from '../utils/constants'
import { formatTime, toMinutes } from '../utils/format'

const DAY_START = OPENING_HOUR * 60
const DAY_LENGTH = (CLOSING_HOUR - OPENING_HOUR) * 60
const HOUR_LABELS = [7, 9, 11, 13, 15, 17, 19]

/** One day of a room (7h–19h) with its busy slots. Hover or focus a slot to see its reason. */
export function Timeline({ busy }: { busy: Availability['busy'] }) {
  return (
    <div className="flex flex-col gap-2">
      <div className="relative h-12 rounded-field border border-dashed border-white/15 bg-white/4">
        {busy.map((slot) => {
          const left = ((toMinutes(slot.start) - DAY_START) / DAY_LENGTH) * 100
          const width = ((toMinutes(slot.end) - toMinutes(slot.start)) / DAY_LENGTH) * 100
          const color = slot.status === 'approved' ? 'bg-mint' : 'bg-amber'
          const time = `${formatTime(slot.start)}–${formatTime(slot.end)}`
          // Slots in the right part of the day open their tooltip to the left, to stay on screen.
          const side = left > 60 ? 'right-0' : 'left-0'

          return (
            <div
              key={slot.start}
              tabIndex={0}
              aria-label={`${time}, ${STATUS[slot.status].label}${slot.reason ? ` : ${slot.reason}` : ''}`}
              className="group absolute inset-y-1.5 outline-none"
              style={{ left: `${left}%`, width: `${width}%` }}
            >
              <div
                className={`flex h-full cursor-default items-center gap-1.5 overflow-hidden rounded-xl px-2.5 text-xs whitespace-nowrap text-ink ring-fg/60 group-hover:brightness-110 group-focus:ring-2 ${color}`}
              >
                <span className="shrink-0 font-semibold">{time}</span>
                {/* Cut with "…" when the slot is too short: the tooltip shows the full reason. */}
                {slot.reason && <span className="truncate font-medium opacity-80">· {slot.reason}</span>}
              </div>
              <div
                role="tooltip"
                className={`pointer-events-none absolute bottom-full z-10 mb-2 hidden w-64 flex-col gap-1 rounded-field border border-white/10 bg-panel p-3 text-xs shadow-xl group-hover:flex group-focus:flex ${side}`}
              >
                <span className="font-semibold">
                  {time} · {STATUS[slot.status].label}
                </span>
                {slot.reason && <span className="leading-relaxed break-words text-muted">{slot.reason}</span>}
              </div>
            </div>
          )
        })}
      </div>
      <div className="flex justify-between text-[11px] text-muted">
        {HOUR_LABELS.map((h) => (
          <span key={h}>{h}h</span>
        ))}
      </div>
    </div>
  )
}
