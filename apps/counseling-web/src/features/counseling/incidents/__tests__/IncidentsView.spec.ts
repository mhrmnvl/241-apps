// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import type { components } from '@mts241alikhlash/counseling-api'
import { counselingClient } from '@/shared/api/clients'
import IncidentsView from '../views/IncidentsView.vue'

type IncidentDto = components['schemas']['IncidentDto']
type IncidentDetailDto = components['schemas']['IncidentDetailDto']

const VIOLATION_ROW: IncidentDto = {
  id: 'inc-v-1',
  kind: 'VIOLATION',
  studentId: 'stu-1',
  studentUserId: 'usr-s1',
  studentNameSnapshot: 'Ahmad Fauzan',
  studentNisSnapshot: '241001',
  classroomId: 'cls-1',
  classroomNameSnapshot: 'VIII-A',
  semesterId: 'sem-1',
  ethicsRuleId: 'eth-1',
  ethicsRuleCode: 'ET-04',
  ethicsRuleArticle: 'Pasal 4',
  ethicsRuleTitle: 'Keluar Asrama',
  occurredOn: '2026-12-08',
  occurredTime: '21:15:00',
  severity: 'MODERATE',
  points: 20,
  summary: 'Keluar asrama malam hari',
  location: 'Gerbang Selatan',
  actionTaken: 'Pembinaan wali kamar',
  status: 'OPEN',
  reportedByUserId: 'usr-1',
  reportedByName: 'Ustadz Ali',
  recordedByUserId: 'usr-1',
  recordedByName: 'Ustadz Ali',
  evidenceCount: 1,
  createdAt: '2026-12-08T14:15:00Z',
  updatedAt: '2026-12-08T14:15:00Z',
}

const VIOLATION_DETAIL: IncidentDetailDto = {
  ...VIOLATION_ROW,
  chronology: 'Santri keluar gerbang belakang pukul 21.15.',
  evidences: [],
}

const TARDINESS_ROW: IncidentDto = {
  id: 'inc-t-1',
  kind: 'TARDINESS',
  studentId: 'stu-2',
  studentUserId: 'usr-s2',
  studentNameSnapshot: 'Budi Santoso',
  studentNisSnapshot: '241002',
  classroomId: 'cls-1',
  classroomNameSnapshot: 'VIII-A',
  semesterId: 'sem-1',
  ethicsRuleId: null,
  ethicsRuleCode: null,
  ethicsRuleArticle: null,
  ethicsRuleTitle: null,
  occurredOn: '2026-12-08',
  occurredTime: '07:25:00',
  severity: 'LIGHT',
  points: 0,
  summary: 'Terlambat apel pagi',
  location: null,
  actionTaken: 'Diberi slip masuk kelas',
  status: 'RESOLVED',
  reportedByUserId: 'usr-1',
  reportedByName: 'Ustadz Ali',
  recordedByUserId: 'usr-1',
  recordedByName: 'Ustadz Ali',
  evidenceCount: 0,
  createdAt: '2026-12-08T00:25:00Z',
  updatedAt: '2026-12-08T00:25:00Z',
}

function mockIncidentsGet() {
  return vi.spyOn(counselingClient, 'GET').mockImplementation((path, init) => {
    if (path === '/counseling-references/classrooms') {
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: [] },
        response: new Response(null, { status: 200 }),
      })
    }
    if (path === '/counseling-references/semesters') {
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: [] },
        response: new Response(null, { status: 200 }),
      })
    }
    if (path === '/counseling-references/school-profile') {
      return Promise.resolve({
        data: {
          statusCode: 200,
          message: 'Success',
          data: { name: 'MTs Persis 241 Al-Ikhlash' },
        },
        response: new Response(null, { status: 200 }),
      })
    }
    if (path === '/counseling-ethics') {
      return Promise.resolve({
        data: {
          statusCode: 200,
          message: 'Success',
          data: [],
          meta: { total: 0, page: 1, limit: 100 },
        },
        response: new Response(null, { status: 200 }),
      })
    }
    if (path === '/counseling-incidents/{id}') {
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: VIOLATION_DETAIL },
        response: new Response(null, { status: 200 }),
      })
    }
    const params =
      init && typeof init === 'object'
        ? (Reflect.get(init, 'params') as
            { query?: { kind?: string } } | undefined)
        : undefined
    const kind = params?.query?.kind ?? 'VIOLATION'
    const rows = kind === 'TARDINESS' ? [TARDINESS_ROW] : [VIOLATION_ROW]
    return Promise.resolve({
      data: {
        statusCode: 200,
        message: 'Success',
        data: rows,
        meta: { total: rows.length, page: 1, limit: 10 },
      },
      response: new Response(null, { status: 200 }),
    })
  })
}

async function mountIncidents(permissions: string[], path = '/incidents') {
  setActivePinia(createPinia())
  const authStore = useAuthStore()
  authStore.setUser({
    id: 'user-1',
    identifier: 'staff1',
    isActive: true,
    name: 'Petugas Piket',
    roles: [],
    permissions,
  })

  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/incidents', component: IncidentsView },
      { path: '/incidents/:id', component: { template: '<div />' } },
      { path: '/students/:studentId', component: { template: '<div />' } },
    ],
  })
  await router.push(path)
  await router.isReady()

  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })

  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(IncidentsView))
    },
  })

  const wrapper = mount(Host, {
    attachTo: document.body,
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
    },
  })

  return { wrapper, router }
}

describe('IncidentsView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('switches kind between VIOLATION and TARDINESS tabs and hides CRUD controls and ethics fetch for read-only users', async () => {
    const getSpy = mockIncidentsGet()
    const { wrapper, router } = await mountIncidents([
      'counseling-incidents.read',
    ])
    await flushPromises()

    expect(wrapper.text()).toContain('Keluar asrama malam hari')
    expect(wrapper.find('a[href="/incidents/inc-v-1"]').exists()).toBe(true)
    expect(wrapper.find('[data-testid="add-violation-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="add-tardiness-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[aria-label="Opsi"]').exists()).toBe(false)
    expect(
      getSpy.mock.calls.some((call) => call[0] === '/counseling-ethics'),
    ).toBe(false)

    const tardinessTab = wrapper
      .findAll('[role="tab"]')
      .find((el) => el.text().includes('Rekap Kesiangan'))
    expect(tardinessTab).toBeDefined()
    await tardinessTab?.trigger('mousedown', { button: 0 })
    await flushPromises()

    expect(router.currentRoute.value.query.kind).toBe('TARDINESS')
    expect(wrapper.text()).toContain('Terlambat apel pagi')
    expect(wrapper.find('a[href="/incidents/inc-t-1"]').exists()).toBe(true)
    expect(wrapper.text()).toContain('Cetak Slip Masuk')
    expect(wrapper.find('[aria-label="Opsi"]').exists()).toBe(false)

    wrapper.unmount()
  })

  it('skips ethics query when writer lacks counseling-ethics.read', async () => {
    const getSpy = mockIncidentsGet()
    const { wrapper } = await mountIncidents([
      'counseling-incidents.read',
      'counseling-incidents.create',
      'counseling-incidents.update',
      'counseling-incidents.delete',
    ])
    await flushPromises()

    expect(wrapper.find('[data-testid="add-violation-button"]').exists()).toBe(
      true,
    )
    expect(wrapper.find('[data-testid="add-tardiness-button"]').exists()).toBe(
      true,
    )
    expect(wrapper.text()).toContain('Opsi')
    expect(
      getSpy.mock.calls.some((call) => call[0] === '/counseling-ethics'),
    ).toBe(false)

    wrapper.unmount()
  })

  it('fetches IncidentDetailDto via getById and preserves chronology when editing a violation from list', async () => {
    const getSpy = mockIncidentsGet()
    const patchSpy = vi.spyOn(counselingClient, 'PATCH').mockResolvedValue({
      data: { statusCode: 200, message: 'Updated', data: VIOLATION_DETAIL },
      response: new Response(null, { status: 200 }),
    })

    const { wrapper } = await mountIncidents([
      'counseling-incidents.read',
      'counseling-incidents.update',
    ])
    await flushPromises()

    await wrapper.find('button:has(span.sr-only)').trigger('keydown', {
      key: 'Enter',
    })
    await flushPromises()

    const editMenuItem = Array.from(
      document.body.querySelectorAll('[role="menuitem"]'),
    ).find((el) => el.textContent?.includes('Ubah')) as HTMLElement | undefined
    expect(editMenuItem).toBeDefined()
    editMenuItem?.click()
    await flushPromises()

    expect(getSpy).toHaveBeenCalledWith('/counseling-incidents/{id}', {
      params: { path: { id: 'inc-v-1' } },
    })

    const dialogForm = document.body.querySelector(
      '[data-slot="dialog-content"] form',
    )
    expect(dialogForm).not.toBeNull()
    const chronologyInput = Array.from(
      dialogForm?.querySelectorAll('textarea') ?? [],
    ).find((el) => el.value.includes('Santri keluar gerbang belakang'))
    expect(chronologyInput?.value).toBe(
      'Santri keluar gerbang belakang pukul 21.15.',
    )

    dialogForm?.dispatchEvent(
      new Event('submit', { bubbles: true, cancelable: true }),
    )
    await flushPromises()

    expect(patchSpy).toHaveBeenCalledTimes(1)
    const calls = Reflect.get(patchSpy.mock, 'calls')
    const firstCall = Array.isArray(calls) ? calls[0] : undefined
    const init = Array.isArray(firstCall) ? firstCall[1] : undefined
    const body =
      init && typeof init === 'object' ? Reflect.get(init, 'body') : undefined
    const chronology =
      body && typeof body === 'object'
        ? Reflect.get(body, 'chronology')
        : undefined
    expect(chronology).toBe('Santri keluar gerbang belakang pukul 21.15.')

    wrapper.unmount()
  })
})
