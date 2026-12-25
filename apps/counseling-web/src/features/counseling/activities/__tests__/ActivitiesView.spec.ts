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
import { activityFormZod } from '../schemas/activitySchema'
import ActivitiesView from '../views/ActivitiesView.vue'

type ActivityDto = components['schemas']['ActivityDto']
type ActivityDetailDto = components['schemas']['ActivityDetailDto']

const ACTIVITY_ROW: ActivityDto = {
  id: 'act-1',
  title: 'LDKS Pengurus OSIS 2026',
  category: 'LDKS',
  semesterId: 'sem-1',
  academicYearLabel: '2026/2027',
  startDate: '2026-12-10',
  endDate: '2026-12-12',
  location: 'Bumi Perkemahan Cipanas',
  picUserId: 'emp-u1',
  picNameSnapshot: 'Ustadz Ridwan',
  participantCount: 45,
  status: 'PLANNED',
  summary: null,
  documentCount: 2,
  linkedLetterCount: 1,
  createdByUserId: 'usr-1',
  updatedByUserId: null,
  createdAt: '2026-12-01T08:00:00Z',
  updatedAt: '2026-12-01T08:00:00Z',
}

const ACTIVITY_DETAIL: ActivityDetailDto = {
  ...ACTIVITY_ROW,
  summary: 'Latihan dasar kepemimpinan untuk pengurus OSIS baru.',
  documents: [],
  linkedLetters: [],
}

function mockActivitiesGet() {
  return vi.spyOn(counselingClient, 'GET').mockImplementation((path) => {
    if (path === '/counseling-references/semesters') {
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: [] },
        response: new Response(null, { status: 200 }),
      })
    }
    if (path === '/counseling-references/employees') {
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: [] },
        response: new Response(null, { status: 200 }),
      })
    }
    if (path === '/counseling-activities/{id}') {
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: ACTIVITY_DETAIL },
        response: new Response(null, { status: 200 }),
      })
    }
    return Promise.resolve({
      data: {
        statusCode: 200,
        message: 'Success',
        data: [ACTIVITY_ROW],
        meta: { total: 1, page: 1, limit: 10 },
      },
      response: new Response(null, { status: 200 }),
    })
  })
}

async function mountActivities(permissions: string[], path = '/activities') {
  setActivePinia(createPinia())
  const authStore = useAuthStore()
  authStore.setUser({
    id: 'user-1',
    username: 'bk1',
    isActive: true,
    name: 'Staf Kesantrian',
    roles: [],
    permissions,
  })

  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/activities', component: ActivitiesView },
      { path: '/activities/:id', component: { template: '<div />' } },
    ],
  })
  await router.push(path)
  await router.isReady()

  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })

  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(ActivitiesView))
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

describe('ActivitiesView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('hides create/edit/delete controls and skips reference queries for read-only users', async () => {
    const getSpy = mockActivitiesGet()
    const { wrapper } = await mountActivities(['counseling-activities.read'])
    await flushPromises()

    expect(wrapper.text()).toContain('LDKS Pengurus OSIS 2026')
    expect(wrapper.find('[data-testid="add-activity-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[aria-label="Opsi"]').exists()).toBe(false)
    expect(
      getSpy.mock.calls.some((call) =>
        String(call[0]).startsWith('/counseling-references/'),
      ),
    ).toBe(false)

    wrapper.unmount()
  })

  it('fetches ActivityDetailDto via getById before editing from list and preserves summary on PATCH', async () => {
    const getSpy = mockActivitiesGet()
    const patchSpy = vi.spyOn(counselingClient, 'PATCH').mockResolvedValue({
      data: { statusCode: 200, message: 'Updated', data: ACTIVITY_DETAIL },
      response: new Response(null, { status: 200 }),
    })

    const { wrapper } = await mountActivities([
      'counseling-activities.read',
      'counseling-activities.manage',
    ])
    await flushPromises()

    expect(wrapper.find('[data-testid="add-activity-button"]').exists()).toBe(
      true,
    )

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

    expect(getSpy).toHaveBeenCalledWith('/counseling-activities/{id}', {
      params: { path: { id: 'act-1' } },
    })

    const dialogForm = document.body.querySelector(
      '[data-slot="dialog-content"] form',
    )
    expect(dialogForm).not.toBeNull()
    const summaryInput = Array.from(
      dialogForm?.querySelectorAll('textarea') ?? [],
    ).find((el) => el.value.includes('Latihan dasar kepemimpinan'))
    expect(summaryInput?.value).toBe(
      'Latihan dasar kepemimpinan untuk pengurus OSIS baru.',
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
    const summary =
      body && typeof body === 'object'
        ? Reflect.get(body, 'summary')
        : undefined
    expect(summary).toBe('Latihan dasar kepemimpinan untuk pengurus OSIS baru.')

    wrapper.unmount()
  })

  it('shows retryable error alert when activity list query fails', async () => {
    vi.spyOn(counselingClient, 'GET').mockRejectedValue(
      new Error('Server error'),
    )
    const { wrapper } = await mountActivities(['counseling-activities.read'])
    await flushPromises()

    expect(wrapper.find('[role="alert"]').text()).toContain(
      'Daftar arsip kegiatan belum bisa dimuat',
    )
    expect(wrapper.text()).toContain('Coba lagi')

    wrapper.unmount()
  })

  it('rejects endDate earlier than startDate in activityFormZod', () => {
    const parsed = activityFormZod.safeParse({
      title: 'LDKS 2026',
      category: 'LDKS',
      semesterId: '',
      academicYearLabel: '2026/2027',
      startDate: '2026-12-15',
      endDate: '2026-12-10',
      location: 'Cipanas',
      picUserId: '',
      participantCount: '40',
      status: 'PLANNED',
      summary: '',
    })
    expect(parsed.success).toBe(false)
    if (!parsed.success) {
      expect(parsed.error.issues[0]?.path).toEqual(['endDate'])
    }
  })
})
