import { useEffect, useState } from 'react'

/**
 * Runs `load` when `key` changes and returns its result.
 * `reload()` runs it again (e.g. after an action changed the data).
 * While a new key loads, the previous data stays visible.
 */
export function useFetch<T>(load: () => Promise<T>, key = '') {
  const [data, setData] = useState<T | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [version, setVersion] = useState(0)

  useEffect(() => {
    let active = true
    load()
      .then((result) => {
        if (!active) return
        setData(result)
        setError(null)
      })
      .catch((e: Error) => active && setError(e.message))
    return () => {
      active = false
    }
    // `load` is a new function on every render: only `key` and `version` trigger a fetch.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, version])

  return { data, error, loading: data === null && error === null, reload: () => setVersion((v) => v + 1) }
}
