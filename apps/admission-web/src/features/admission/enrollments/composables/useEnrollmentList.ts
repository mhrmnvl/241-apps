import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, ref, type Ref } from 'vue'
import { toast } from 'vue-sonner'
import { errorStatus, extractAdmissionError } from '@/shared/error'
import { getGrades } from '../../shared/api/referenceApi'
import { admissionKeys } from '../../shared/queryKeys'
import type { AdmissionType } from '../../shared/types'
import { listWaves } from '../../waves/api/waveApi'
import {
  composeNis,
  getEnrollmentsQueue,
  lockNis,
  previewNis,
  processEnrollments,
  setPlacement,
} from '../api/enrollmentApi'
import type {
  EnrollmentQueueQuery,
  NisComposeDto,
  NisPreviewDto,
  ProcessEnrollmentsDto,
  ProcessNisnInput,
} from '../types'

export function useEnrollmentList(params: Ref<EnrollmentQueueQuery>) {
  const queryClient = useQueryClient()
  const acting = ref(false)
  const syncPending = ref(0)

  const queueQuery = useQuery({
    queryKey: computed(() =>
      admissionKeys.enrollments.queue({
        tab: params.value.tab,
        search: params.value.search,
        waveId: params.value.waveId,
        page: params.value.page,
        limit: params.value.limit,
      }),
    ),
    queryFn: () => getEnrollmentsQueue(params.value),
  })

  const wavesQuery = useQuery({
    queryKey: admissionKeys.waves.list({ limit: 100 }),
    queryFn: () => listWaves({ limit: 100 }),
    staleTime: 60_000,
  })

  const gradesQuery = useQuery({
    queryKey: admissionKeys.public.grades(),
    queryFn: () => getGrades(),
    staleTime: 300_000,
  })

  const waves = computed(() => wavesQuery.data.value?.data ?? [])
  const grades = computed(() => gradesQuery.data.value ?? [])

  async function invalidateRelated(): Promise<void> {
    await Promise.all([
      queryClient.invalidateQueries({
        queryKey: admissionKeys.enrollments.all,
      }),
      queryClient.invalidateQueries({
        queryKey: admissionKeys.applications.all,
      }),
      queryClient.invalidateQueries({ queryKey: admissionKeys.stats.all }),
    ])
  }

  async function processSelected(
    applicationIds: string[],
    nisn: ProcessNisnInput[],
  ): Promise<ProcessEnrollmentsDto | null> {
    acting.value = true
    try {
      const result = await processEnrollments({
        applicationIds,
        nisn: nisn.length ? nisn : null,
      })
      const enrolled = result.results.filter(
        (item) => item.outcome === 'ENROLLED',
      ).length
      toast.success(`${enrolled} pendaftar berhasil diproses menjadi santri.`)
      await invalidateRelated()
      return result
    } catch (err: unknown) {
      toast.error(extractAdmissionError(err, 'Gagal memproses daftar ulang.'))
      return null
    } finally {
      acting.value = false
    }
  }

  async function updatePlacement(
    applicationId: string,
    admissionType: AdmissionType,
    targetGradeId: string,
  ): Promise<boolean> {
    acting.value = true
    try {
      const saved = await setPlacement(applicationId, {
        admissionType,
        targetGradeId,
      })
      toast.success(
        saved.nisCleared
          ? 'Penempatan disimpan; NIS dikosongkan karena tingkat kelas berubah.'
          : 'Penempatan berhasil disimpan.',
      )
      await invalidateRelated()
      return true
    } catch (err: unknown) {
      toast.error(extractAdmissionError(err, 'Gagal menyimpan penempatan.'))
      return false
    } finally {
      acting.value = false
    }
  }

  async function fetchPreview(
    academicYearId: string,
  ): Promise<{ preview: NisPreviewDto | null; error: string }> {
    try {
      const preview = await previewNis(academicYearId)
      return { preview, error: '' }
    } catch (err: unknown) {
      return {
        preview: null,
        error: extractAdmissionError(err, 'Gagal memuat pratinjau NIS.'),
      }
    }
  }

  async function runComposeNis(
    academicYearId: string,
    expectedChanges: number,
    syncStudents: boolean,
  ): Promise<{ result: NisComposeDto | null; stale: boolean }> {
    acting.value = true
    try {
      const result = await composeNis({
        academicYearId,
        expectedChanges,
        syncStudents,
      })
      syncPending.value = result.failed.length
      toast.success(
        result.failed.length
          ? `NIS disusun, tetapi ${result.failed.length} santri perlu disinkronkan ulang.`
          : syncStudents
            ? 'Sinkronisasi NIS santri berhasil.'
            : 'NIS berhasil disusun.',
      )
      await invalidateRelated()
      return { result, stale: false }
    } catch (err: unknown) {
      const stale = errorStatus(err) === 409
      toast.error(extractAdmissionError(err, 'Gagal menyusun NIS.'))
      return { result: null, stale }
    } finally {
      acting.value = false
    }
  }

  async function runLockNis(academicYearId: string): Promise<boolean> {
    acting.value = true
    try {
      await lockNis({ academicYearId })
      toast.success('NIS tahun ajaran berhasil dikunci.')
      await invalidateRelated()
      return true
    } catch (err: unknown) {
      toast.error(extractAdmissionError(err, 'Gagal mengunci NIS.'))
      return false
    } finally {
      acting.value = false
    }
  }

  return {
    queueQuery,
    waves,
    grades,
    acting,
    syncPending,
    processSelected,
    updatePlacement,
    fetchPreview,
    runComposeNis,
    runLockNis,
  }
}
