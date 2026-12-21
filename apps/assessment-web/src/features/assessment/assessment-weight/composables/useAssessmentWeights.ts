import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { notifyAssessmentError } from '@/shared/api/errorMessage'
import { assessmentWeightApi } from '../api/assessmentWeightApi'
import {
  ASSESSMENT_WEIGHT_TOTAL,
  DEFAULT_PART_WEIGHTS,
  WEIGHT_PARTS,
  emptyPartWeights,
  emptySumatifShares,
  sharesTotal,
  toPartWeights,
  toSumatifShares,
  toWeightRows,
  type PartWeights,
  type SumatifShares,
} from '../types'

export function useAssessmentWeights() {
  const weights = ref<PartWeights>(emptyPartWeights())
  const shares = ref<SumatifShares>(emptySumatifShares())
  const loading = ref(false)
  const isSaving = ref(false)

  const total = computed(
    () =>
      Math.round(
        WEIGHT_PARTS.reduce(
          (sum, part) => sum + (weights.value[part] || 0),
          0,
        ) * 100,
      ) / 100,
  )
  const isBalanced = computed(() => total.value === ASSESSMENT_WEIGHT_TOTAL)
  const remaining = computed(
    () => Math.round((ASSESSMENT_WEIGHT_TOTAL - total.value) * 100) / 100,
  )
  const currentSharesTotal = computed(() => sharesTotal(shares.value))
  const sharesValid = computed(
    () => currentSharesTotal.value === 0 || currentSharesTotal.value === 100,
  )

  async function fetch(teachingAssignmentId: string): Promise<void> {
    loading.value = true
    try {
      const rows = await assessmentWeightApi.getWeights(teachingAssignmentId)
      weights.value = toPartWeights(rows)
      shares.value = toSumatifShares(rows)
    } catch (err) {
      notifyAssessmentError(err, 'Gagal memuat bobot penilaian.')
      weights.value = emptyPartWeights()
      shares.value = emptySumatifShares()
    } finally {
      loading.value = false
    }
  }

  function applyDefault(): void {
    weights.value = { ...DEFAULT_PART_WEIGHTS }
    shares.value = emptySumatifShares()
  }

  async function save(teachingAssignmentId: string): Promise<boolean> {
    if (!isBalanced.value || !sharesValid.value) return false
    isSaving.value = true
    try {
      await assessmentWeightApi.replaceWeights({
        teachingAssignmentId,
        weights: toWeightRows(weights.value, shares.value),
      })
      toast.success('Bobot penilaian berhasil disimpan.')
      return true
    } catch (err) {
      notifyAssessmentError(err, 'Gagal menyimpan bobot penilaian.')
      return false
    } finally {
      isSaving.value = false
    }
  }

  return {
    weights,
    shares,
    sharesTotal: currentSharesTotal,
    sharesValid,
    loading,
    isSaving,
    total,
    isBalanced,
    remaining,
    fetch,
    save,
    applyDefault,
  }
}
