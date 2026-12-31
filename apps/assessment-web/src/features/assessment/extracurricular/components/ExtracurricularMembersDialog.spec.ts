// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { studentEnrollmentApi } from '@/features/lookup/classroom/api/studentEnrollmentApi'
import { academicClient } from '@/shared/api/clients'
import ExtracurricularMembersDialog from './ExtracurricularMembersDialog.vue'

const granted = new Set<string>()

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...perms: string[]) => perms.some((perm) => granted.has(perm)),
  }),
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn(), info: vi.fn() },
}))

vi.mock('@/features/lookup/classroom/api/studentEnrollmentApi', () => ({
  studentEnrollmentApi: { listAll: vi.fn() },
}))

const mockedAcademicGet = vi.spyOn(academicClient, 'GET')
const mockedAcademicPut = vi.spyOn(academicClient, 'PUT')
const mockedEnrollments = vi.mocked(studentEnrollmentApi.listAll)

function mountDialog(open = true) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(ExtracurricularMembersDialog, {
    props: {
      open,
      item: { id: 'ek-1', name: 'Pramuka' },
      semesterId: 'sem-1',
    },
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: {
        DialogPortal: { template: '<div><slot /></div>' },
      },
    },
  })
}

describe('ExtracurricularMembersDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    granted.clear()
  })

  it('shows inline destructive alert and disables save when enrollments.read is absent', async () => {
    const wrapper = mountDialog(true)
    await flushPromises()

    expect(mockedEnrollments).not.toHaveBeenCalled()
    expect(mockedAcademicGet).not.toHaveBeenCalled()
    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    expect(wrapper.text()).toContain('enrollments.read')

    const saveBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Simpan')
    expect(saveBtn?.attributes('disabled')).toBeDefined()
  })

  it('loads members via academicClient and enrollments via fetchAllPages, and saves via academicClient PUT', async () => {
    granted.add('enrollments.read')
    mockedAcademicGet.mockResolvedValue({
      data: { statusCode: 200, message: 'ok', data: ['enr-1'] },
      response: new Response(null, { status: 200 }),
    })
    mockedAcademicPut.mockResolvedValue({
      data: { statusCode: 200, message: 'ok', data: ['enr-1'] },
      response: new Response(null, { status: 200 }),
    })
    mockedEnrollments.mockResolvedValue([
      {
        id: 'enr-1',
        studentId: 'stu-1',
        classroomId: 'cls-1',
        semesterId: 'sem-1',
        status: 'ACTIVE',
        enrolledAt: '2026-07-01T00:00:00Z',
        classroom: {
          id: 'cls-1',
          code: '7A',
          displayName: '7A',
          academicYearId: 'ay-1',
          capacity: 30,
          gradeId: 'grd-1',
        },
        student: {
          id: 'stu-1',
          nis: '241001',
          userId: 'u-1',
          user: {
            id: 'u-1',
            username: '241001',
            isActive: true,
            profile: { name: 'Ahmad Fauzi' },
          },
        },
      },
    ])

    const wrapper = mountDialog(true)
    await flushPromises()

    expect(mockedAcademicGet).toHaveBeenCalledWith(
      '/extracurriculars/{id}/members',
      { params: { path: { id: 'ek-1' }, query: { semesterId: 'sem-1' } } },
    )
    expect(mockedEnrollments).toHaveBeenCalledWith({ semesterId: 'sem-1' })
    expect(wrapper.text()).toContain('Ahmad Fauzi')

    const saveBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Simpan')
    await saveBtn!.trigger('click')
    await flushPromises()

    expect(mockedAcademicPut).toHaveBeenCalledWith(
      '/extracurriculars/{id}/members',
      {
        params: { path: { id: 'ek-1' }, query: { semesterId: 'sem-1' } },
        body: { enrollmentIds: ['enr-1'], expectedEnrollmentIds: ['enr-1'] },
      },
    )
  })
})
