// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { ref } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { studentGraduationApi } from '../api/studentGraduationApi'
import GraduationTableBody from './GraduationTableBody.vue'

const permissions = ref<string[]>([])
const apps = ref<{ key: string }[]>([])

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (code: string) => permissions.value.includes(code),
  }),
  useSsoApps: () => ({ apps, load: () => Promise.resolve() }),
}))

const CLEARANCE = {
  classroomId: 'class-1',
  semesterId: 'semester-1',
  totalStudents: 2,
  clearCount: 1,
  blockedCount: 1,
  students: [
    {
      studentId: 'student-1',
      userId: 'user-1',
      nis: '1',
      name: 'Ahmad',
      status: 'BLOCKED' as const,
      activeLoanCount: 2,
      overdueLoanCount: 1,
      unpaidFineCount: 1,
      unpaidFineTotalRupiah: 5_000,
    },
    {
      studentId: 'student-2',
      userId: 'user-2',
      nis: '2',
      name: 'Budi',
      status: 'CLEAR' as const,
      activeLoanCount: 0,
      overdueLoanCount: 0,
      unpaidFineCount: 0,
      unpaidFineTotalRupiah: 0,
    },
  ],
}

function mountBody() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(GraduationTableBody, {
    props: {
      filterClass: 'IX-A',
      candidates: ['Ahmad', 'Budi'].map((studentName, index) => ({
        studentId: `student-${index + 1}`,
        studentName,
        nis: String(index + 1),
        classroomId: 'class-1',
        classroomName: 'IX-A',
        gradeName: 'IX',
      })),
      selectedIds: new Set<string>(),
      decisions: new Map(),
      canCreate: true,
    },
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
}

enableAutoUnmount(afterEach)

describe('GraduationTableBody', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    permissions.value = ['library-clearance.read']
    apps.value = [{ key: 'library' }]
  })

  it('names the students who still have books or fines', async () => {
    vi.spyOn(studentGraduationApi, 'libraryClearance').mockResolvedValue(
      CLEARANCE,
    )
    const wrapper = mountBody()
    await flushPromises()

    const notes = wrapper.findAll('[data-test="library-note"]')
    expect(notes).toHaveLength(1)
    expect(notes[0]?.text()).toMatch(
      /Perpustakaan: 2 buku belum kembali, denda Rp\s?5\.000 belum dibayar/,
    )
  })

  it('says so when the library cannot be asked', async () => {
    vi.spyOn(studentGraduationApi, 'libraryClearance').mockRejectedValue(
      new Error('offline'),
    )
    const wrapper = mountBody()
    await flushPromises()

    expect(wrapper.get('[role="alert"]').text()).toContain(
      'Pinjaman buku perpustakaan belum dapat diperiksa.',
    )
    expect(wrapper.text()).toContain('Ahmad')
  })

  it.each([
    ['the app is not installed', ['library-clearance.read'], []],
    ['the user may not see loans', [], [{ key: 'library' }]],
  ])('asks nothing when %s', async (_, granted, installed) => {
    permissions.value = granted
    apps.value = installed
    const ask = vi.spyOn(studentGraduationApi, 'libraryClearance')
    const wrapper = mountBody()
    await flushPromises()

    expect(ask).not.toHaveBeenCalled()
    expect(wrapper.find('[role="alert"]').exists()).toBe(false)
  })
})
