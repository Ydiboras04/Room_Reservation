import { useSyncExternalStore } from 'react'
import { connectionStore } from '../store/connectionStore'

/** True while the app uses in-memory test data (API unreachable). */
export function useOffline() {
  return useSyncExternalStore(connectionStore.subscribe, connectionStore.isOffline)
}
