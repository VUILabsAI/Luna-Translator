import { afterEach, describe, expect, it, vi } from 'vitest'
import {
  deleteHistoryAudio,
  loadHistoryAudio,
  queueHistoryPCMChunk,
} from '@simultrans/ui-shared/src/historyAudio'

type FakeChunkRecord = {
  sequence: number
  sessionId: string
  kind: string
  sampleRate: number
  audio: Blob
}

function createFakeIndexedDB(options?: { pauseOpen?: () => Promise<void> | undefined }) {
  const sessions = new Map<string, unknown>()
  const pcmChunks = new Map<number, FakeChunkRecord>()
  let nextSequence = 1

  function schedule(fn: () => void) {
    queueMicrotask(fn)
  }

  function makeDatabase(): IDBDatabase {
    return {
      objectStoreNames: {
        contains: (name: string) => name === 'sessions' || name === 'pcmChunks',
      },
      createObjectStore: () => ({ createIndex: () => ({}) }),
      close: () => undefined,
      transaction: (_storeNames: string | string[], _mode?: IDBTransactionMode) => {
        let pendingOps = 0
        let completed = false
        const tx: Record<string, unknown> = {
          oncomplete: null as null | (() => void),
          onerror: null as null | (() => void),
          onabort: null as null | (() => void),
          error: null,
        }
        const maybeComplete = () => {
          if (completed || pendingOps > 0) return
          completed = true
          schedule(() => {
            if (typeof tx.oncomplete === 'function') (tx.oncomplete as () => void)()
          })
        }
        const trackOp = (run: () => void) => {
          pendingOps += 1
          schedule(() => {
            run()
            pendingOps -= 1
            maybeComplete()
          })
        }
        tx.objectStore = (name: string) => {
          if (name === 'sessions') {
            return {
              put: (value: { id: string }) => {
                const req: Record<string, unknown> = { result: undefined, onsuccess: null, onerror: null }
                trackOp(() => {
                  sessions.set(value.id, value)
                  if (typeof req.onsuccess === 'function') (req.onsuccess as () => void)()
                })
                return req
              },
              get: (id: string) => {
                const req: Record<string, unknown> = { result: undefined, onsuccess: null, onerror: null }
                trackOp(() => {
                  req.result = sessions.get(id)
                  if (typeof req.onsuccess === 'function') (req.onsuccess as () => void)()
                })
                return req
              },
              delete: (id: string) => {
                const req: Record<string, unknown> = { result: undefined, onsuccess: null, onerror: null }
                trackOp(() => {
                  sessions.delete(id)
                  if (typeof req.onsuccess === 'function') (req.onsuccess as () => void)()
                })
                return req
              },
            }
          }
          return {
            add: (value: Omit<FakeChunkRecord, 'sequence'>) => {
              const req: Record<string, unknown> = { result: undefined, onsuccess: null, onerror: null }
              trackOp(() => {
                const sequence = nextSequence++
                pcmChunks.set(sequence, { ...value, sequence })
                req.result = sequence
                if (typeof req.onsuccess === 'function') (req.onsuccess as () => void)()
              })
              return req
            },
            delete: (sequence: number) => {
              const req: Record<string, unknown> = { result: undefined, onsuccess: null, onerror: null }
              trackOp(() => {
                pcmChunks.delete(sequence)
                if (typeof req.onsuccess === 'function') (req.onsuccess as () => void)()
              })
              return req
            },
            index: () => ({
              getAll: (range: { only: string }) => {
                const req: Record<string, unknown> = { result: [], onsuccess: null, onerror: null }
                trackOp(() => {
                  req.result = [...pcmChunks.values()].filter((chunk) => chunk.sessionId === range.only)
                  if (typeof req.onsuccess === 'function') (req.onsuccess as () => void)()
                })
                return req
              },
              openKeyCursor: (range: { only: string }) => {
                const req: Record<string, unknown> = { result: null, onsuccess: null, onerror: null }
                const keys = [...pcmChunks.values()]
                  .filter((chunk) => chunk.sessionId === range.only)
                  .map((chunk) => chunk.sequence)
                let index = 0
                const step = () => {
                  trackOp(() => {
                    if (index >= keys.length) {
                      req.result = null
                      if (typeof req.onsuccess === 'function') (req.onsuccess as () => void)()
                      return
                    }
                    const primaryKey = keys[index++]
                    req.result = {
                      primaryKey,
                      continue: () => step(),
                    }
                    if (typeof req.onsuccess === 'function') (req.onsuccess as () => void)()
                  })
                }
                step()
                return req
              },
            }),
          }
        }
        // Complete transactions that only issue no-op work.
        schedule(() => maybeComplete())
        return tx
      },
    } as unknown as IDBDatabase
  }

  const fakeIndexedDB = {
    open: () => {
      const req: Record<string, unknown> = {
        result: null,
        error: null,
        onupgradeneeded: null,
        onsuccess: null,
        onerror: null,
      }
      const finishOpen = () => {
        req.result = makeDatabase()
        if (typeof req.onsuccess === 'function') (req.onsuccess as () => void)()
      }
      const gate = options?.pauseOpen?.()
      if (gate) void gate.then(() => schedule(finishOpen))
      else schedule(finishOpen)
      return req
    },
  }

  vi.stubGlobal('indexedDB', fakeIndexedDB)
  vi.stubGlobal('IDBKeyRange', { only: (value: string) => ({ only: value }) })

  return { sessions, pcmChunks }
}

async function flushMicrotasks(turns = 12) {
  for (let i = 0; i < turns; i += 1) {
    await Promise.resolve()
  }
}

afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

describe('deleteHistoryAudio pending PCM cleanup', () => {
  it('cancels a scheduled PCM flush timer so deleted chunks are not re-inserted', async () => {
    vi.useFakeTimers()
    const { pcmChunks } = createFakeIndexedDB()

    // Nonzero PCM16 sample below the 32 KiB immediate-flush threshold schedules the 1s timer.
    queueHistoryPCMChunk('sess-timer', 'input', new Uint8Array([0x01, 0x00, 0x02, 0x00]), 16_000)
    await deleteHistoryAudio(['sess-timer'])

    await vi.advanceTimersByTimeAsync(2_000)
    await flushMicrotasks()

    expect([...pcmChunks.values()].filter((chunk) => chunk.sessionId === 'sess-timer')).toEqual([])
    const loaded = await loadHistoryAudio('sess-timer')
    expect(loaded.input).toBeUndefined()
  })

  it('awaits an in-flight PCM flush write before deleting IndexedDB chunks', async () => {
    let releaseFirstOpen: (() => void) | null = null
    let openCount = 0
    const { pcmChunks } = createFakeIndexedDB({
      pauseOpen: () => {
        openCount += 1
        if (openCount === 1) {
          return new Promise<void>((resolve) => {
            releaseFirstOpen = resolve
          })
        }
        return undefined
      },
    })

    // >= 32 KiB triggers flushPendingPCM immediately; the first IDB open pauses in flight.
    const bigChunk = new Uint8Array(32_000)
    bigChunk.fill(1)
    queueHistoryPCMChunk('sess-inflight', 'input', bigChunk, 16_000)
    await flushMicrotasks()

    let deleteResolved = false
    const deletePromise = deleteHistoryAudio(['sess-inflight']).then(() => {
      deleteResolved = true
    })
    await flushMicrotasks()
    expect(deleteResolved).toBe(false)

    releaseFirstOpen!()
    await deletePromise

    expect([...pcmChunks.values()].filter((chunk) => chunk.sessionId === 'sess-inflight')).toEqual([])
  })

  it('does not cancel pending PCM timers for another session sharing a colon prefix', async () => {
    vi.useFakeTimers()
    const { pcmChunks } = createFakeIndexedDB()

    queueHistoryPCMChunk('sess-prefix', 'input', new Uint8Array([0x01, 0x00, 0x02, 0x00]), 16_000)
    queueHistoryPCMChunk('sess-prefix:other', 'input', new Uint8Array([0x03, 0x00, 0x04, 0x00]), 16_000)

    await deleteHistoryAudio(['sess-prefix'])
    await vi.advanceTimersByTimeAsync(2_000)
    await flushMicrotasks()

    expect([...pcmChunks.values()].filter((chunk) => chunk.sessionId === 'sess-prefix')).toEqual([])
    expect([...pcmChunks.values()].filter((chunk) => chunk.sessionId === 'sess-prefix:other')).toHaveLength(1)
  })
})
