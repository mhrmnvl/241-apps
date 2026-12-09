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
import { incidentsApi } from '../api/incidentsApi'
import IncidentDetailView from '../views/IncidentDetailView.vue'

type IncidentDetailDto = components['schemas']['IncidentDetailDto']

const TARDINESS_DETAIL: IncidentDetailDto = {
  id: 'inc-t-99',
  kind: 'TARDINESS',
  studentId: 'stu-99',
  studentUserId: 'usr-s99',
  studentNameSnapshot: 'Zaid Al-Ghazali',
  studentNisSnapshot: '241099',
  classroomId: 'cls-8a',
  classroomNameSnapshot: 'VIII-A',
  semesterId: 'sem-1',
  ethicsRuleId: null,
  ethicsRuleCode: null,
  ethicsRuleArticle: null,
  ethicsRuleTitle: null,
  occurredOn: '2026-12-08',
  occurredTime: '07:20:00',
  severity: 'LIGHT',
  points: 0,
  summary: 'Terlambat hadir apel pagi',
  chronology: 'Hadir pukul 07:20 WIB di gerbang depan',
  location: 'Gerbang Depan',
  actionTaken: 'Diberi slip masuk kelas',
  status: 'RESOLVED',
  reportedByUserId: 'usr-1',
  reportedByName: 'Ustadz Ahmad',
  recordedByUserId: 'usr-1',
  recordedByName: 'Ustadz Ahmad',
  evidenceCount: 0,
  evidences: [],
  createdAt: '2026-12-08T00:20:00Z',
  updatedAt: '2026-12-08T00:20:00Z',
}

async function mountIncidentDetail(permissions: string[]) {
  setActivePinia(createPinia())
  const authStore = useAuthStore()
  authStore.setUser({
    id: 'user-1',
    identifier: 'bk1',
    isActive: true,
    name: 'Petugas BK',
    roles: [],
    permissions,
  })

  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/incidents', component: { template: '<div />' } },
      { path: '/incidents/:id', component: IncidentDetailView },
      { path: '/students/:studentId', component: { template: '<div />' } },
      { path: '/letters/create', component: { template: '<div />' } },
    ],
  })
  await router.push('/incidents/inc-t-99')
  await router.isReady()

  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })

  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(IncidentDetailView))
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

function mockDetailGet() {
  return vi.spyOn(counselingClient, 'GET').mockImplementation((path) => {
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
    return Promise.resolve({
      data: { statusCode: 200, message: 'Success', data: TARDINESS_DETAIL },
      response: new Response(null, { status: 200 }),
    })
  })
}

describe('IncidentDetailView & evidence upload', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('mounts a single tardiness slip only inside TardinessSlipDialog, skips ethics fetch for read-only users, and gates letter button', async () => {
    const getSpy = mockDetailGet()
    const readOnly = await mountIncidentDetail(['counseling-incidents.read'])
    await flushPromises()

    expect(
      getSpy.mock.calls.some((call) => call[0] === '/counseling-ethics'),
    ).toBe(false)
    expect(
      document.body.querySelectorAll('[data-testid="tardiness-entry-slip"]')
        .length,
    ).toBe(0)
    await readOnly.wrapper
      .find('[data-testid="open-slip-button"]')
      .trigger('click')
    await flushPromises()
    expect(
      document.body.querySelectorAll('[data-testid="tardiness-entry-slip"]')
        .length,
    ).toBe(1)
    expect(
      document.body.querySelector('[data-tardiness-slip-dialog]'),
    ).not.toBeNull()
    expect(
      readOnly.wrapper.find('[data-testid="create-incident-letter"]').exists(),
    ).toBe(false)
    expect(readOnly.wrapper.text()).not.toContain('Unggah Bukti')
    readOnly.wrapper.unmount()
    document.body.innerHTML = ''

    const writer = await mountIncidentDetail([
      'counseling-incidents.read',
      'counseling-incidents.update',
      'counseling-letters.create',
    ])
    await flushPromises()
    const letterBtn = writer.wrapper.find(
      '[data-testid="create-incident-letter"]',
    )
    expect(letterBtn.exists()).toBe(true)
    expect(letterBtn.attributes('href')).toContain(
      '/letters/create?incidentId=inc-t-99&studentId=stu-99',
    )
    expect(writer.wrapper.text()).toContain('Unggah Bukti')
    writer.wrapper.unmount()
  })

  it('preserves selected file and caption on upload error and clears them only after upload succeeds', async () => {
    mockDetailGet()
    const postSpy = vi
      .spyOn(counselingClient, 'POST')
      .mockRejectedValueOnce(new Error('Network fail'))
      .mockResolvedValueOnce({
        data: {
          statusCode: 201,
          message: 'Created',
          data: {
            id: 'ev-1',
            incidentId: 'inc-t-99',
            caption: 'Foto gerbang',
            sortOrder: 1,
            createdAt: '2026-12-08T01:00:00Z',
            attachment: {
              id: 'att-1',
              originalName: 'foto.png',
              mimeType: 'image/png',
              sizeBytes: 128,
              ownerModule: 'INCIDENT',
              createdAt: '2026-12-08T01:00:00Z',
            },
          },
        },
        response: new Response(null, { status: 201 }),
      })

    const { wrapper } = await mountIncidentDetail([
      'counseling-incidents.read',
      'counseling-incidents.update',
    ])
    await flushPromises()

    const captionInput = wrapper.find('input[name="evidenceCaption"]')
    expect(captionInput.attributes('maxlength')).toBe('255')
    await captionInput.setValue('Foto gerbang')

    const fileInput = wrapper.find('input[type="file"]')
    const file = new File(['hello'], 'foto.png', { type: 'image/png' })
    Object.defineProperty(fileInput.element, 'files', {
      value: [file],
      configurable: true,
    })
    await fileInput.trigger('change')
    await flushPromises()

    expect(wrapper.text()).toContain('foto.png')

    const uploadBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Unggah Bukti'))
    await uploadBtn?.trigger('click')
    await flushPromises()

    expect(postSpy).toHaveBeenCalledTimes(1)
    expect(wrapper.text()).toContain('foto.png')
    expect((captionInput.element as HTMLInputElement).value).toBe(
      'Foto gerbang',
    )

    await uploadBtn?.trigger('click')
    await flushPromises()

    expect(postSpy).toHaveBeenCalledTimes(2)
    expect(wrapper.text()).not.toContain('foto.png')
    expect((captionInput.element as HTMLInputElement).value).toBe('')

    wrapper.unmount()
  })

  it('serializes multipart FormData via bodySerializer without casts on uploadEvidence', async () => {
    const postSpy = vi.spyOn(counselingClient, 'POST').mockResolvedValue({
      data: {
        statusCode: 201,
        message: 'Created',
        data: {
          id: 'ev-1',
          incidentId: 'inc-t-99',
          caption: 'Foto gerbang',
          sortOrder: 1,
          createdAt: '2026-12-08T01:00:00Z',
          attachment: {
            id: 'att-1',
            originalName: 'foto.png',
            mimeType: 'image/png',
            sizeBytes: 128,
            ownerModule: 'INCIDENT',
            createdAt: '2026-12-08T01:00:00Z',
          },
        },
      },
      response: new Response(null, { status: 201 }),
    })

    const file = new File(['hello'], 'foto.png', { type: 'image/png' })
    await incidentsApi.uploadEvidence('inc-t-99', {
      file,
      caption: 'Foto gerbang',
      sortOrder: 1,
    })

    expect(postSpy).toHaveBeenCalledTimes(1)
    const calls = Reflect.get(postSpy.mock, 'calls')
    const firstCall = Array.isArray(calls) ? calls[0] : undefined
    const path = Array.isArray(firstCall) ? firstCall[0] : undefined
    const init = Array.isArray(firstCall) ? firstCall[1] : undefined
    expect(path).toBe('/counseling-incidents/{id}/evidences')
    const serializer =
      init && typeof init === 'object'
        ? Reflect.get(init, 'bodySerializer')
        : undefined
    expect(typeof serializer).toBe('function')
    const serialized =
      typeof serializer === 'function'
        ? (serializer as () => unknown)()
        : undefined
    expect(serialized).toBeInstanceOf(FormData)
    if (serialized instanceof FormData) {
      expect(serialized.get('file')).toBe(file)
      expect(serialized.get('caption')).toBe('Foto gerbang')
      expect(serialized.get('sortOrder')).toBe('1')
    }
  })
})
