import type { Page, Request, Response } from '@playwright/test'
import { appAt } from './site'

const QUIET_MS = 250
export const SEARCH_DELAY_MS = 600
const EXPECTED_BEFORE_SIGN_IN = '/auth/refresh'

export interface Watch {
  problems: () => Promise<string[]>
  settled: (quiet?: number) => Promise<void>
}

async function describe(response: Response): Promise<string> {
  const { pathname } = new URL(response.url())
  const body = await response.text().catch(() => '')
  return `${response.status()} ${response.request().method()} ${pathname} ${body.slice(0, 160)}`
}

function isProblem(response: Response): boolean {
  if (response.status() < 400 || response.status() === 404) return false
  return (
    appAt(response.url()) !== undefined &&
    new URL(response.url()).pathname !== EXPECTED_BEFORE_SIGN_IN
  )
}

export function watch(page: Page): Watch {
  const found: Promise<string>[] = []
  const running = new Set<Request>()
  let lastChange = Date.now()

  function finish(request: Request) {
    running.delete(request)
    lastChange = Date.now()
  }

  page.on('request', (request) => {
    if (appAt(request.url())) running.add(request)
    lastChange = Date.now()
  })
  page.on('requestfinished', finish)
  page.on('requestfailed', finish)
  page.on('pageerror', (error) => {
    found.push(Promise.resolve(`script error: ${error.message}`))
  })
  page.on('response', (response) => {
    if (isProblem(response)) found.push(describe(response))
  })

  return {
    problems: () => Promise.all(found.splice(0)),
    async settled(quiet = QUIET_MS) {
      await page.waitForTimeout(quiet)
      const limit = Date.now() + 15_000
      while (Date.now() < limit) {
        if (running.size === 0 && Date.now() - lastChange > quiet) return
        await page.waitForTimeout(100)
      }
    },
  }
}
