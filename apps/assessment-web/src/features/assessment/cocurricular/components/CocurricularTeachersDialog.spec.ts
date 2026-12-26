// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { toast } from 'vue-sonner'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { cocurricularTeacherApi } from '../api/cocurricularTeacherApi'
import CocurricularTeachersDialog from './CocurricularTeachersDialog.vue'

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

vi.mock('../api/cocurricularTeacherApi', () => ({
  cocurricularTeacherApi: {
    candidates: vi.fn(),
    assigned: vi.fn(),
    save: vi.fn(),
  },
}))

const api = vi.mocked(cocurricularTeacherApi)
const teacher = (id: string, name: string, isActive = true) => ({
  id,
  name,
  isActive,
  userId: `user-${id}`,
  nip: null,
  username: null,
})

async function mountDialog() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(CocurricularTeachersDialog, {
    props: {
      open: true,
      classroomId: 'cls-1',
      classroomCode: '7A',
      semesterId: 'sem-1',
    },
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: {
        Dialog: { template: '<div><slot /></div>' },
        DialogContent: { template: '<div><slot /></div>' },
        DialogHeader: { template: '<div><slot /></div>' },
        DialogTitle: { template: '<h2><slot /></h2>' },
        DialogDescription: { template: '<p><slot /></p>' },
        DialogBody: { template: '<div><slot /></div>' },
        DialogFooter: { template: '<div><slot /></div>' },
      },
    },
  })
  await flushPromises()
  return wrapper
}

describe('CocurricularTeachersDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    api.candidates.mockResolvedValue([
      teacher('emp-2', 'Budi Santoso'),
      teacher('emp-1', 'Aminah'),
      teacher('emp-3', 'Cahya', false),
      teacher('emp-4', 'Dedi', false),
    ])
    api.assigned.mockResolvedValue(['emp-1', 'emp-3'])
    api.save.mockResolvedValue([])
  })

  it('shows active teachers and those already assigned, and saves the choice', async () => {
    const wrapper = await mountDialog()
    expect(api.assigned).toHaveBeenCalledWith('cls-1', 'sem-1')
    const rows = wrapper.findAll('label')
    expect(rows.map((row) => row.text())).toEqual([
      'Aminah',
      'Budi Santoso',
      'Cahya (Nonaktif)',
    ])

    await rows[1]?.get('[role="checkbox"]').trigger('click')
    await rows[2]?.get('[role="checkbox"]').trigger('click')
    await wrapper.get('[data-testid="save-teachers"]').trigger('click')
    await flushPromises()
    expect(api.save).toHaveBeenCalledWith('cls-1', 'sem-1', ['emp-1', 'emp-2'])
    expect(toast.success).toHaveBeenCalledWith('Guru kokurikuler disimpan.')
    expect(wrapper.emitted('update:open')).toEqual([[false]])
  })

  it('narrows the list by name without losing the choice', async () => {
    const wrapper = await mountDialog()
    await wrapper.get('input[type="search"]').setValue('budi')
    expect(wrapper.findAll('label').map((row) => row.text())).toEqual([
      'Budi Santoso',
    ])
    await wrapper.get('[data-testid="save-teachers"]').trigger('click')
    await flushPromises()
    expect(api.save).toHaveBeenCalledWith('cls-1', 'sem-1', ['emp-1', 'emp-3'])
  })

  it('cannot save while the assigned teachers are unknown', async () => {
    api.assigned.mockRejectedValue(new Error('down'))
    const wrapper = await mountDialog()
    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    expect(
      wrapper.get('[data-testid="save-teachers"]').attributes('disabled'),
    ).toBeDefined()
  })
})
