import { vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { makeTestUser } from '@/test/fixtures'
import { schoolProfileAdminApi } from '../api/schoolProfileAdminApi'
import type {
  AdminSchoolProfile,
  SchoolProfileEditorial,
  SchoolProfileTab,
} from '../types'
import SchoolProfileSettingsView from '../views/SchoolProfileSettingsView.vue'

export const FILE_ID = '123e4567-e89b-42d3-a456-426614174000'
const EDITOR = ['portal-settings.read', 'portal-settings.update']

export const plain: SchoolProfileEditorial = {
  hero: {
    headline: 'Judul',
    description: 'Deskripsi',
    primaryCtaLabel: 'Daftar',
    primaryCtaUrl: '/ppdb',
    slides: [],
  },
  about: {},
}

export const filled: SchoolProfileEditorial = {
  ...plain,
  structure: {
    roles: [
      { id: 'head', name: 'Kepala', duty: 'Memimpin', level: 1 },
      { id: 'office', name: 'Tata usaha', duty: 'Melayani', level: 2 },
    ],
    needs: [{ label: 'Surat', roleId: 'office' }],
  },
  downloads: [{ title: 'Tata tertib', description: '', fileId: FILE_ID }],
}

export let wrapper: VueWrapper

export function profileOf(
  published: SchoolProfileEditorial,
): AdminSchoolProfile {
  return {
    defaults: plain,
    draft: null,
    published,
    hasUnpublishedChanges: false,
    publishedAt: null,
    draftUpdatedAt: null,
    liveSnapshot: {
      identity: null,
      academic: null,
      employee: null,
      student: null,
      syncedAt: '2026-12-30T00:00:00Z',
    },
  }
}

export async function openSettings(
  published: SchoolProfileEditorial,
  permissions: string[] = [],
  profile = profileOf(published),
) {
  setActivePinia(createPinia())
  useAuthStore().setUser(makeTestUser([...EDITOR, ...permissions]))
  vi.spyOn(schoolProfileAdminApi, 'getProfile').mockResolvedValue(profile)
  const save = vi
    .spyOn(schoolProfileAdminApi, 'saveDraft')
    .mockResolvedValue(profile)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: SchoolProfileSettingsView }],
  })
  await router.push('/')
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  wrapper = mount(SchoolProfileSettingsView, {
    attachTo: document.body,
    global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return save
}

export function button(name: string, part?: SchoolProfileTab) {
  const area = part
    ? wrapper.get(`[role="tabpanel"][id$="-content-${part}"]`)
    : wrapper
  const match = area
    .findAll('button')
    .find((el) => (el.attributes('aria-label') ?? el.text().trim()) === name)
  if (!match) throw new Error(`no button ${name}`)
  return match
}

export async function press(name: string, part?: SchoolProfileTab) {
  await button(name, part).trigger('click')
  await flushPromises()
}

export function selectedTabs() {
  return wrapper
    .findAll('[role="tab"][aria-selected="true"]')
    .map((tab) => tab.text())
}

export function lastSaved(save: Awaited<ReturnType<typeof openSettings>>) {
  return save.mock.calls.at(-1)?.[0]
}
