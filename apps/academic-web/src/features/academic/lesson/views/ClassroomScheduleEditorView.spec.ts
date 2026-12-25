// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { classroomApi } from '@/features/academic/classroom'
import { subjectApi } from '@/features/academic/subject'
import { timeSlotApi } from '@/features/academic/time-slot'
import { lessonApi } from '../api/lessonApi'
import ClassroomScheduleEditorView from './ClassroomScheduleEditorView.vue'

async function openEditor() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/learning/lesson/:classroomId',
        component: ClassroomScheduleEditorView,
      },
    ],
  })
  await router.push('/learning/lesson/class-1')
  const wrapper = mount(
    {
      components: { ClassroomScheduleEditorView, TooltipProvider },
      template:
        '<TooltipProvider><ClassroomScheduleEditorView /></TooltipProvider>',
    },
    { global: { plugins: [router] } },
  )
  await flushPromises()
  return wrapper
}

describe('ClassroomScheduleEditorView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    setActivePinia(createPinia())
    useAuthStore().user = {
      permissions: [
        'classrooms.read',
        'time-slots.read',
        'subjects.read',
        'schedules.read',
        'schedules.update',
      ],
    } as ReturnType<typeof useAuthStore>['user']
    vi.spyOn(classroomApi, 'getById').mockRejectedValue(new Error('offline'))
    vi.spyOn(subjectApi, 'list').mockResolvedValue([])
    vi.spyOn(timeSlotApi, 'list').mockResolvedValue([])
    vi.spyOn(lessonApi, 'listByClassroom').mockResolvedValue([])
  })

  it('offers a retry instead of an empty schedule that could be saved over the real one', async () => {
    const wrapper = await openEditor()

    const buttons = () => wrapper.findAll('button').map((item) => item.text())
    expect(buttons()).not.toContain('Simpan Perubahan')
    expect(wrapper.text()).toContain('Jadwal kelas belum bisa dimuat')

    vi.spyOn(classroomApi, 'getById').mockResolvedValue({
      id: 'class-1',
      code: '7A',
    } as Awaited<ReturnType<typeof classroomApi.getById>>)
    await wrapper
      .findAll('button')
      .find((item) => item.text() === 'Coba lagi')!
      .trigger('click')
    await flushPromises()
    expect(buttons()).toContain('Simpan Perubahan')
  })
})
