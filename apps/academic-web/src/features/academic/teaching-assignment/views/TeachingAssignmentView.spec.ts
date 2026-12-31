// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { ActionCell, AppCombobox, SearchInput } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { h } from 'vue'
import TeachingAssignmentFormDialog from '../components/TeachingAssignmentFormDialog.vue'
import { employeeRosterApi } from '@/features/academic/shared/roster/rosterApi'
import { classroomApi } from '@/features/academic/classroom'

const api = vi.hoisted(() => ({
  listPage: vi.fn(),
  listMinePage: vi.fn(),
  update: vi.fn(),
  create: vi.fn(),
}))

vi.mock('../api/teachingAssignmentApi', () => ({ teachingAssignmentApi: api }))

import TeachingAssignmentView from './TeachingAssignmentView.vue'

const emptyPage = { data: [], meta: { total: 0, page: 1, limit: 20 } }

async function mountView(permissions: string[], path = '/') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: TeachingAssignmentView }],
  })
  await router.push(path)
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser({
    id: 'u1',
    username: 'kurikulum',
    isActive: true,
    name: 'Kurikulum',
    roles: [],
    permissions,
  })
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(TooltipProvider, {
    slots: { default: () => h(TeachingAssignmentView) },
    global: { plugins: [pinia, router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return { wrapper, router }
}

enableAutoUnmount(afterEach)

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
  api.listPage.mockResolvedValue(emptyPage)
  api.listMinePage.mockResolvedValue(emptyPage)
  vi.spyOn(employeeRosterApi, 'list').mockResolvedValue([])
})

afterEach(() => {
  vi.useRealTimers()
  vi.clearAllMocks()
  vi.restoreAllMocks()
})

describe('TeachingAssignmentView', () => {
  it('keeps both classroom ticks and sends both IDs on create', async () => {
    const grade = { id: 'g', level: 7, name: 'VII', isActive: true }
    const academicYear = { id: 'y', name: '2026/2027', isActive: true }
    vi.spyOn(classroomApi, 'list').mockResolvedValue(
      ['A', 'B'].map((id) => ({
        id,
        grade,
        academicYear,
        gradeId: grade.id,
        academicYearId: academicYear.id,
        code: `VII ${id}`,
        displayName: `VII ${id}`,
        capacity: 30,
        classroomSupervisors: [],
        isActive: true,
      })),
    )
    api.create.mockResolvedValue({ created: [], skipped: [] })
    const { wrapper } = await mountView([
      'teaching-assignments.create',
      'classrooms.read',
      'employees.read',
    ])
    await wrapper
      .findAll('button')
      .find((b) => b.text() === 'Tambah')
      ?.trigger('click')
    await flushPromises()
    const dialog = wrapper.getComponent(TeachingAssignmentFormDialog)
    const choices = dialog.findAllComponents(AppCombobox)
    choices.forEach((choice, i) =>
      choice.vm.$emit('update:modelValue', ['teacher', 'subject', 'term'][i]),
    )
    const body = document.querySelector('[role="dialog"]')
    if (!body) throw new Error('Missing assignment dialog')
    const boxes = [
      ...body.querySelectorAll<HTMLButtonElement>('[role="checkbox"]'),
    ]
    expect(boxes).toHaveLength(2)
    for (const box of boxes) {
      box.click()
      await flushPromises()
    }
    expect
      .soft(boxes.map((box) => box.getAttribute('aria-checked')))
      .toEqual(['true', 'true'])
    body.querySelector<HTMLButtonElement>('button[type="submit"]')?.click()
    await flushPromises()
    expect(api.create).toHaveBeenCalledWith(
      expect.objectContaining({ classroomIds: ['A', 'B'] }),
    )
  })
  async function openEdit(canChangeScope: boolean) {
    const item = {
      id: 'a1',
      employeeId: 'teacher',
      classroomId: 'class',
      subjectId: 'sub',
      semesterId: 'term',
      classroom: { id: 'class', code: 'VII A', grade: { name: 'VII' } },
      semester: { id: 'term', academicYear: { name: '2026/2027' } },
      subject: { id: 'sub', name: 'Kimia' },
      canChangeScope,
    }
    api.listPage.mockResolvedValue({
      data: [item],
      meta: { ...emptyPage.meta, total: 1 },
    })
    const { wrapper } = await mountView([
      'teaching-assignments.read',
      'teaching-assignments.update',
      'employees.read',
    ])
    wrapper.get('table').getComponent(ActionCell).vm.$emit('edit')
    await flushPromises()
    return wrapper
  }

  it('keeps the recorded scope visible but locks only those three choices', async () => {
    const wrapper = await openEdit(false)
    const dialog = wrapper.getComponent(TeachingAssignmentFormDialog)
    const fields = dialog.findAllComponents(AppCombobox)
    expect(fields.map((field) => field.props('disabled'))).toEqual([
      false,
      true,
      true,
      true,
    ])
    const body = document.querySelector('[role="dialog"]')
    expect(body?.textContent).toContain('Kimia')
    expect(body?.textContent).toContain('VII A')
    expect(body?.textContent).toContain('2026/2027')
    expect(body?.textContent).toMatch(/buat penugasan baru/i)
    expect(
      body?.querySelector<HTMLInputElement>('input[type="number"]')?.disabled,
    ).toBe(false)
  })

  it('explains a conflict when an editable assignment becomes locked during editing', async () => {
    const wrapper = await openEdit(true)
    const dialog = wrapper.getComponent(TeachingAssignmentFormDialog)
    expect(
      dialog
        .findAllComponents(AppCombobox)
        .map((field) => field.props('disabled')),
    ).toEqual([false, false, false, false])
    const code = 'TEACHING_ASSIGNMENT_SCOPE_LOCKED'
    api.update.mockRejectedValueOnce({
      response: { status: 409, data: { code, message: code } },
    })
    dialog.vm.$emit('submit', {
      employeeId: 'teacher',
      subjectId: 'other',
      classroomIds: ['class'],
      semesterId: 'term',
      passingScore: '',
    })
    await flushPromises()
    const alert = document.querySelector('[role="dialog"] [role="alert"]')
    expect(alert?.textContent).toMatch(/buat penugasan baru/i)
    expect(alert?.textContent).not.toContain(code)
  })
  it('asks the server for the teacher and starts again at page one', async () => {
    const { wrapper } = await mountView(
      ['teaching-assignments.read', 'teaching-assignments.read-own'],
      '/?page=3',
    )
    api.listPage.mockClear()
    api.listMinePage.mockClear()

    wrapper.findComponent(SearchInput).vm.$emit('update:modelValue', 'siti ')
    await vi.advanceTimersByTimeAsync(500)
    await flushPromises()

    expect(api.listPage).toHaveBeenLastCalledWith(
      expect.objectContaining({ search: 'siti', page: 1 }),
    )
    expect(api.listMinePage).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('Tidak ada penugasan untuk guru')
  })

  it('shows all assignments when an officer also has their own assignments', async () => {
    const item = (name: string) => ({
      id: name,
      subject: { id: name, name },
      classroom: { id: 'class', code: 'VII A', grade: { name: 'VII' } },
      semester: { id: 'term', academicYear: { name: '2026/2027' } },
    })
    api.listMinePage.mockResolvedValue({
      ...emptyPage,
      data: [item('Matematika')],
    })
    api.listPage.mockResolvedValue({
      ...emptyPage,
      data: [item('Matematika'), item('Bahasa Indonesia')],
    })
    const { wrapper } = await mountView([
      'teaching-assignments.read',
      'teaching-assignments.read-own',
    ])
    expect(wrapper.get('table').text()).toContain('Bahasa Indonesia')
  })

  it('has no teacher search for a teacher who sees only the own list', async () => {
    const { wrapper } = await mountView(
      ['teaching-assignments.read-own'],
      '/?search=siti',
    )
    expect(wrapper.findComponent(SearchInput).exists()).toBe(false)
    expect(api.listMinePage).toHaveBeenCalledOnce()
    expect(api.listPage).not.toHaveBeenCalled()
  })
})
