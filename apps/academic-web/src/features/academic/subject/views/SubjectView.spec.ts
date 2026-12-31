// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { h } from 'vue'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'

const subjects = vi.hoisted(() => ({
  list: vi.fn(),
  create: vi.fn(),
  update: vi.fn(),
  remove: vi.fn(),
}))
const groups = vi.hoisted(() => ({
  list: vi.fn(),
  create: vi.fn(),
  rename: vi.fn(),
  remove: vi.fn(),
  saveOrder: vi.fn(),
}))
const permissions = vi.hoisted(() => ({ held: [] as string[] }))
vi.mock('../api/subjectApi', () => ({ subjectApi: subjects }))
vi.mock('../api/subjectGroupApi', () => ({ subjectGroupApi: groups }))
vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...names: string[]) =>
      names.some((name) => permissions.held.includes(name)),
  }),
}))
vi.mock('@mts241alikhlash/platform/layout', () => ({
  UnsavedChangesDialog: { template: '<i />' },
}))

import SubjectView from './SubjectView.vue'

const EVERY_RIGHT = ['read', 'create', 'update', 'delete'].map(
  (action) => `subjects.${action}`,
)

async function openPage(held = EVERY_RIGHT) {
  permissions.held = held
  const wrapper = mount(() => h(TooltipProvider, null, () => h(SubjectView)), {
    attachTo: document.body,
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
  await flushPromises()
  const button = (label: string) =>
    wrapper
      .findAll('button')
      .find((item) =>
        [item.text(), item.attributes('aria-label')].includes(label),
      )
  return { wrapper, button }
}

const shownNames = (wrapper: Awaited<ReturnType<typeof openPage>>['wrapper']) =>
  wrapper.findAll('tbody tr').map((row) => row.find('td').text())

describe('SubjectView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    document.body.innerHTML = ''
    groups.list.mockResolvedValue([
      { id: 'pai', name: 'Pendidikan Agama Islam', sortOrder: 1 },
    ])
    subjects.list.mockResolvedValue([
      {
        id: 'mtk',
        name: 'Matematika',
        code: 'MTK',
        groupId: null,
        sortOrder: 2,
      },
      { id: 'fkh', name: 'Fikih', code: 'FKH', groupId: 'pai', sortOrder: 2 },
      { id: 'qh', name: 'Hadits', code: 'QH', groupId: 'pai', sortOrder: 1 },
    ])
    groups.saveOrder.mockResolvedValue(undefined)
  })

  it('shows subjects under their group and saves a new order', async () => {
    const { wrapper, button } = await openPage()
    expect(shownNames(wrapper)).toEqual([
      'Pendidikan Agama Islam',
      'Hadits',
      'Fikih',
      'Matematika',
    ])
    await button('Atur Urutan')?.trigger('click')
    await button('Naikkan Fikih')?.trigger('click')
    await button('Naikkan Matematika')?.trigger('click')
    await button('Simpan Urutan')?.trigger('click')
    await flushPromises()
    expect(groups.saveOrder).toHaveBeenCalledWith({
      blocks: [
        { groupId: null, subjectIds: ['mtk'] },
        { groupId: 'pai', subjectIds: ['fkh', 'qh'] },
      ],
    })
    expect(button('Atur Urutan')).toBeDefined()
  })

  it('keeps the new order on the page when saving fails', async () => {
    groups.saveOrder.mockRejectedValue(new Error('offline'))
    const { wrapper, button } = await openPage()
    await button('Atur Urutan')?.trigger('click')
    await button('Turunkan Hadits')?.trigger('click')
    await button('Simpan Urutan')?.trigger('click')
    await flushPromises()
    expect(shownNames(wrapper).slice(1, 3)).toEqual(['Fikih', 'Hadits'])
    expect(button('Simpan Urutan')).toBeDefined()
  })

  it('does not let a search hide subjects while the order changes', async () => {
    const { wrapper, button } = await openPage()
    await wrapper.find('input').setValue('fikih')
    await flushPromises()
    expect(shownNames(wrapper)).toEqual(['Pendidikan Agama Islam', 'Fikih'])
    expect(button('Atur Urutan')?.attributes('disabled')).toBeDefined()
  })

  it('offers no change to a reader', async () => {
    const { wrapper, button } = await openPage(['subjects.read'])
    expect(wrapper.text()).toContain('Matematika')
    expect(wrapper.text()).toContain('dipakai di rapor dan di situs')
    for (const label of ['Tambah', 'Tambah Kelompok', 'Atur Urutan', 'Opsi']) {
      expect(button(label), label).toBeUndefined()
    }
  })

  it('asks to try again when the groups cannot be read', async () => {
    groups.list.mockRejectedValue(new Error('offline'))
    const { wrapper } = await openPage()
    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    expect(wrapper.text()).not.toContain('Belum ada data')
  })
})
