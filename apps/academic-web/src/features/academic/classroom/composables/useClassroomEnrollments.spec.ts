// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, ref } from 'vue'
import { studentEnrollmentApi } from '../api/studentEnrollmentApi'
import { useClassroomEnrollments } from './useClassroomEnrollments'

function openClassroom() {
  const captured: { state?: ReturnType<typeof useClassroomEnrollments> } = {}
  const Host = defineComponent({
    setup() {
      captured.state = useClassroomEnrollments(
        ref('7a'),
        ref('ganjil'),
        ref(true),
      )
      return () => h('div')
    },
  })
  mount(Host, {
    global: { plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]] },
  })
  return captured.state!
}

describe('useClassroomEnrollments', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
  })

  it('removes every selected student in one request', async () => {
    const remove = vi
      .spyOn(studentEnrollmentApi, 'removeBulk')
      .mockResolvedValue()
    const ids = Array.from({ length: 30 }, (_, index) => `enrollment-${index}`)

    expect(await openClassroom().unenroll(ids)).toBe(true)
    expect(remove).toHaveBeenCalledExactlyOnceWith(ids)
  })

  it('reports a refused removal', async () => {
    vi.spyOn(studentEnrollmentApi, 'removeBulk').mockRejectedValue(
      new Error('refused'),
    )
    expect(await openClassroom().unenroll(['enrollment-1'])).toBe(false)
  })
})
