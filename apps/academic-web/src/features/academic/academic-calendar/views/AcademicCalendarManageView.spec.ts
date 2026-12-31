// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'

const calendars = vi.hoisted(() => ({
  list: vi.fn(),
  setPublic: vi.fn(),
}))
const permissions = vi.hoisted(() => ({ held: [] as string[] }))
vi.mock('../api/academicCalendarApi', () => ({
  academicCalendarApi: calendars,
}))
vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (name: string) => permissions.held.includes(name),
  }),
}))

import { academicCalendarRoutes } from '../routes'
import AcademicCalendarManageView from './AcademicCalendarManageView.vue'

const entry = (id: string, title: string, isPublic: boolean) => ({
  id,
  title,
  isPublic,
  startDate: '2026-12-16',
  endDate: '2026-12-16',
  type: { id: 'meeting', name: 'Rapat' },
})

const EDITOR = ['academic-calendars.read', 'academic-calendars.update']
const MANAGE = '/academic/education-calendar/manage'

async function openPage(address = MANAGE, held = EDITOR) {
  permissions.held = held
  const router = createRouter({
    history: createMemoryHistory(),
    routes: academicCalendarRoutes,
  })
  await router.push(address)
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(
    () => h(TooltipProvider, null, () => h(AcademicCalendarManageView)),
    {
      attachTo: document.body,
      global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
    },
  )
  await flushPromises()
  const press = async (label: string) => {
    const found = [...document.body.querySelectorAll('button')].find(
      (button) => button.textContent?.trim() === label,
    )
    found?.click()
    await flushPromises()
    return Boolean(found)
  }
  const selectAll = async () => {
    await wrapper
      .find('[aria-label="Pilih semua agenda kalender"]')
      .trigger('click')
  }
  return { wrapper, press, selectAll }
}

describe('AcademicCalendarManageView: the mark for the site', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    document.body.innerHTML = ''
    calendars.list.mockResolvedValue([
      entry('a', 'Libur Semester', true),
      entry('b', 'Rapat Guru', false),
    ])
    calendars.setPublic.mockResolvedValue(undefined)
  })

  it('shows for each entry whether the site shows it', async () => {
    const { wrapper } = await openPage()
    const rows = wrapper.findAll('tbody tr').map((row) => row.text())
    expect(rows[0]).toContain('Tampil')
    expect(rows[1]).toContain('Tidak tampil')
  })

  it('asks the service for the entries of the filter in the address', async () => {
    await openPage(`${MANAGE}?isPublic=false`)
    expect(calendars.list).toHaveBeenCalledWith({ isPublic: false })
  })

  it('shows several entries on the site after a question', async () => {
    const { press, selectAll } = await openPage()
    await selectAll()
    await press('Tampilkan di Situs')
    expect(calendars.setPublic).not.toHaveBeenCalled()
    expect(document.body.textContent).toContain('semua orang di internet')
    await press('Tampilkan')
    expect(calendars.setPublic).toHaveBeenCalledWith(['a', 'b'], true)
  })

  it('takes several entries off the site at once', async () => {
    const { press, selectAll } = await openPage()
    await selectAll()
    await press('Sembunyikan dari Situs')
    expect(calendars.setPublic).toHaveBeenCalledWith(['a', 'b'], false)
  })

  it('offers no marking without the right to edit', async () => {
    const { press, selectAll } = await openPage(MANAGE, [
      'academic-calendars.read',
      'academic-calendars.delete',
    ])
    await selectAll()
    expect(await press('Tampilkan di Situs')).toBe(false)
    expect(await press('Hapus Terpilih')).toBe(true)
  })
})
