// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import {
  closePrintTab,
  openPrintTab,
  writeAndPrintHtml,
  type PrintWindowLike,
} from './printTab'

const toastErrorMock = vi.fn()

vi.mock('vue-sonner', () => ({
  toast: {
    error: (...args: unknown[]) => toastErrorMock(...args),
  },
}))

describe('printTab', () => {
  beforeEach(() => {
    toastErrorMock.mockReset()
    vi.restoreAllMocks()
  })

  it('opens a new blank tab synchronously with loading text', () => {
    const write = vi.fn()
    const fakeTab: PrintWindowLike = {
      closed: false,
      document: {
        open: vi.fn(),
        write,
        close: vi.fn(),
        querySelectorAll: (...args: Parameters<Document['querySelectorAll']>) =>
          document.querySelectorAll(...args),
      },
      close: vi.fn(),
      focus: vi.fn(),
      print: vi.fn(),
    }
    const openSpy = vi.spyOn(window, 'open').mockReturnValue(fakeTab as Window)

    const tab = openPrintTab()
    expect(openSpy).toHaveBeenCalledWith('', '_blank')
    expect(tab).toBe(fakeTab)
    expect(write).toHaveBeenCalledWith(
      expect.stringContaining('Menyiapkan dokumen'),
    )
  })

  it('closes an open placeholder tab when closePrintTab is called', () => {
    const close = vi.fn()
    const fakeTab: PrintWindowLike = {
      closed: false,
      document: {
        open: vi.fn(),
        write: vi.fn(),
        close: vi.fn(),
        querySelectorAll: (...args: Parameters<Document['querySelectorAll']>) =>
          document.querySelectorAll(...args),
      },
      close,
      focus: vi.fn(),
      print: vi.fn(),
    }
    closePrintTab(fakeTab)
    expect(close).toHaveBeenCalledTimes(1)
  })

  it('notifies via Indonesian toast without printing AppLayout when popup is blocked', async () => {
    const mainPrint = vi.fn()
    Object.defineProperty(window, 'print', {
      configurable: true,
      writable: true,
      value: mainPrint,
    })

    await writeAndPrintHtml(
      null,
      '<!doctype html><html><head></head><body>Hi</body></html>',
    )

    expect(toastErrorMock).toHaveBeenCalledWith(
      'Pop-up diblokir browser. Izinkan pop-up untuk mencetak dokumen.',
    )
    expect(mainPrint).not.toHaveBeenCalled()
  })

  it('injects base href, runs afterWrite hook, and calls tab.print', async () => {
    const written: string[] = []
    const focus = vi.fn()
    const print = vi.fn()
    const doc = document.implementation.createHTMLDocument('print')
    const fakeTab: PrintWindowLike = {
      closed: false,
      focus,
      print,
      close: vi.fn(),
      document: {
        open: vi.fn(),
        write: (html: string) => {
          written.push(html)
          doc.documentElement.innerHTML = html
        },
        close: vi.fn(),
        querySelectorAll: (...args: Parameters<Document['querySelectorAll']>) =>
          doc.querySelectorAll(...args),
      },
    }

    const afterWrite = vi.fn()
    await writeAndPrintHtml(
      fakeTab,
      '<!doctype html><html><head><title>Test</title></head><body><p>OK</p></body></html>',
      { afterWrite },
    )

    expect(written[0]).toContain(`<base href="${window.location.origin}/">`)
    expect(afterWrite).toHaveBeenCalledTimes(1)
    expect(focus).toHaveBeenCalledTimes(1)
    expect(print).toHaveBeenCalledTimes(1)
  })

  it('waits for images to finish loading before running afterWrite pagination hook', async () => {
    const events: string[] = []
    const doc = document.implementation.createHTMLDocument('print')
    const img = doc.createElement('img')
    Object.defineProperty(img, 'complete', { value: false, configurable: true })

    const fakeTab: PrintWindowLike = {
      closed: false,
      focus: vi.fn(),
      print: () => {
        events.push('print')
      },
      close: vi.fn(),
      document: {
        open: vi.fn(),
        write: () => {
          doc.body.appendChild(img)
        },
        close: vi.fn(),
        querySelectorAll: (...args: Parameters<Document['querySelectorAll']>) =>
          doc.querySelectorAll(...args),
      },
    }

    const promise = writeAndPrintHtml(
      fakeTab,
      '<!doctype html><html><head></head><body><img src="/logo.png"></body></html>',
      {
        afterWrite: () => {
          events.push('afterWrite')
        },
      },
    )

    await Promise.resolve()
    expect(events).toEqual([])

    events.push('imgLoaded')
    img.dispatchEvent(new Event('load'))
    await promise

    expect(events).toEqual(['imgLoaded', 'afterWrite', 'print'])
  })

  it('waits for document.fonts.ready before running afterWrite and tab.print', async () => {
    const events: string[] = []
    let resolveFonts!: () => void
    const fontsReady = new Promise<void>((resolve) => {
      resolveFonts = resolve
    })
    const doc = document.implementation.createHTMLDocument('print')

    const fakeTab: PrintWindowLike = {
      closed: false,
      focus: vi.fn(),
      print: () => {
        events.push('print')
      },
      close: vi.fn(),
      document: {
        open: vi.fn(),
        write: vi.fn(),
        close: vi.fn(),
        fonts: { ready: fontsReady },
        querySelectorAll: (...args: Parameters<Document['querySelectorAll']>) =>
          doc.querySelectorAll(...args),
      },
    }

    const promise = writeAndPrintHtml(
      fakeTab,
      '<!doctype html><html><head></head><body><p>OK</p></body></html>',
      {
        afterWrite: () => {
          events.push('afterWrite')
        },
      },
    )

    await Promise.resolve()
    expect(events).toEqual([])

    events.push('fontsReady')
    resolveFonts()
    await promise

    expect(events).toEqual(['fontsReady', 'afterWrite', 'print'])
  })
})
