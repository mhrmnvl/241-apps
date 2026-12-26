import { afterEach, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import { resetOutageNotifications } from '@mts241alikhlash/web-shared/utils/notify-outage'
import { queryClient } from './client'

const OUTAGE = { response: { status: 503 } }

const load = (failure: unknown) =>
  queryClient
    .fetchQuery({
      queryKey: ['classrooms'],
      queryFn: () => Promise.reject(failure as Error),
      retry: false,
    })
    .catch(() => null)

afterEach(() => {
  queryClient.clear()
  resetOutageNotifications()
  vi.restoreAllMocks()
})

it('says that a service is down when a first load fails', async () => {
  const shown = vi.spyOn(toast, 'error')
  await load(OUTAGE)
  expect(shown).toHaveBeenCalledOnce()
})

it('stays quiet while older data is still on the screen', async () => {
  const shown = vi.spyOn(toast, 'error')
  queryClient.setQueryData(['classrooms'], ['VII-A'])
  await load(OUTAGE)
  expect(shown).not.toHaveBeenCalled()
})

it('leaves a refused request to the page', async () => {
  const shown = vi.spyOn(toast, 'error')
  await load({ response: { status: 403 } })
  expect(shown).not.toHaveBeenCalled()
})
