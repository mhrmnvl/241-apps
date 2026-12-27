import { expect, test as setup } from '@playwright/test'
import { accountPassword, loginOf, ROLES, sessionOf } from '../../src/accounts'
import { address } from '../../src/site'

for (const { code } of ROLES) {
  setup(`sign in ${code}`, async ({ request }) => {
    const answer = await request.post(address('account', '/sso/login'), {
      data: { login: loginOf(code), password: accountPassword() },
      headers: { Origin: address('account', '') },
    })
    expect(answer.status()).toBe(204)
    await request.storageState({ path: sessionOf(code) })
  })
}
