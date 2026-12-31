// @vitest-environment happy-dom
import { afterEach, expect, it, vi } from 'vitest'
import { h } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { teachingRoutes } from '../routes'

const request = vi.hoisted(() => {
  const fetch = vi.fn<(request: Request) => Promise<Response>>()
  vi.stubGlobal('fetch', fetch)
  return fetch
})
const path = '/assessment/empty-teaching-assignments'
const semesterId = '550e8400-e29b-41d4-a716-446655440000'
const row = {
  id: '550e8400-e29b-41d4-a716-446655440001',
  teacherName: 'Siti',
  classroomCode: '7A',
  subjectName: 'Matematika',
  version: '2026-12-30T12:00:00+07:00',
  pending: false,
}

function list(...assignments: (typeof row)[]) {
  return Response.json({
    data: {
      semesters: [{ id: semesterId, name: 'Ganjil 2026', isActive: true }],
      semesterId,
      assignments,
    },
  })
}

async function openPage(query = '') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: teachingRoutes,
  })
  expect(
    router.getRoutes().find((route) => route.path === path)?.meta
      .requiredPermission,
  ).toBe('teaching-assignments.delete')
  await router.push(path + query)
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(() => h(TooltipProvider, null, () => h(RouterView)), {
    attachTo: document.body,
    global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
  })
  cleanup = () => {
    wrapper.unmount()
    queryClient.clear()
  }
  await flushPromises()
  return wrapper
}

let cleanup: (() => void) | undefined

afterEach(() => {
  cleanup?.()
  request.mockReset()
})

async function confirmRemoval() {
  const button = [...document.querySelectorAll('tbody button')].find(
    (item) => item.textContent?.trim() === 'Hapus',
  )
  expect(button).toBeTruthy()
  button?.dispatchEvent(new MouseEvent('click', { bubbles: true }))
  await flushPromises()
  const dialog = document.querySelector('[role="alertdialog"]')
  for (const text of ['Siti', '7A', 'Matematika'])
    expect(dialog?.textContent).toContain(text)
  const confirm = [
    ...document.querySelectorAll<HTMLButtonElement>(
      '[role="alertdialog"] button',
    ),
  ].find((item) => item.textContent?.trim() === 'Hapus')
  expect(confirm).toBeTruthy()
  confirm?.click()
  await flushPromises()
}

it('confirms the named assignment and deletes its exact version in the default semester', async () => {
  request
    .mockResolvedValueOnce(list(row))
    .mockResolvedValueOnce(new Response(null, { status: 204 }))
    .mockResolvedValueOnce(list())
  const wrapper = await openPage()
  expect(wrapper.text()).toContain('Siti')
  expect(request).toHaveBeenCalledTimes(1)
  expect(request.mock.calls[0]?.[0].url).toMatch(
    /\/empty-teaching-assignments$/,
  )
  await confirmRemoval()
  const removal = request.mock.calls[1]?.[0]
  expect(removal?.method).toBe('DELETE')
  const url = new URL(removal?.url ?? '')
  expect(url.pathname.endsWith(`/empty-teaching-assignments/${row.id}`)).toBe(
    true,
  )
  expect(Object.fromEntries(url.searchParams)).toEqual({
    semesterId,
    version: row.version,
  })
  expect(wrapper.text()).not.toContain('Siti')
  expect(wrapper.text()).toContain('Tidak ada penugasan kosong')
})

it('keeps pending rows first and lets the officer finish after an uncertain response', async () => {
  const other = { ...row, id: 'second', teacherName: 'Ali' }
  request
    .mockResolvedValueOnce(list(row, other))
    .mockResolvedValueOnce(
      Response.json({ code: 'ASSIGNMENT_REMOVAL_PENDING' }, { status: 503 }),
    )
    .mockResolvedValueOnce(list({ ...row, pending: true }, other))
    .mockResolvedValueOnce(new Response(null, { status: 204 }))
    .mockResolvedValueOnce(list(other))
  const wrapper = await openPage(`?semesterId=${semesterId}`)
  expect(request.mock.calls[0]?.[0].url).toContain(`?semesterId=${semesterId}`)
  await confirmRemoval()
  const first = wrapper.get('tbody tr').text()
  expect(first).toContain('Siti')
  expect(first).toContain('Hapus lagi')
  expect(first).toContain('Rapor kelas ini belum bisa diterbitkan')
  expect(request).toHaveBeenCalledTimes(3)
  await confirmRemoval()
  expect(request.mock.calls[3]?.[0].url).toEqual(request.mock.calls[1]?.[0].url)
  expect(wrapper.text()).not.toContain('Siti')
  expect(wrapper.text()).toContain('Ali')
})

it('refreshes after a refusal without repeating the delete', async () => {
  request
    .mockResolvedValueOnce(list(row))
    .mockResolvedValueOnce(Response.json({}, { status: 409 }))
    .mockResolvedValueOnce(list())
  const wrapper = await openPage()
  await confirmRemoval()
  expect(request.mock.calls.map(([call]) => call.method)).toEqual([
    'GET',
    'DELETE',
    'GET',
  ])
  expect(wrapper.text()).toContain('Tidak ada penugasan kosong')
})
