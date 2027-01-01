// @vitest-environment happy-dom
import { api, open, query } from '@/test/academicPeriod'
import { flushPromises } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { AcademicPeriodSelects } from '@mts241alikhlash/platform/period'
import { AppCombobox, PageCard } from '@mts241alikhlash/ui'
import ClassroomStructureDialog from '../classroom/components/ClassroomStructureDialog.vue'
import TeachingAssignmentFormDialog from '../teaching-assignment/components/TeachingAssignmentFormDialog.vue'
import LessonDayEditorTable from '../lesson/components/LessonDayEditorTable.vue'

it('uses the selected year and carries the semester into and out of the editor', async () => {
  const { wrapper, router } = await open('/learning/lesson?semesterId=future')
  expect(query('/classrooms')).toMatchObject({
    academicYearId: 'next',
    isActive: true,
  })
  await wrapper
    .findAll('button')
    .find((b) => b.text() === 'Atur Jadwal')!
    .trigger('click')
  await vi.waitFor(() =>
    expect(router.currentRoute.value.fullPath).toBe(
      '/learning/lesson/next?semesterId=future',
    ),
  )
  await flushPromises()
  wrapper.getComponent(PageCard).vm.$emit('back')
  await flushPromises()
  expect(router.currentRoute.value.fullPath).toBe(
    '/learning/lesson?semesterId=future',
  )
})
it('reads and saves the selected semester in the schedule editor', async () => {
  const { wrapper } = await open('/learning/lesson/next?semesterId=future')
  wrapper.getComponent(LessonDayEditorTable).vm.$emit('save')
  await flushPromises()
  expect.soft(query('/teaching-assignments')?.semesterId).toBe('future')
  expect
    .soft(query('/schedules/by-classroom/{classroomId}')?.semesterId)
    .toBe('future')
  expect.soft(api.PUT.mock.calls[0]?.[1].body.semesterId).toBe('future')
  expect(wrapper.text()).toContain('Ganjil 2027/2028')
})
it('only displays a past schedule', async () => {
  const { wrapper } = await open('/learning/lesson/active?semesterId=past')
  expect(wrapper.text()).not.toMatch(
    /Simpan Perubahan|Tambah Baris|Isi Semua Jam/,
  )
  expect(wrapper.getComponent(LessonDayEditorTable).props('canUpdate')).toBe(
    false,
  )
})
it.each(['lesson', 'teaching-assignment'])(
  'ignores unpermitted semester links on %s',
  async (page) => {
    const { wrapper } = await open(`/learning/${page}?semesterId=future`, [
      'semesters.read',
    ])
    expect(wrapper.findComponent(AcademicPeriodSelects).exists()).toBe(false)
    expect(api.GET.mock.calls.some(([path]) => path === '/semesters')).toBe(
      false,
    )
    expect(query('/classrooms').academicYearId).toBeUndefined()
    expect(query('/teaching-assignments')?.semesterId).toBeUndefined()
  },
)
it('resets the assignment page and class when changing semesters', async () => {
  const { wrapper, router } = await open(
    '/learning/teaching-assignment?page=2&classroomId=active',
  )
  expect(query('/teaching-assignments')).toMatchObject({
    page: 2,
    classroomId: 'active',
    semesterId: 'now',
  })
  wrapper
    .getComponent(AcademicPeriodSelects)
    .vm.$emit('update:semesterId', 'future')
  await flushPromises()
  expect(router.currentRoute.value.query).toEqual({ semesterId: 'future' })
  expect(query('/teaching-assignments')).toMatchObject({
    page: 1,
    semesterId: 'future',
  })
  expect(query('/teaching-assignments').classroomId).toBeUndefined()
})
it('creates in the selected semester and follows the form year independently', async () => {
  const { wrapper } = await open(
    '/learning/teaching-assignment?semesterId=future',
  )
  expect.soft(query('/teaching-assignments').semesterId).toBe('future')
  expect.soft(query('/classrooms').academicYearId).toBe('next')
  await wrapper
    .findAll('button')
    .find((b) => b.text() === 'Tambah')!
    .trigger('click')
  await flushPromises()
  const fields = wrapper
    .getComponent(TeachingAssignmentFormDialog)
    .findAllComponents(AppCombobox)
  const semester = fields[2]
  expect(semester.props('modelValue')).toBe('future')
  semester.vm.$emit('update:modelValue', 'now')
  await flushPromises()
  expect(query('/classrooms').academicYearId).toBe('active')
  semester.vm.$emit('update:modelValue', 'future')
  await flushPromises()
  fields[0].vm.$emit('update:modelValue', 'teacher')
  fields[1].vm.$emit('update:modelValue', 'math')
  const dialog = document.querySelector('[role="dialog"]')!
  dialog.querySelector<HTMLButtonElement>('[role="checkbox"]')!.click()
  await flushPromises()
  dialog.querySelector<HTMLButtonElement>('button[type="submit"]')!.click()
  await flushPromises()
  expect(api.POST).toHaveBeenCalledWith('/teaching-assignments', {
    body: {
      semesterId: 'future',
      classroomIds: ['next'],
      employeeId: 'teacher',
      subjectId: 'math',
    },
  })
})

it('uses the first class semester for all role and pupil reads and role writes', async () => {
  const { wrapper } = await open('/academic/classroom/next/manage')
  wrapper
    .getComponent(ClassroomStructureDialog)
    .vm.$emit('save', { supervisorId: 'teacher', presidentId: 'p' })
  await flushPromises()
  for (const url of [
    '/classroom-supervisors',
    '/classroom-structures',
    '/student-enrollments',
  ]) {
    expect
      .soft(query(url))
      .toMatchObject({ classroomId: 'next', semesterId: 'future' })
  }
  expect(
    api.POST.mock.calls.map(([, request]) => request.body.semesterId),
  ).toEqual(['future', 'future'])
  expect(wrapper.text()).toContain('Ganjil')
})
it('shows next year pupils without placement actions and returns to their year', async () => {
  const { wrapper, router } = await open('/academic/classroom/next/manage')
  expect(wrapper.text()).toContain('Rina')
  expect(wrapper.text()).not.toMatch(
    /Kelola Siswa|Tambah Siswa|Pindah Kelas|Keluarkan/,
  )
  expect(wrapper.text()).toContain(
    'Siswa tahun ajaran ini ditempatkan lewat Kenaikan Kelas.',
  )
  expect(wrapper.find('a[href="/academic/semester/promotion"]').exists()).toBe(
    true,
  )
  wrapper.getComponent(PageCard).vm.$emit('back')
  await vi.waitFor(() =>
    expect(router.currentRoute.value.fullPath).toBe(
      '/academic/classroom?academicYearId=next',
    ),
  )
  expect(query('/classrooms').academicYearId).toBe('next')
})
it('blocks role saves for a missing semester and hides unauthorized promotion links', async () => {
  const { wrapper } = await open(
    '/academic/classroom/next/manage',
    ['semesters.create'],
    true,
  )
  expect(wrapper.text()).toContain('Semester tahun ajaran ini belum dibuat.')
  expect(wrapper.findComponent(ClassroomStructureDialog).exists()).toBe(false)
  expect(wrapper.find('a[href="/academic/semester/promotion"]').exists()).toBe(
    false,
  )
  expect(query('/student-enrollments')).toBeUndefined()
})
it('keeps the active semester and pupil controls in the active year', async () => {
  const { wrapper } = await open('/academic/classroom/active/manage')
  expect(query('/student-enrollments').semesterId).toBe('now')
  expect(wrapper.text()).toContain('Tambah Siswa')
  expect(wrapper.text()).toContain('Kelola Siswa')
})
