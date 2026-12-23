// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { mount } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { defineComponent, ref } from 'vue'
import type { CocurricularActivity } from '../types'
import { useCocurricularMutations } from './useCocurricularMutations'

const { toastError } = vi.hoisted(() => ({ toastError: vi.fn() }))

vi.mock('vue-sonner', () => ({
  toast: { error: toastError, success: vi.fn() },
}))
vi.mock('../api/cocurricularApi', () => ({
  cocurricularApi: {
    deleteActivity: () => Promise.reject(new Error('offline')),
  },
}))

it('says why an activity was not deleted and reports the failure', async () => {
  let remove: () => Promise<void> = () => Promise.resolve()
  const activity = { id: 'a1' } as CocurricularActivity
  mount(
    defineComponent({
      setup() {
        const mutations = useCocurricularMutations({
          classroomId: ref('c1'),
          semesterId: ref('s1'),
          openActivityId: ref(null),
          draft: ref({}),
        })
        remove = () => mutations.deleteActivity(activity)
        return () => null
      },
    }),
    {
      global: {
        plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    },
  )
  await expect(remove()).rejects.toThrow('offline')
  expect(toastError).toHaveBeenCalledTimes(1)
})
