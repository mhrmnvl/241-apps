// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { VueQueryPlugin } from '@tanstack/vue-query'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import { UnsavedChangesDialog } from '@mts241alikhlash/platform/layout'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { classroomApi, type Classroom } from '@/features/academic/classroom'
import {
  teachingAssignmentApi,
  type TeachingAssignment,
} from '@/features/academic/teaching-assignment'
import LessonDayEditorTable from '../components/LessonDayEditorTable.vue'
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
      components: { RouterView, TooltipProvider },
      template: '<TooltipProvider><RouterView /></TooltipProvider>',
    },
    { global: { plugins: [router, VueQueryPlugin] } },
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
        'teaching-assignments.read',
        'schedules.read',
        'schedules.update',
      ],
    } as ReturnType<typeof useAuthStore>['user']
    vi.spyOn(classroomApi, 'getById').mockRejectedValue(new Error('offline'))
    vi.spyOn(teachingAssignmentApi, 'listPage').mockResolvedValue({
      data: [],
      meta: { total: 0, limit: 100, page: 1 },
    })
    vi.spyOn(timeSlotApi, 'list').mockResolvedValue([])
    vi.spyOn(lessonApi, 'listByClassroom').mockResolvedValue([])
  })

  it('offers only assigned subjects and displays the teacher for an existing lesson', async () => {
    vi.mocked(classroomApi.getById).mockResolvedValue({
      id: 'class-1',
      code: '7A',
    } as Classroom)
    const assignment = {
      id: 'a1',
      classroomId: 'class-1',
      subjectId: 'math',
      subject: { id: 'math', name: 'Matematika' },
      semester: { isActive: true },
      employee: { user: { profile: { name: 'Ibu Ayu' } } },
    } as TeachingAssignment
    vi.mocked(teachingAssignmentApi.listPage).mockResolvedValue({
      data: [
        assignment,
        { ...assignment, id: 'other', classroomId: 'class-2' },
        {
          ...assignment,
          id: 'past',
          semester: { ...assignment.semester, isActive: false },
        },
      ],
      meta: { total: 3, limit: 100, page: 1 },
    })
    vi.mocked(lessonApi.listByClassroom).mockResolvedValue([
      {
        id: 'lesson',
        day: 'MONDAY',
        timeSlotId: 'slot',
        timeSlot: {
          id: 'slot',
          typeId: 'lesson',
          name: 'Jam 1',
          order: 1,
          startTime: '08:00',
          endTime: '08:40',
        },
        teachingAssignmentId: assignment.id,
        teachingAssignment: {
          ...assignment,
          employee: {
            id: 'teacher',
            userId: 'user',
            user: assignment.employee?.user,
          },
        },
      },
    ])
    const wrapper = await openEditor()
    expect(wrapper.text()).toContain('Ibu Ayu')
    expect(
      wrapper.getComponent(LessonDayEditorTable).props('subjects'),
    ).toMatchObject([{ id: 'math', name: 'Matematika' }])
    expect(teachingAssignmentApi.listPage).toHaveBeenCalledWith(
      expect.objectContaining({ classroomId: 'class-1' }),
    )
    wrapper.unmount()
  })

  it('warns about changed lessons only until the day is saved', async () => {
    vi.mocked(classroomApi.getById).mockResolvedValue({
      id: 'class-1',
      code: '7A',
    } as Classroom)
    const save = vi
      .spyOn(lessonApi, 'upsertClassroomBatch')
      .mockResolvedValue({ created: 1, day: 'MONDAY' })
    const wrapper = await openEditor()
    try {
      const table = wrapper.getComponent(LessonDayEditorTable)
      table.vm.$emit('addRow')
      table.vm.$emit('updateRow', 0, {
        timeSlotId: 'slot',
        subjectId: 'math',
        teachingAssignmentId: 'assignment',
      })
      await flushPromises()
      expect(
        wrapper
          .findAllComponents(UnsavedChangesDialog)
          .map((dialog) => dialog.props('hasChanges')),
      ).toEqual([true])
      table.vm.$emit('save')
      await flushPromises()
      expect(save).toHaveBeenCalledWith(
        'class-1',
        'MONDAY',
        [
          {
            timeSlotId: 'slot',
            subjectId: 'math',
            teachingAssignmentId: 'assignment',
          },
        ],
        undefined,
      )
      expect(
        wrapper.getComponent(UnsavedChangesDialog).props('hasChanges'),
      ).toBe(false)
    } finally {
      wrapper.unmount()
    }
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
