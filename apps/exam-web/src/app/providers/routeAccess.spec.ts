// @vitest-environment happy-dom
import { expect, it } from 'vitest'
import { recordRouteAccess } from '@mts241alikhlash/platform/auth/testing'
import router from './router'

it('keeps who can open each route', async () => {
  const access = await recordRouteAccess(router)
  await expect(`${JSON.stringify(access, null, 2)}\n`).toMatchFileSnapshot(
    './routeAccess.json',
  )
})
