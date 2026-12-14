// @vitest-environment happy-dom
import { afterEach, describe, expect, it, vi } from 'vitest'
import {
  closePrintTab,
  openPrintTab,
  printDocument,
  printStack,
} from './printDocument'

function fakeTab() {
  let html = ''
  const tab = Object.create(Window.prototype) as Window
  let isClosed = false
  const open = vi.fn(() => {
    html = ''
  })
  const write = vi.fn((chunk: string) => {
    html += chunk
  })
  const closeDoc = vi.fn()
  const querySelectorAll = vi.fn(() => [])
  const focus = vi.fn()
  const print = vi.fn()
  const close = vi.fn(() => {
    isClosed = true
  })
  Object.defineProperties(tab, {
    closed: { get: () => isClosed, configurable: true },
    document: {
      value: {
        open,
        write,
        close: closeDoc,
        querySelectorAll,
        readyState: 'complete',
      },
      configurable: true,
    },
    focus: { value: focus, configurable: true },
    print: { value: print, configurable: true },
    close: { value: close, configurable: true },
  })
  return { tab, html: () => html, print, close }
}

afterEach(() => {
  vi.restoreAllMocks()
  document.body.innerHTML = ''
  document.head.innerHTML = ''
})

describe('printDocument', () => {
  it('prints only the document in the tab opened at click time', async () => {
    const { tab, html, print } = fakeTab()
    vi.spyOn(window, 'open').mockReturnValue(tab)
    const inPage = vi.fn()
    window.print = inPage
    document.head.innerHTML = '<style>.sheet{color:red}</style>'
    document.body.innerHTML =
      '<aside>menu</aside><div class="print-only"><div class="print-stack"><section class="sheet">Rekap</section></div></div>'

    openPrintTab()
    await printDocument(
      document.querySelector('.print-stack'),
      'printing-stack',
    )

    expect(html()).toContain('<style>.sheet{color:red}</style>')
    expect(html()).toContain('<body class="printing-stack">')
    expect(html()).toContain('<section class="sheet">Rekap</section>')
    expect(html()).not.toContain('menu')
    expect(print).toHaveBeenCalledOnce()
    expect(inPage).not.toHaveBeenCalled()
  })

  it('falls back to printing the page when the tab was blocked', async () => {
    vi.spyOn(window, 'open').mockReturnValue(null)
    const inPage = vi.fn()
    window.print = inPage
    document.body.innerHTML = '<div class="print-stack"></div>'

    openPrintTab()
    await printDocument(
      document.querySelector('.print-stack'),
      'printing-stack',
    )

    expect(inPage).toHaveBeenCalledOnce()
    expect(document.body.classList.contains('printing-stack')).toBe(false)
  })

  it('keeps one waiting tab when a nested step opens it again', async () => {
    const { tab, print, close } = fakeTab()
    const open = vi.spyOn(window, 'open').mockReturnValue(tab)
    document.body.innerHTML = '<div class="print-stack"></div>'

    openPrintTab()
    openPrintTab()
    await printDocument(
      document.querySelector('.print-stack'),
      'printing-stack',
    )

    expect(open).toHaveBeenCalledOnce()
    expect(close).not.toHaveBeenCalled()
    expect(print).toHaveBeenCalledOnce()
  })

  it('prints the page and closes the waiting tab when the document is not in the page', async () => {
    const { tab, print, close } = fakeTab()
    vi.spyOn(window, 'open').mockReturnValue(tab)
    const inPage = vi.fn()
    window.print = inPage

    openPrintTab()
    await printStack()

    expect(close).toHaveBeenCalledOnce()
    expect(print).not.toHaveBeenCalled()
    expect(inPage).toHaveBeenCalledOnce()
  })

  it('closes the waiting tab when there is nothing to print', () => {
    const { tab, close } = fakeTab()
    vi.spyOn(window, 'open').mockReturnValue(tab)

    openPrintTab()
    closePrintTab()

    expect(close).toHaveBeenCalledOnce()
  })
})
