import { randomBytes } from 'node:crypto'
import { writeFileSync } from 'node:fs'
import { expect, test as setup } from '@playwright/test'
import type { APIRequestContext } from '@playwright/test'
import { ACCOUNTS_FILE, loginOf, ROLES } from '../../src/accounts'
import { signIn } from '../../src/session'
import { address } from '../../src/site'
import type { App } from '../../src/site'

const COMES_WITH: Partial<Record<string, string>> = {
  HOMEROOM_TEACHER: 'TEACHER',
}

interface Named {
  id: string
  username?: string
  code?: string
}

function caller(request: APIRequestContext, token: string) {
  return async function call<Answer>(
    app: App,
    method: 'GET' | 'POST' | 'PATCH',
    path: string,
    data?: Record<string, string>,
  ): Promise<Answer> {
    const answer = await request.fetch(address(app, path), {
      method,
      data,
      headers: { Authorization: `Bearer ${token}`, Origin: address(app, '') },
    })
    const text = await answer.text()
    const alreadyGiven = answer.status() === 409 && path.endsWith('/assign')
    expect(answer.ok() || alreadyGiven, `${method} ${path}: ${text}`).toBe(true)
    return (text ? (JSON.parse(text) as { data: Answer }).data : null) as Answer
  }
}

setup('one account for each role', async ({ page }) => {
  setup.setTimeout(300_000)
  const admin = process.env.E2E_ADMIN_PASSWORD
  if (!admin) throw new Error('Set E2E_ADMIN_PASSWORD for this one run')
  const password = randomBytes(18).toString('base64url')
  const exchange = page.waitForResponse('**/sso/exchange')
  await signIn(page, 'admin', 'admin', admin)
  const { data } = (await (await exchange).json()) as {
    data: { accessToken: string }
  }
  const call = caller(page.request, data.accessToken)

  const users = await call<Named[]>(
    'admin',
    'GET',
    '/users?search=e2e.&limit=100',
  )
  const roles = await call<Named[]>('admin', 'GET', '/roles?limit=100')
  const [kind] = await call<Named[]>('employee', 'GET', '/employment-types')
  for (const [index, { code, name }] of ROLES.entries()) {
    const username = loginOf(code)
    let userId = users.find((user) => user.username === username)?.id
    if (userId) {
      await call('admin', 'PATCH', `/users/${userId}`, { password })
    } else {
      const person = {
        username,
        password,
        name: `Uji Otomatis ${name}`,
        nik: `98${String(index + 1).padStart(14, '0')}`,
        gender: 'MALE',
        birthPlace: 'Bandung',
        birthDate: '1990-01-15',
        employmentTypeId: kind!.id,
      }
      const made = await call<{ userId: string }>(
        'employee',
        'POST',
        '/employees',
        person,
      )
      userId = made.userId
    }
    const given = [code, COMES_WITH[code]]
    for (const role of roles.filter((one) => given.includes(one.code)))
      await call('admin', 'POST', `/roles/${role.id}/assign`, { userId })
  }
  writeFileSync(ACCOUNTS_FILE, `E2E_PASSWORD=${password}\n`, { mode: 0o600 })
})
