// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { schoolUnitTypeApi } from '@/features/school-unit-type/api/schoolUnitTypeApi'
import { schoolUnitApi } from '../api/schoolUnitApi'
import SchoolUnitEditView from './SchoolUnitEditView.vue'

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

vi.mock('../api/schoolUnitApi', () => ({
  schoolUnitApi: {
    getSchoolUnit: vi.fn(),
    getSchoolUnitAddress: vi.fn(),
    createSchoolUnit: vi.fn(),
    updateSchoolUnit: vi.fn(),
    createSchoolUnitAddress: vi.fn(),
    updateSchoolUnitAddress: vi.fn(),
    getSocialMedias: vi.fn(),
    replaceSocialMedias: vi.fn(),
  },
}))

vi.mock('@/features/school-unit-type/api/schoolUnitTypeApi', () => ({
  schoolUnitTypeApi: {
    list: vi.fn(),
  },
}))

async function mountEditView() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/school-unit', component: { template: '<div />' } },
      { path: '/school-unit/edit', component: SchoolUnitEditView },
    ],
  })
  await router.push('/school-unit/edit')
  await router.isReady()

  const wrapper = mount(SchoolUnitEditView, {
    attachTo: document.body,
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

describe('SchoolUnitEditView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(schoolUnitTypeApi.list).mockResolvedValue([
      { id: 't-1', code: 'MTS', name: 'Madrasah Tsanawiyah', isActive: true },
    ])
    vi.mocked(schoolUnitApi.getSocialMedias).mockResolvedValue([
      {
        socialMediaId: 'sm-1',
        name: 'Instagram',
        baseUrl: 'https://www.instagram.com/',
        username: null,
      },
      {
        socialMediaId: 'sm-2',
        name: 'YouTube',
        baseUrl: 'https://www.youtube.com/@',
        username: 'mts241',
      },
    ])
  })

  it('uses POST /school-units when not set up and POST /school-unit-addresses when address is null', async () => {
    vi.mocked(schoolUnitApi.getSchoolUnit).mockRejectedValue(
      new ServiceRequestError(404, {
        code: 'SCHOOL_UNIT_NOT_SET_UP',
        message: 'Profil sekolah belum diisi',
      }),
    )
    vi.mocked(schoolUnitApi.getSchoolUnitAddress).mockResolvedValue(null)
    vi.mocked(schoolUnitApi.createSchoolUnit).mockResolvedValue({
      id: 'su-1',
      name: 'MTs Persis 241',
      surname: 'MTs 241',
      nsm: '121232040001',
      npsn: '20278901',
      status: 'PRIVATE',
      typeId: 't-1',
      type: { id: 't-1', name: 'Madrasah Tsanawiyah' },
      npwp: '01.234',
      phone: '022-555',
      email: 'info@mts241.sch.id',
      website: 'https://mts241.sch.id',
      isActive: true,
      addresses: [],
      socialMedias: [],
    })
    vi.mocked(schoolUnitApi.createSchoolUnitAddress).mockResolvedValue({
      id: 'addr-1',
      street: 'Jl. Madrasah',
      rt: '',
      rw: '',
      village: 'Ciparay',
      district: 'Ciparay',
      city: 'Bandung',
      province: 'Jawa Barat',
      country: 'Indonesia',
      postalCode: '40381',
      isPrimary: true,
      latitude: null,
      longitude: null,
    })

    const { wrapper, router } = await mountEditView()

    const step1Inputs = wrapper.findAll('input')
    await step1Inputs[0].setValue('MTs Persis 241')
    await step1Inputs[1].setValue('MTs 241')
    await step1Inputs[2].setValue('121232040001')
    await step1Inputs[3].setValue('20278901')
    await step1Inputs[4].setValue('01.234')
    await step1Inputs[5].setValue('022-555')
    await step1Inputs[6].setValue('info@mts241.sch.id')
    await step1Inputs[7].setValue('https://mts241.sch.id')

    await wrapper
      .get('[data-testid="save-school-unit-button"]')
      .trigger('click')
    await flushPromises()

    expect(schoolUnitApi.createSchoolUnit).toHaveBeenCalledTimes(1)
    expect(wrapper.text()).toContain('Langkah 2 dari 3')

    await wrapper.get('textarea').setValue('Jl. Madrasah')
    const step2Inputs = wrapper.findAll('input')
    await step2Inputs[2].setValue('Ciparay')
    await step2Inputs[3].setValue('Ciparay')
    await step2Inputs[4].setValue('Bandung')
    await step2Inputs[5].setValue('Jawa Barat')
    await step2Inputs[6].setValue('Indonesia')
    await step2Inputs[7].setValue('40381')

    await wrapper
      .get('[data-testid="save-school-unit-button"]')
      .trigger('click')
    await flushPromises()

    expect(schoolUnitApi.createSchoolUnitAddress).toHaveBeenCalledTimes(1)
    expect(wrapper.text()).toContain('Langkah 3 dari 3')
    expect(router.currentRoute.value.path).toBe('/school-unit/edit')
  })

  async function openSocialMediaStep() {
    vi.mocked(schoolUnitApi.getSchoolUnit).mockResolvedValue({
      id: 'su-1',
      name: 'MTs Persis 241',
      surname: 'MTs 241',
      nsm: '121232040001',
      npsn: '20278901',
      status: 'PRIVATE',
      typeId: null,
      type: null,
      npwp: '01.234',
      phone: '022-555',
      email: 'info@mts241.sch.id',
      website: 'https://mts241.sch.id',
      isActive: true,
      addresses: [],
      socialMedias: [],
    })
    vi.mocked(schoolUnitApi.getSchoolUnitAddress).mockResolvedValue(null)
    const mounted = await mountEditView()
    await mounted.wrapper
      .get('button[aria-label="Media Sosial"]')
      .trigger('mousedown', { button: 0 })
    await flushPromises()
    return mounted
  }

  it('saves the account names of the school in the last step', async () => {
    vi.mocked(schoolUnitApi.replaceSocialMedias).mockResolvedValue([])
    const { wrapper, router } = await openSocialMediaStep()

    const inputs = wrapper.findAll('input')
    expect(inputs.map((input) => input.element.value)).toEqual(['', 'mts241'])
    await inputs[0].setValue('@mts241.official')
    await inputs[1].setValue('')
    await wrapper.get('#school-unit-social-media-form').trigger('submit')
    await flushPromises()

    expect(schoolUnitApi.replaceSocialMedias).toHaveBeenCalledWith({
      socialMedias: [
        { socialMediaId: 'sm-1', username: '@mts241.official' },
        { socialMediaId: 'sm-2', username: '' },
      ],
    })
    expect(router.currentRoute.value.path).toBe('/school-unit')
  })

  it('stays on the last step and says why when an account name is refused', async () => {
    vi.mocked(schoolUnitApi.replaceSocialMedias).mockRejectedValue(
      new ServiceRequestError(400, {
        code: 'SOCIAL_MEDIA_USERNAME_INVALID',
        message: 'Isi nama akunnya saja',
      }),
    )
    const { wrapper, router } = await openSocialMediaStep()

    await wrapper.findAll('input')[0].setValue('https://instagram.com/mts241')
    await wrapper.get('#school-unit-social-media-form').trigger('submit')
    await flushPromises()

    expect(wrapper.get('[role="alert"]').text()).toContain(
      'Isi nama akunnya saja',
    )
    expect(router.currentRoute.value.path).toBe('/school-unit/edit')
  })

  it('hides the form when the saved profile fails to load', async () => {
    vi.mocked(schoolUnitApi.getSchoolUnit).mockRejectedValue(
      new Error('offline'),
    )
    vi.mocked(schoolUnitApi.getSchoolUnitAddress).mockResolvedValue(null)

    const { wrapper } = await mountEditView()

    expect(wrapper.find('form').exists()).toBe(false)
    expect(
      wrapper
        .get('[data-testid="save-school-unit-button"]')
        .attributes('disabled'),
    ).toBeDefined()
  })
})
