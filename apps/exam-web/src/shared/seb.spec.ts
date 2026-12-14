// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  SEB_EXIT_PATH,
  SebOutdatedError,
  isInSeb,
  readSebProof,
  sebQuitUrl,
  sebVersion,
  waitForSeb,
} from './seb'

interface SebGlobal {
  version?: string
  security: {
    configKey: string
    updateKeys?: (callback: () => void) => void
  }
}

declare global {
  interface Window {
    SafeExamBrowser?: SebGlobal
  }
}

function stubSeb(value: SebGlobal | undefined) {
  Object.defineProperty(window, 'SafeExamBrowser', {
    value,
    configurable: true,
    writable: true,
  })
}

describe('seb', () => {
  beforeEach(() => {
    vi.useRealTimers()
    vi.unstubAllEnvs()
    window.history.replaceState(null, '', '/my-exams/token?x=1#frag')
  })

  afterEach(() => {
    stubSeb(undefined)
    delete window.SafeExamBrowser
    vi.useRealTimers()
    vi.unstubAllEnvs()
  })

  it('reports outside SEB', async () => {
    expect(isInSeb()).toBe(false)
    expect(sebVersion()).toBeNull()
    await expect(readSebProof()).resolves.toBeNull()
  })

  it('reports the SEB version when present', () => {
    stubSeb({ version: '3.4.0', security: { configKey: 'abc' } })
    expect(isInSeb()).toBe(true)
    expect(sebVersion()).toBe('3.4.0')
  })

  it('calls updateKeys and resolves with the config key after the callback', async () => {
    stubSeb({
      security: {
        configKey: 'key-after-update',
        updateKeys: (callback) => {
          callback()
        },
      },
    })
    await expect(readSebProof()).resolves.toEqual({
      configKeyHash: 'key-after-update',
      pageUrl: 'http://localhost:3000/my-exams/token?x=1',
    })
  })

  it('reads configKey directly when updateKeys is absent', async () => {
    stubSeb({ security: { configKey: 'direct-key' } })
    await expect(readSebProof()).resolves.toEqual({
      configKeyHash: 'direct-key',
      pageUrl: 'http://localhost:3000/my-exams/token?x=1',
    })
  })

  it('rejects with SebOutdatedError when configKey is empty', async () => {
    stubSeb({ security: { configKey: '' } })
    await expect(readSebProof()).rejects.toBeInstanceOf(SebOutdatedError)
  })

  it('falls through after 2 seconds when updateKeys never calls back', async () => {
    vi.useFakeTimers()
    stubSeb({
      security: {
        configKey: 'timeout-key',
        updateKeys: () => undefined,
      },
    })
    const pending = readSebProof()
    await vi.advanceTimersByTimeAsync(2000)
    await expect(pending).resolves.toEqual({
      configKeyHash: 'timeout-key',
      pageUrl: 'http://localhost:3000/my-exams/token?x=1',
    })
  })

  it('is an Error subclass', () => {
    expect(new SebOutdatedError()).toBeInstanceOf(Error)
  })

  it('does not wait when the browser is not SEB', async () => {
    expect(await waitForSeb(50, 10)).toBe(false)
  })

  it('waits for a late SEB object when the user agent says SEB', async () => {
    vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue(
      'Mozilla/5.0 SEB/3.10.3',
    )
    setTimeout(() => stubSeb({ security: { configKey: 'k' } }), 30)
    expect(await waitForSeb(500, 10)).toBe(true)
    expect(isInSeb()).toBe(true)
  })

  it('lets a SEB user agent through when the object never appears', async () => {
    vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue(
      'Mozilla/5.0 SEB/3.10.3',
    )
    expect(await waitForSeb(40, 10)).toBe(true)
    expect(isInSeb()).toBe(false)
  })

  it('resolves sebQuitUrl from env or SEB origin fallback', () => {
    vi.stubEnv('VITE_SEB_QUIT_URL', 'https://quit.example/done')
    expect(sebQuitUrl()).toBe('https://quit.example/done')

    vi.stubEnv('VITE_SEB_QUIT_URL', '')
    expect(sebQuitUrl()).toBeNull()

    stubSeb({ security: { configKey: 'k' } })
    expect(sebQuitUrl()).toBe(`${window.location.origin}${SEB_EXIT_PATH}`)
  })
})
