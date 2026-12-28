import { createHash } from 'node:crypto'
import type { Page } from '@playwright/test'

export const EXAM_BROWSER_NAME = 'Uji Otomatis'
export const EXAM_BROWSER_KEY = createHash('sha256')
  .update('241-apps browser tests')
  .digest('hex')

export async function useExamBrowser(page: Page) {
  await page.addInitScript((key) => {
    const proofOfPage = async () => {
      const { hash, href } = window.location
      const text = href.slice(0, href.length - hash.length) + key
      const bytes = new TextEncoder().encode(text)
      const digest = await crypto.subtle.digest('SHA-256', bytes)
      return Array.from(new Uint8Array(digest), (byte) =>
        byte.toString(16).padStart(2, '0'),
      ).join('')
    }
    const security = {
      configKey: '',
      updateKeys(done: () => void) {
        void proofOfPage().then((proof) => {
          security.configKey = proof
          done()
        })
      },
    }
    Object.assign(window, { SafeExamBrowser: { version: 'e2e', security } })
  }, EXAM_BROWSER_KEY)
}
