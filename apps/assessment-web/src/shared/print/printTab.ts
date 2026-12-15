import { toast } from 'vue-sonner'

const IMAGE_TIMEOUT_MS = 8000
const FONT_TIMEOUT_MS = 5000
const POPUP_BLOCKED_MESSAGE =
  'Pop-up diblokir browser. Izinkan pop-up untuk mencetak dokumen.'

export interface PrintDocumentLike {
  open(): void
  write(html: string): void
  close(): void
  readonly fonts?: { readonly ready: Promise<FontFaceSet | void> }
  querySelectorAll<E extends Element = Element>(
    selectors: string,
  ): NodeListOf<E>
}

export interface PrintWindowLike {
  readonly closed: boolean
  readonly document: PrintDocumentLike
  close(): void
  focus(): void
  print(): void
}

export function openPrintTab(): PrintWindowLike | null {
  const tab = window.open('', '_blank')
  if (!tab) return null
  tab.document.write(
    '<!doctype html><title>Menyiapkan dokumen</title><p style="font:16px sans-serif;padding:24px">Menyiapkan dokumen…</p>',
  )
  return tab
}

export function closePrintTab(tab: PrintWindowLike | null): void {
  if (tab && !tab.closed) {
    tab.close()
  }
}

async function imagesLoaded(doc: PrintDocumentLike): Promise<void> {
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

async function fontsLoaded(doc: PrintDocumentLike): Promise<void> {
  if (!doc.fonts) return
  await Promise.race([
    doc.fonts.ready.then(
      () => undefined,
      () => undefined,
    ),
    new Promise<void>((resolve) => setTimeout(resolve, FONT_TIMEOUT_MS)),
  ])
}

function injectBaseHref(html: string, origin: string): string {
  const baseTag = `<base href="${origin}/">`
  if (/<head\b[^>]*>/i.test(html)) {
    return html.replace(/<head\b[^>]*>/i, (match) => `${match}${baseTag}`)
  }
  return `${baseTag}${html}`
}

export async function writeAndPrintHtml(
  tab: PrintWindowLike | null,
  html: string,
  options?: { afterWrite?: (doc: Document) => void },
): Promise<void> {
  if (!tab || tab.closed) {
    toast.error(POPUP_BLOCKED_MESSAGE)
    return
  }
  tab.document.open()
  tab.document.write(injectBaseHref(html, window.location.origin))
  tab.document.close()
  await Promise.all([imagesLoaded(tab.document), fontsLoaded(tab.document)])
  options?.afterWrite?.(tab.document as Document)
  tab.focus()
  tab.print()
}
