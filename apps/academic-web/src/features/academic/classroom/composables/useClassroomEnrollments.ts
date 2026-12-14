import { computed, ref } from 'vue'
import type { Ref } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { studentRosterApi } from '@/features/academic/shared/roster/rosterApi'
import type { StudentRosterItem } from '@/features/academic/shared/roster/rosterApi'
import { extractAcademicError } from '@/shared/api/errorMessage'
import { studentEnrollmentApi } from '../api/studentEnrollmentApi'
import { filterAvailableStudents } from '../logic/availableStudents'

export function useClassroomEnrollments(
  classroomId: Ref<string>,
  activeSemesterId: Ref<string>,
) {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const canReadEnrollments = computed(() => can('enrollments.read'))
  const canReadStudents = computed(() => can('students.read'))

  const enrollmentsQuery = useQuery({
    queryKey: computed(() => [
      'academic',
      'classroom-enrollments',
      classroomId.value,
      activeSemesterId.value,
    ]),
    queryFn: () =>
      studentEnrollmentApi.list({
        classroomId: classroomId.value,
        semesterId: activeSemesterId.value,
      }),
    enabled: computed(
      () =>
        canReadEnrollments.value &&
        Boolean(classroomId.value) &&
        Boolean(activeSemesterId.value),
    ),
  })

  const availableStudents = ref<StudentRosterItem[]>([])
  const loadingAvailable = ref(false)
  const enrolling = ref(false)
  const transferring = ref(false)

  const classroomEnrollments = computed(() =>
    [...(enrollmentsQuery.data.value ?? [])].sort((a, b) =>
      (a.student?.user?.profile?.name ?? '').localeCompare(
        b.student?.user?.profile?.name ?? '',
        'id',
      ),
    ),
  )

  async function invalidateEnrollments() {
    await queryClient.invalidateQueries({
      queryKey: ['academic', 'classroom-enrollments', classroomId.value],
    })
  }

  async function loadAvailableStudents() {
    if (
      !activeSemesterId.value ||
      !canReadStudents.value ||
      !canReadEnrollments.value
    ) {
      availableStudents.value = []
      return
    }
    loadingAvailable.value = true
    try {
      const [activeStudents, semesterEnrollments] = await Promise.all([
        studentRosterApi.list({ isActive: true }),
        studentEnrollmentApi.list({ semesterId: activeSemesterId.value }),
      ])
      availableStudents.value = filterAvailableStudents(
        activeStudents,
        semesterEnrollments,
      )
    } catch (error: unknown) {
      toast.error(
        extractAcademicError(error, 'Gagal memuat data siswa tersedia.'),
      )
    } finally {
      loadingAvailable.value = false
    }
  }

  async function bulkEnroll(studentIds: string[]): Promise<boolean> {
    if (!activeSemesterId.value || studentIds.length === 0) return false
    enrolling.value = true
    try {
      const result = await studentEnrollmentApi.bulkCreate({
        enrollments: studentIds.map((studentId) => ({
          studentId,
          classroomId: classroomId.value,
          semesterId: activeSemesterId.value,
        })),
      })
      if (result.created > 0) {
        toast.success(`${result.created} siswa berhasil didaftarkan ke kelas.`)
      }
      if (result.skipped > 0) {
        toast.warning(
          `${result.skipped} siswa dilewati karena sudah terdaftar.`,
        )
      }
      await invalidateEnrollments()
      return true
    } catch (error: unknown) {
      toast.error(extractAcademicError(error, 'Gagal mendaftarkan siswa.'))
      return false
    } finally {
      enrolling.value = false
    }
  }

  async function unenroll(enrollmentIds: string[]): Promise<boolean> {
    if (enrollmentIds.length === 0) return false
    try {
      for (const id of enrollmentIds) {
        await studentEnrollmentApi.remove(id)
      }
      toast.success('Siswa berhasil dikeluarkan dari kelas.')
      await invalidateEnrollments()
      return true
    } catch (error: unknown) {
      toast.error(extractAcademicError(error, 'Gagal mengeluarkan siswa.'))
      await invalidateEnrollments()
      return false
    }
  }

  async function transfer(
    enrollmentIds: string[],
    targetClassroomId: string,
    note?: string,
  ): Promise<boolean> {
    if (enrollmentIds.length === 0) return false
    transferring.value = true
    try {
      if (enrollmentIds.length === 1 && enrollmentIds[0]) {
        await studentEnrollmentApi.transfer(enrollmentIds[0], {
          targetClassroomId,
          note: note || null,
        })
        toast.success('Siswa berhasil dipindahkan ke kelas tujuan.')
      } else {
        const result = await studentEnrollmentApi.bulkTransfer({
          enrollmentIds,
          targetClassroomId,
          note: note || null,
        })
        toast.success(
          `${result.successCount} siswa dipindahkan${result.failCount > 0 ? `, ${result.failCount} gagal` : ''}.`,
        )
      }
      await invalidateEnrollments()
      return true
    } catch (error: unknown) {
      toast.error(extractAcademicError(error, 'Gagal memindahkan siswa.'))
      return false
    } finally {
      transferring.value = false
    }
  }

  return {
    canReadEnrollments,
    canReadStudents,
    classroomEnrollments,
    availableStudents,
    loadingEnrollments: computed(
      () => enrollmentsQuery.isPending.value && canReadEnrollments.value,
    ),
    loadingAvailable,
    enrolling,
    transferring,
    loadAvailableStudents,
    bulkEnroll,
    unenroll,
    transfer,
  }
}
