// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, h } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { schoolUnitTypeApi } from '../api/schoolUnitTypeApi'
import SchoolUnitTypeListView from './SchoolUnitTypeListView.vue'

const held = vi.hoisted(() => ({ perms: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...codes: string[]) =>
      codes.some((code) => held.perms.includes(code)),
  }),
}))

vi.mock('../api/schoolUnitTypeApi', () => ({
  schoolUnitTypeApi: {
    list: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    remove: vi.fn(),
  },
}))

function mountView() {
  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(SchoolUnitTypeListView))
    },
  })
  return mount(Host, {
    global: {
      plugins: [
        [
          VueQueryPlugin,
          {
            queryClient: new QueryClient({
              defaultOptions: { queries: { retry: false } },
            }),
          },
        ],
      ],
    },
  })
}

describe('SchoolUnitTypeListView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(schoolUnitTypeApi.list).mockResolvedValue([
      { id: 't-1', code: 'MTS', name: 'Madrasah Tsanawiyah', isActive: true },
    ])
  })

  it('lists school unit types and gates delete on school-units.update (matching backend)', async () => {
    held.perms = ['school-units.read', 'school-units.update']
    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('Tipe Sekolah')
    expect(wrapper.text()).toContain('MTS')
    const cell = wrapper.get('table').getComponent(ActionCell)
    expect(cell.props('hideEdit')).toBe(false)
    expect(cell.props('hideDelete')).toBe(false)
  })
})
