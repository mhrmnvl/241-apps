import { computed, ref } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { EVERY_CLASSROOM } from '@/features/lookup/teaching-assignment'
import { notifyAssessmentError } from '@/shared/api/errorMessage'
import {
  buildRaporHtml,
  closePrintTab,
  openPrintTab,
  paginateRaporDocument,
  writeAndPrintHtml,
} from '@/shared/print'
import { loadFailure } from '@/shared/api/loadFailure'
import { homeroomApi } from '../../homeroom/api/homeroomApi'
import { useHomeroomClassroom } from '../../homeroom/composables/useHomeroomClassroom'
import { useHomeroomSharedScope } from '../../homeroom/composables/useHomeroomSharedScope'
import type { HomeroomStudentDto } from '../../homeroom/types'
import { reportFormatApi } from '../../rapor-format/api/reportFormatApi'
import type { RaporPrintPart } from '../../rapor-format/types'
import { raporKeys } from '../queryKeys'

export interface PrintStudentRow extends HomeroomStudentDto {
  no: number
}

export function usePrintRapor(options?: {
  mineOnly?: boolean
  shared?: boolean
}) {
  const scope = options?.shared
    ? useHomeroomSharedScope()
    : {
        ...useHomeroomClassroom(
          (semesterId) =>
            homeroomApi.getClassrooms(
              semesterId,
              options?.mineOnly ? { mineOnly: true } : undefined,
            ),
          options?.mineOnly ? 'rapor-print-mine' : 'rapor-print',
        ),
        showFilters: computed(() => false),
      }
  const printing = ref(false)

  const classroomId = computed(() =>
    scope.selectedClassroomId.value === EVERY_CLASSROOM
      ? null
      : scope.selectedClassroomId.value,
  )

  const dataQuery = useQuery({
    queryKey: computed(() =>
      raporKeys.printStudents(
        classroomId.value ?? '',
        scope.selectedSemesterId.value,
      ),
    ),
    queryFn: () =>
      homeroomApi.getData(
        classroomId.value ?? '',
        scope.selectedSemesterId.value || undefined,
      ),
    enabled: computed(() => classroomId.value !== null),
  })

  const studentRows = computed<PrintStudentRow[]>(() =>
    (dataQuery.data.value?.students ?? []).map((student, index) => ({
      ...student,
      no: index + 1,
    })),
  )

  const loading = computed(
    () => classroomId.value !== null && dataQuery.isPending.value,
  )

  const emptyMessage = computed(() => {
    if (scope.classroomOptions.value.length === 0) {
      return 'Tidak ada kelas yang bisa Anda lihat di semester ini.'
    }
    return classroomId.value
      ? 'Belum ada siswa di kelas ini.'
      : 'Pilih tingkat dan kelas terlebih dahulu.'
  })

  async function runPrint(
    part: RaporPrintPart,
    fetchData: () => ReturnType<typeof reportFormatApi.getClassData>,
    fallbackError: string,
  ) {
    const tab = openPrintTab()
    if (!tab) {
      toast.error(
        'Pop-up diblokir browser. Izinkan pop-up untuk mencetak dokumen.',
      )
      return
    }
    printing.value = true
    try {
      const dto = await fetchData()
      const html = buildRaporHtml(dto, part)
      await writeAndPrintHtml(tab, html, {
        afterWrite: part === 'rapor' ? paginateRaporDocument : undefined,
      })
    } catch (err) {
      closePrintTab(tab)
      notifyAssessmentError(err, fallbackError)
    } finally {
      printing.value = false
    }
  }

  function printClass(part: RaporPrintPart) {
    const id = classroomId.value
    if (!id) return
    return runPrint(
      part,
      () =>
        reportFormatApi.getClassData(
          id,
          scope.selectedSemesterId.value || undefined,
          part,
        ),
      'Gagal mencetak rapor kelas.',
    )
  }

  function printStudent(enrollmentId: string, part: RaporPrintPart) {
    const id = classroomId.value
    if (!id) return
    return runPrint(
      part,
      () =>
        reportFormatApi.getStudentData(
          id,
          enrollmentId,
          scope.selectedSemesterId.value || undefined,
          part,
        ),
      'Gagal mencetak rapor siswa.',
    )
  }

  return {
    ...scope,
    failure: loadFailure(scope.failure, dataQuery),
    classroomId,
    studentRows,
    loading,
    printing,
    emptyMessage,
    printClass,
    printStudent,
  }
}
