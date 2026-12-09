// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import type { components } from '@mts241alikhlash/counseling-api'
import { counselingClient } from '@/shared/api/clients'
import {
  ethicsRuleFormSchema,
  toCreateEthicsRuleInput,
  toUpdateEthicsRuleInput,
} from '../schemas/ethicsSchema'
import EthicsView from '../views/EthicsView.vue'

type EthicsRule = components['schemas']['EthicsRule']

const SAMPLE_RULES: EthicsRule[] = [
  {
    id: 'eth-1',
    code: 'ET-01',
    article: 'Pasal 1 Ayat 1',
    title: 'Terlambat Apel Pagi',
    description: 'Santri hadir melewati jam apel pagi tanpa izin.',
    severity: 'LIGHT',
    points: 5,
    defaultSanction: 'Teguran lisan',
    isActive: true,
    sortOrder: 1,
    createdAt: '2026-10-01T00:00:00Z',
    updatedAt: '2026-10-01T00:00:00Z',
  },
]

async function mountEthics(permissions: string[]) {
  setActivePinia(createPinia())
  const authStore = useAuthStore()
  authStore.setUser({
    id: 'user-1',
    identifier: 'bk1',
    isActive: true,
    name: 'Pengguna Etik',
    roles: [],
    permissions,
  })

  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/ethics', component: EthicsView }],
  })
  await router.push('/ethics')
  await router.isReady()

  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })

  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(EthicsView))
    },
  })

  const wrapper = mount(Host, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
    },
  })

  return { wrapper }
}

describe('ethicsSchema', () => {
  it('rejects blank code, article, title, description, and negative points', async () => {
    const valid = await ethicsRuleFormSchema.parse({
      code: 'ET-01',
      article: 'Pasal 1',
      title: 'Terlambat Apel',
      description: 'Datang terlambat tanpa alasan sah',
      severity: 'LIGHT',
      points: 0,
      defaultSanction: '',
      isActive: true,
      sortOrder: 1,
    })
    expect(valid.errors).toEqual([])

    const blankCode = await ethicsRuleFormSchema.parse({
      code: '   ',
      article: 'Pasal 1',
      title: 'Terlambat Apel',
      description: 'Datang terlambat tanpa alasan sah',
      severity: 'LIGHT',
      points: 5,
      defaultSanction: '',
      isActive: true,
      sortOrder: 1,
    })
    expect(blankCode.errors.length).toBeGreaterThan(0)

    const blankArticle = await ethicsRuleFormSchema.parse({
      code: 'ET-01',
      article: '   ',
      title: 'Terlambat Apel',
      description: 'Datang terlambat tanpa alasan sah',
      severity: 'LIGHT',
      points: 5,
      defaultSanction: '',
      isActive: true,
      sortOrder: 1,
    })
    expect(blankArticle.errors.length).toBeGreaterThan(0)

    const blankTitle = await ethicsRuleFormSchema.parse({
      code: 'ET-01',
      article: 'Pasal 1',
      title: '',
      description: 'Datang terlambat tanpa alasan sah',
      severity: 'LIGHT',
      points: 5,
      defaultSanction: '',
      isActive: true,
      sortOrder: 1,
    })
    expect(blankTitle.errors.length).toBeGreaterThan(0)

    const negPoints = await ethicsRuleFormSchema.parse({
      code: 'ET-01',
      article: 'Pasal 1',
      title: 'Terlambat Apel',
      description: 'Datang terlambat tanpa alasan sah',
      severity: 'LIGHT',
      points: -5,
      defaultSanction: '',
      isActive: true,
      sortOrder: 1,
    })
    expect(negPoints.errors.length).toBeGreaterThan(0)
  })

  it('trims values and normalizes blank defaultSanction to null for create and update payloads', () => {
    const created = toCreateEthicsRuleInput({
      code: ' ET-02 ',
      article: ' Pasal 2 ',
      title: ' Berkelahi ',
      description: ' Terlibat perkelahian antar santri ',
      severity: 'SEVERE',
      points: 50,
      defaultSanction: '   ',
      isActive: true,
      sortOrder: 2,
    })
    expect(created).toEqual({
      code: 'ET-02',
      article: 'Pasal 2',
      title: 'Berkelahi',
      description: 'Terlibat perkelahian antar santri',
      severity: 'SEVERE',
      points: 50,
      defaultSanction: null,
      isActive: true,
      sortOrder: 2,
    })

    const updated = toUpdateEthicsRuleInput({
      code: ' ET-02 ',
      article: ' Pasal 2 ',
      title: ' Berkelahi ',
      description: ' Terlibat perkelahian ',
      severity: 'SEVERE',
      points: 50,
      defaultSanction: '  Skorsing  ',
      isActive: false,
      sortOrder: 3,
    })
    expect(updated.defaultSanction).toBe('Skorsing')
    expect(updated.isActive).toBe(false)
  })
})

describe('EthicsView RBAC gating', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('shows list rows and zero Tambah/edit/delete actions for read-only user', async () => {
    vi.spyOn(counselingClient, 'GET').mockResolvedValue({
      data: {
        statusCode: 200,
        message: 'Success',
        data: SAMPLE_RULES,
        meta: { total: 1, page: 1, limit: 10 },
      },
      response: new Response(null, { status: 200 }),
    })

    const { wrapper } = await mountEthics(['counseling-ethics.read'])
    await flushPromises()

    expect(wrapper.text()).toContain('ET-01')
    expect(wrapper.text()).toContain('Terlambat Apel Pagi')
    expect(wrapper.find('[data-testid="add-ethics-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.text()).not.toContain('Tambah')
    expect(
      wrapper
        .findAll('button')
        .map((b) => b.text())
        .join(' '),
    ).not.toContain('Ubah')
    expect(
      wrapper
        .findAll('button')
        .map((b) => b.text())
        .join(' '),
    ).not.toContain('Hapus')
    expect(wrapper.find('[aria-label="Opsi"]').exists()).toBe(false)

    wrapper.unmount()
  })

  it('shows Tambah button and CRUD action triggers for manager user', async () => {
    vi.spyOn(counselingClient, 'GET').mockResolvedValue({
      data: {
        statusCode: 200,
        message: 'Success',
        data: SAMPLE_RULES,
        meta: { total: 1, page: 1, limit: 10 },
      },
      response: new Response(null, { status: 200 }),
    })

    const { wrapper } = await mountEthics([
      'counseling-ethics.read',
      'counseling-ethics.manage',
    ])
    await flushPromises()

    expect(wrapper.text()).toContain('ET-01')
    expect(wrapper.find('[data-testid="add-ethics-button"]').exists()).toBe(
      true,
    )
    expect(wrapper.text()).toContain('Opsi')

    wrapper.unmount()
  })
})
