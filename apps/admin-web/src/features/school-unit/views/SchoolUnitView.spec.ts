// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { schoolUnitApi } from '../api/schoolUnitApi'
import SchoolUnitView from './SchoolUnitView.vue'

const held = vi.hoisted(() => ({ perms: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...codes: string[]) =>
      codes.some((code) => held.perms.includes(code)),
  }),
}))

vi.mock('../api/schoolUnitApi', () => ({
  schoolUnitApi: {
    getSchoolUnit: vi.fn(),
    getSchoolUnitAddress: vi.fn(),
    createSchoolUnit: vi.fn(),
    updateSchoolUnit: vi.fn(),
    createSchoolUnitAddress: vi.fn(),
    updateSchoolUnitAddress: vi.fn(),
  },
}))

vi.mock('../components/SchoolLocationMap.vue', () => ({
  default: { template: '<div data-testid="mock-map" />' },
}))

async function mountView() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/school-unit', component: SchoolUnitView },
      { path: '/school-unit/edit', component: { template: '<div />' } },
    ],
  })
  await router.push('/school-unit')
  await router.isReady()

  const wrapper = mount(SchoolUnitView, {
    global: {
      plugins: [
        router,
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
  await flushPromises()
  return { wrapper, router }
}

describe('SchoolUnitView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.perms = [
      'school-units.read',
      'school-units.create',
      'school-units.update',
    ]
  })

  it('keeps Ubah Data enabled when the school profile is not set up yet', async () => {
    vi.mocked(schoolUnitApi.getSchoolUnit).mockRejectedValueOnce(
      new ServiceRequestError(404, {
        code: 'SCHOOL_UNIT_NOT_SET_UP',
        message: 'Profil sekolah belum diisi',
      }),
    )
    vi.mocked(schoolUnitApi.getSchoolUnitAddress).mockResolvedValueOnce(null)

    const { wrapper } = await mountView()
    const editBtn = wrapper.get('[data-testid="edit-school-unit-button"]')
    expect(editBtn.attributes('disabled')).toBeUndefined()
    expect(wrapper.text()).toContain('Profil sekolah belum diisi.')
    expect(wrapper.find('[role="alert"]').exists()).toBe(false)
  })

  it('renders school unit detail, type name, address, and map preview when configured', async () => {
    vi.mocked(schoolUnitApi.getSchoolUnit).mockResolvedValueOnce({
      id: 'su-1',
      name: 'MTs Persis 241 Al-Ikhlash',
      surname: 'MTs 241',
      nsm: '121232040001',
      npsn: '20278901',
      status: 'PRIVATE',
      typeId: 't-1',
      type: { id: 't-1', name: 'Madrasah Tsanawiyah' },
      npwp: '01.234.567.8-999.000',
      phone: '022-5550199',
      email: 'info@mts241.sch.id',
      website: 'https://mts241.sch.id',
      isActive: true,
      addresses: [],
      socialMedias: [
        {
          name: 'YouTube',
          baseUrl: 'https://www.youtube.com/@',
          username: 'mts241',
        },
      ],
    })
    vi.mocked(schoolUnitApi.getSchoolUnitAddress).mockResolvedValueOnce({
      id: 'addr-1',
      street: 'Jl. Madrasah No. 1',
      rt: '01',
      rw: '02',
      village: 'Ciparay',
      district: 'Ciparay',
      city: 'Kab. Bandung',
      province: 'Jawa Barat',
      country: 'Indonesia',
      postalCode: '40381',
      isPrimary: true,
      latitude: -6.9175,
      longitude: 107.6191,
    })

    const { wrapper } = await mountView()
    expect(wrapper.text()).toContain('MTs Persis 241 Al-Ikhlash')
    expect(wrapper.text()).toContain('Madrasah Tsanawiyah')
    expect(wrapper.text()).toContain('Swasta')
    expect(wrapper.text()).toContain('Jl. Madrasah No. 1')
    expect(wrapper.find('[data-testid="mock-map"]').exists()).toBe(true)
    expect(
      wrapper.get('a[href="https://www.youtube.com/@mts241"]').text(),
    ).toContain('mts241')
  })

  it('blocks editing and offers a retry when the profile fails to load', async () => {
    vi.mocked(schoolUnitApi.getSchoolUnit).mockRejectedValue(
      new Error('offline'),
    )
    vi.mocked(schoolUnitApi.getSchoolUnitAddress).mockResolvedValue(null)

    const { wrapper } = await mountView()
    expect(
      wrapper
        .get('[data-testid="edit-school-unit-button"]')
        .attributes('disabled'),
    ).toBeDefined()

    await wrapper.get('[role="alert"] button').trigger('click')
    expect(schoolUnitApi.getSchoolUnit).toHaveBeenCalledTimes(2)
  })
})
