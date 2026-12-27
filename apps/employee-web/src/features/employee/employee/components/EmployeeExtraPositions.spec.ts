// @vitest-environment happy-dom
import { Select } from '@mts241alikhlash/ui/select'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { ref } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { employeeApi } from '../api/employeeApi'
import EmployeeExtraPositions from './EmployeeExtraPositions.vue'

const permissions = ref<string[]>([])

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (code: string) => permissions.value.includes(code),
  }),
}))

function position(id: string, name: string) {
  return {
    id,
    name,
    isActive: true,
    categoryId: 'category-1',
    category: { id: 'category-1', code: 'EDUCATOR', name: 'Pendidik' },
  }
}

const TEACHER = position('position-1', 'Guru')
const LIBRARIAN = position('position-2', 'Pustakawan')
const OPERATOR = position('position-3', 'Operator')

function held(held: typeof TEACHER, isPrimary: boolean) {
  return {
    id: `link-${held.id}`,
    positionId: held.id,
    hireDate: '2026-07-01',
    isPrimary,
    position: held,
  }
}

function mountExtra() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(EmployeeExtraPositions, {
    props: {
      employeeId: 'employee-1',
      positions: [TEACHER, LIBRARIAN, OPERATOR],
    },
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
}

enableAutoUnmount(afterEach)

describe('EmployeeExtraPositions', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    permissions.value = ['employees.create', 'employees.delete']
    vi.spyOn(employeeApi, 'listPositions').mockResolvedValue([
      held(TEACHER, true),
      held(LIBRARIAN, false),
    ])
  })

  it('lists the extra positions without the main one, and removes one', async () => {
    const remove = vi
      .spyOn(employeeApi, 'removePosition')
      .mockResolvedValue(undefined)
    const wrapper = mountExtra()
    await flushPromises()

    expect(wrapper.findAll('li').map((item) => item.text())).toEqual([
      'Pustakawan',
    ])
    await wrapper
      .get('[aria-label="Hapus jabatan Pustakawan"]')
      .trigger('click')
    await flushPromises()
    expect(remove).toHaveBeenCalledWith('employee-1', 'link-position-2')
  })

  it('adds the chosen position beside the main one', async () => {
    const create = vi
      .spyOn(employeeApi, 'createPosition')
      .mockResolvedValue(held(OPERATOR, false))
    const wrapper = mountExtra()
    await flushPromises()

    wrapper.getComponent(Select).vm.$emit('update:modelValue', OPERATOR.id)
    await flushPromises()
    expect(create).toHaveBeenCalledWith(
      'employee-1',
      expect.objectContaining({ positionId: OPERATOR.id, isPrimary: false }),
    )
  })

  it('offers nothing the user may not do', async () => {
    permissions.value = []
    const wrapper = mountExtra()
    await flushPromises()

    expect(wrapper.text()).toContain('Pustakawan')
    expect(wrapper.find('button').exists()).toBe(false)
  })

  it('says so when the positions cannot be loaded', async () => {
    vi.spyOn(employeeApi, 'listPositions').mockRejectedValue(new Error('down'))
    const wrapper = mountExtra()
    await flushPromises()

    expect(wrapper.get('[role="alert"]').text()).toContain('belum dapat dimuat')
  })
})
