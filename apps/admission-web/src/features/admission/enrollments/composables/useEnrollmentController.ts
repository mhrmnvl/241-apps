import { refusalSentence } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { nisnSchema } from '@mts241alikhlash/web-shared/utils/fields'
import { computed, ref, watch, type Ref } from 'vue'
import type { AdmissionType } from '../../shared/types'
import type {
  EnrollmentRowDto,
  EnrollmentYearDto,
  NisPreviewDto,
  ProcessSummary,
} from '../types'
import type { useEnrollmentList } from './useEnrollmentList'

type EnrollmentService = ReturnType<typeof useEnrollmentList>

export function useEnrollmentController(
  rows: Ref<EnrollmentRowDto[]>,
  years: Ref<EnrollmentYearDto[]>,
  service: EnrollmentService,
) {
  const selected = ref<string[]>([])
  const nisnInput = ref<Record<string, string>>({})
  const processOpen = ref(false)
  const nisnError = ref('')
  const processResult = ref<ProcessSummary | null>(null)
  const placementRow = ref<EnrollmentRowDto | null>(null)
  const yearId = ref('')
  const nisManageOpen = ref(false)
  const nisOpen = ref(false)
  const nisLoading = ref(false)
  const nisError = ref('')
  const nisPreview = ref<NisPreviewDto | null>(null)
  const lockOpen = ref(false)

  watch(
    years,
    (list) => {
      if (!list.some((y) => y.academicYearId === yearId.value)) {
        yearId.value = list[0]?.academicYearId ?? ''
      }
    },
    { immediate: true },
  )

  const currentYear = computed(
    () => years.value.find((y) => y.academicYearId === yearId.value) ?? null,
  )

  const placementYearLocked = computed(
    () =>
      years.value.find(
        (y) => y.academicYearId === placementRow.value?.academicYearId,
      )?.locked ?? false,
  )

  const allSelected = computed(
    () =>
      rows.value.length > 0 &&
      rows.value.every((row) => selected.value.includes(row.applicationId)),
  )

  const typedNisn = computed(() =>
    selected.value.flatMap((applicationId) => {
      const nisn = nisnInput.value[applicationId]?.trim()
      return nisn ? [{ applicationId, nisn }] : []
    }),
  )

  function resetSelection(): void {
    selected.value = []
    processResult.value = null
  }

  function toggleRow(id: string, checked: boolean): void {
    selected.value = checked
      ? [...new Set([...selected.value, id])]
      : selected.value.filter((item) => item !== id)
  }

  function toggleAll(checked: boolean): void {
    selected.value = checked ? rows.value.map((r) => r.applicationId) : []
  }

  function setNisn(id: string, value: string): void {
    nisnInput.value = { ...nisnInput.value, [id]: value }
  }

  async function submitProcess(): Promise<void> {
    nisnError.value = ''
    for (const { nisn } of typedNisn.value) {
      const { error } = nisnSchema.safeParse(nisn)
      if (!error) continue
      nisnError.value = error.issues[0]?.message ?? ''
      return
    }
    const names = new Map(
      rows.value.map((row) => [row.applicationId, row.applicantName]),
    )
    const response = await service.processSelected(
      selected.value,
      typedNisn.value,
    )
    if (!response) return
    processOpen.value = false
    selected.value = []
    processResult.value = {
      enrolled: response.results.filter((item) => item.outcome === 'ENROLLED')
        .length,
      problems: response.results
        .filter((item) => item.outcome !== 'ENROLLED')
        .map((item) => ({
          name: names.get(item.applicationId) ?? item.applicationId,
          reason: item.refusal ? refusalSentence(item.refusal) : 'Bermasalah',
        })),
    }
  }

  async function savePlacement(payload: {
    admissionType: AdmissionType
    targetGradeId: string
  }): Promise<void> {
    if (!placementRow.value) return
    const ok = await service.updatePlacement(
      placementRow.value.applicationId,
      payload.admissionType,
      payload.targetGradeId,
    )
    if (ok) placementRow.value = null
  }

  async function loadPreview(): Promise<void> {
    if (!yearId.value) return
    nisLoading.value = true
    nisError.value = ''
    const result = await service.fetchPreview(yearId.value)
    nisLoading.value = false
    nisPreview.value = result.preview
    nisError.value = result.error
  }

  async function openPreview(): Promise<void> {
    nisManageOpen.value = false
    nisOpen.value = true
    nisPreview.value = null
    await loadPreview()
  }

  async function composeNis(): Promise<void> {
    if (!nisPreview.value || !yearId.value) return
    const { result, stale } = await service.runComposeNis(
      yearId.value,
      nisPreview.value.changes,
      false,
    )
    if (!result) {
      if (stale) await loadPreview()
      return
    }
    nisOpen.value = false
  }

  async function retrySync(): Promise<void> {
    if (!yearId.value) return
    await service.runComposeNis(yearId.value, 0, true)
  }

  async function confirmLock(): Promise<void> {
    if (!yearId.value) return
    const ok = await service.runLockNis(yearId.value)
    if (ok) lockOpen.value = false
  }

  function openLockDialog(): void {
    nisManageOpen.value = false
    lockOpen.value = true
  }

  return {
    selected,
    nisnInput,
    processOpen,
    nisnError,
    processResult,
    placementRow,
    yearId,
    nisManageOpen,
    nisOpen,
    nisLoading,
    nisError,
    nisPreview,
    lockOpen,
    currentYear,
    placementYearLocked,
    allSelected,
    resetSelection,
    toggleRow,
    toggleAll,
    setNisn,
    submitProcess,
    savePlacement,
    openPreview,
    openLockDialog,
    composeNis,
    retrySync,
    confirmLock,
  }
}
