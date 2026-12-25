// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter } from 'vue-router'
import { employmentTypeApi } from '@/features/employee/employment-type/api/employmentTypeApi'
import { positionFormSchema } from '@/features/employee/position/schemas/positionSchema'
import EmploymentTypeListView from '@/features/employee/employment-type/views/EmploymentTypeListView.vue'
import PositionCategoryListView from '@/features/employee/position-category/views/PositionCategoryListView.vue'
import { employmentTypeRoutes } from '@/features/employee/employment-type/routes'
import { positionCategoryRoutes } from '@/features/employee/position-category/routes'
import { positionRoutes } from '@/features/employee/position/routes'

const heldPermissions = new Set<string>()

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => heldPermissions.has(perm),
  }),
}))

vi.mock('@/features/employee/employment-type/api/employmentTypeApi', () => ({
  employmentTypeApi: {
    list: vi.fn().mockResolvedValue({
      data: [{ id: 'et-1', code: 'GTY', name: 'Guru Tetap Yayasan' }],
      meta: { total: 1, page: 1, limit: 10 },
    }),
    create: vi.fn(),
    update: vi.fn(),
    remove: vi.fn(),
  },
}))

vi.mock(
  '@/features/employee/position-category/api/positionCategoryApi',
  () => ({
    positionCategoryApi: {
      list: vi.fn().mockResolvedValue({
        data: [{ id: 'pc-1', code: 'ACADEMIC', name: 'Akademik' }],
        meta: { total: 1, page: 1, limit: 10 },
      }),
      create: vi.fn(),
      update: vi.fn(),
      remove: vi.fn(),
    },
  }),
)

async function mountWithRouter(component: object, path: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path, component }],
  })
  await router.push(path)
  await router.isReady()
  const wrapper = mount(component, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient: new QueryClient() }]],
    },
  })
  await flushPromises()
  return wrapper
}

describe('employee reference data modules', () => {
  it('aligns route permissions with Rust backends (employment-types.read and positions.read)', () => {
    expect(employmentTypeRoutes[0]?.meta?.requiredPermission).toBe(
      'employment-types.read',
    )
    expect(positionCategoryRoutes[0]?.meta?.requiredPermission).toBe(
      'positions.read',
    )
    expect(positionRoutes[0]?.meta?.requiredPermission).toBe('positions.read')
  })

  it('validates the position form', () => {
    expect(
      positionFormSchema.safeParse({ name: '', categoryId: '', isActive: true })
        .success,
    ).toBe(false)
    expect(
      positionFormSchema.safeParse({
        name: 'Guru Mapel',
        categoryId: 'pc-1',
        isActive: true,
      }).success,
    ).toBe(true)
  })

  it('gates EmploymentTypeListView create button on employment-types.create', async () => {
    heldPermissions.clear()
    heldPermissions.add('employment-types.read')
    const readonlyView = await mountWithRouter(
      EmploymentTypeListView,
      '/contract-types',
    )
    expect(readonlyView.text()).toContain('Guru Tetap Yayasan')
    expect(
      readonlyView.find('[data-testid="reference-add-button"]').exists(),
    ).toBe(false)

    heldPermissions.add('employment-types.create')
    const writeView = await mountWithRouter(
      EmploymentTypeListView,
      '/contract-types',
    )
    expect(
      writeView.find('[data-testid="reference-add-button"]').exists(),
    ).toBe(true)
  })

  it('sends only the code and name of a new employment type', async () => {
    heldPermissions.clear()
    heldPermissions.add('employment-types.create')
    const wrapper = await mountWithRouter(
      EmploymentTypeListView,
      '/contract-types',
    )
    await wrapper.get('[data-testid="reference-add-button"]').trigger('click')
    await flushPromises()
    const dialog = document.body.querySelector('[role="dialog"]')!
    expect(dialog.textContent).not.toContain('Status Aktif')
    const [code, name] = dialog.querySelectorAll('input')
    code.value = 'GTT'
    code.dispatchEvent(new Event('input'))
    name.value = 'Guru Tidak Tetap'
    name.dispatchEvent(new Event('input'))
    await flushPromises()
    dialog.querySelector('form')!.requestSubmit()
    await vi.waitFor(() =>
      expect(employmentTypeApi.create).toHaveBeenCalledWith({
        code: 'GTT',
        name: 'Guru Tidak Tetap',
      }),
    )
  })

  it('gates PositionCategoryListView create button on positions.create', async () => {
    heldPermissions.clear()
    heldPermissions.add('positions.read')
    const readonlyView = await mountWithRouter(
      PositionCategoryListView,
      '/job-categories',
    )
    expect(readonlyView.text()).toContain('Akademik')
    expect(
      readonlyView.find('[data-testid="reference-add-button"]').exists(),
    ).toBe(false)

    heldPermissions.add('positions.create')
    const writeView = await mountWithRouter(
      PositionCategoryListView,
      '/job-categories',
    )
    expect(
      writeView.find('[data-testid="reference-add-button"]').exists(),
    ).toBe(true)
  })
})
