// @vitest-environment happy-dom
import { expect, it, vi } from 'vitest'
import { openPrintTab, printDocument } from './printDocument'

it('writes the page title as text into the print tab', async () => {
  const written: string[] = []
  const tab = {
    closed: false,
    document: {
      open: vi.fn(),
      write: (html: string) => written.push(html),
      close: vi.fn(),
      querySelectorAll: () => [],
    },
    focus: vi.fn(),
    print: vi.fn(),
  }
  vi.spyOn(window, 'open').mockReturnValue(tab as unknown as Window)
  document.title = 'ASAS </title><img src=x>'

  openPrintTab()
  await printDocument(document.createElement('main'), 'printing-stack')

  expect(written[1]).toContain(
    '<title>ASAS &lt;/title&gt;&lt;img src=x&gt;</title>',
  )
  expect(tab.print).toHaveBeenCalledOnce()
})
