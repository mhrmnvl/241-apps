import { describe, expect, it } from 'vitest'
import type { Router } from 'vue-router'
import { openPage, pagePaths } from './openPage'

export function testEveryPage(
  router: Router,
  { toastIsEnough = [] }: { toastIsEnough?: string[] } = {},
): void {
  describe.each(pagePaths(router))('%s', (path) => {
    it('opens with data', async () => {
      const page = await openPage(router, path, 'answer')
      expect(page.problems).toEqual([])
      expect(page.text.trim()).not.toBe('')
      expect(page.text).not.toContain('belum bisa dimuat')
    })

    it('says so when the services are down', async () => {
      const page = await openPage(router, path, 'down')
      expect(page.problems).toEqual([])
      if (page.requests.length === 0) return
      const toldBy = page.hasToast ? 'toast' : 'nothing'
      expect(page.hasAlert ? 'alert' : toldBy, page.requests.join(', ')).toBe(
        toastIsEnough.includes(path) ? 'toast' : 'alert',
      )
    })
  })
}
