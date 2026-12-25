import { escapeHtml } from '@mts241alikhlash/web-shared/utils/escape-html'

const IMAGE_TIMEOUT_MS = 8000

const TAB_STYLE =
  '<style>.print-only{display:block!important}@media screen{html,body{background:#fff}}</style>'

let pending: Window | null = null

export function openPrintTab(): void {
  if (pending !== null && !pending.closed) return
  pending = window.open('', '_blank')
  pending?.document.write(
    '<!doctype html><title>Menyiapkan dokumen</title><p style="font:16px sans-serif;padding:24px">Menyiapkan dokumen…</p>',
  )
}

export function closePrintTab(): void {
  pending?.close()
  pending = null
}

async function imagesLoaded(doc: Document): Promise<void> {
  const images = [...doc.querySelectorAll<HTMLImageElement>('img')].filter(
    (image) => !image.complete,
  )
  if (images.length === 0) return
  await Promise.race([
    Promise.all(
      images.map(
        (image) =>
          new Promise<void>((resolve) => {
            image.addEventListener('load', () => resolve(), { once: true })
            image.addEventListener('error', () => resolve(), { once: true })
          }),
      ),
    ),
    new Promise<void>((resolve) => setTimeout(resolve, IMAGE_TIMEOUT_MS)),
  ])
}

export async function printDocument(
  root: Element | null,
  bodyClass: string,
): Promise<void> {
  const tab = pending
  pending = null
  if (root === null || tab === null || tab.closed) {
    tab?.close()
    document.body.classList.add(bodyClass)
    window.print()
    document.body.classList.remove(bodyClass)
    return
  }
  const styles = [...document.querySelectorAll('style, link[rel="stylesheet"]')]
    .map((node) => node.outerHTML)
    .join('')
  tab.document.open()
  tab.document.write(
    `<!doctype html><html lang="id"><head><meta charset="utf-8"><base href="${window.location.origin}/"><title>${escapeHtml(document.title)}</title>${styles}${TAB_STYLE}</head><body class="${bodyClass}">${root.outerHTML}</body></html>`,
  )
  tab.document.close()
  await imagesLoaded(tab.document)
  tab.focus()
  tab.print()
}

export async function printStack(): Promise<void> {
  const root =
    document.querySelector('.print-only .print-stack') ??
    document.querySelector('.print-stack') ??
    document.querySelector('.print-only')
  await printDocument(root, 'printing-stack')
}
