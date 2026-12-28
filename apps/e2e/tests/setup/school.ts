import { expect, test as setup } from '@playwright/test'
import type { APIRequestContext } from '@playwright/test'
import { accountPassword, sessionOf } from '../../src/accounts'
import { prepareSchool, PUPILS, setPupilPassword } from '../../src/school'
import { address } from '../../src/site'

async function signedIn(request: APIRequestContext, login: string) {
  const answer = await request.post(address('account', '/sso/login'), {
    data: { login, password: accountPassword() },
    headers: { Origin: address('account', '') },
  })
  return answer.status() === 204
}

setup('a classroom with a teacher and two students', async ({
  browser,
  playwright,
}) => {
  setup.setTimeout(240_000)
  await prepareSchool(browser)
  for (const pupil of PUPILS) {
    const request = await playwright.request.newContext()
    if (!(await signedIn(request, pupil.nis))) {
      await setPupilPassword(browser, pupil)
      expect(await signedIn(request, pupil.nis)).toBe(true)
    }
    await request.storageState({ path: sessionOf(pupil.role) })
    await request.dispose()
  }
})
