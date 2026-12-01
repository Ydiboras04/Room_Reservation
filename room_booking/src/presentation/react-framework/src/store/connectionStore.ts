// Tiny global store: is the app currently showing test data because the API is unreachable?

let offline = false
const listeners = new Set<() => void>()

export const connectionStore = {
  isOffline: () => offline,

  setOffline(value: boolean) {
    if (value === offline) return
    offline = value
    listeners.forEach((listener) => listener())
  },

  subscribe(listener: () => void) {
    listeners.add(listener)
    return () => {
      listeners.delete(listener)
    }
  },
}
