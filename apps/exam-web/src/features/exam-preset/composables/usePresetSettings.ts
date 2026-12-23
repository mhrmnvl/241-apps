import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { onMounted, ref } from 'vue'
import { toast } from 'vue-sonner'
import {
  POLICY_NUMBER_FIELDS,
  examPolicySchema,
} from '@/features/exam-shared/examPolicyFields'
import { examTypeLabel, type ExamType } from '@/features/exam-shared/examType'
import { examPresetApi, type ExamPolicyPreset } from '../api/examPresetApi'

export type PresetNumberKey =
  | 'violationLimit'
  | 'focusThresholdMs'
  | 'heartbeatIntervalMs'
  | 'gapRecordedMs'
  | 'gapTokenMs'
  | 'gapViolationFrom'
  | 'tokenSlotSeconds'
  | 'lateToleranceMinutes'
  | 'minSubmitMinutes'

export type PresetSwitchKey = 'shuffleQuestions' | 'shuffleChoices' | 'allowWeb'

const presetPolicySchema = examPolicySchema.omit({
  autoOpenLeadMinutes: true,
  autoCloseGraceMinutes: true,
})

function invalidPolicyMessage(
  policy: ExamPolicyPreset['policy'],
): string | null {
  const result = presetPolicySchema.safeParse(policy)
  if (result.success) return null
  const issue = result.error.issues[0]
  if (!issue) return 'Data preset tidak valid.'
  const field = POLICY_NUMBER_FIELDS.find((item) => item.key === issue.path[0])
  return field ? `${field.label}: ${issue.message}` : issue.message
}

export function usePresetSettings() {
  const presets = ref<ExamPolicyPreset[]>([])
  const loading = ref(false)
  const error = ref<string | null>(null)
  const savingType = ref<ExamType | null>(null)
  const savedPolicies = new Map<ExamType, ExamPolicyPreset['policy']>()

  function remember(list: ExamPolicyPreset[]): void {
    for (const item of list) savedPolicies.set(item.type, { ...item.policy })
  }

  async function load(): Promise<void> {
    loading.value = true
    error.value = null
    try {
      const response = await examPresetApi.list()
      presets.value = response
      remember(presets.value)
    } catch (err: unknown) {
      error.value = readServiceError(
        err,
        'Gagal memuat daftar preset kebijakan.',
      )
    } finally {
      loading.value = false
    }
  }

  function setPolicyNumber(
    type: ExamType,
    key: PresetNumberKey,
    value: number,
  ): void {
    const target = presets.value.find((item) => item.type === type)
    if (target) target.policy[key] = value
  }

  function setPolicySwitch(
    type: ExamType,
    key: PresetSwitchKey,
    value: boolean,
  ): void {
    const target = presets.value.find((item) => item.type === type)
    if (target) target.policy[key] = value
  }

  async function savePreset(preset: ExamPolicyPreset): Promise<void> {
    if (savingType.value !== null) return
    const invalid = invalidPolicyMessage(preset.policy)
    if (invalid !== null) {
      toast.error(invalid)
      return
    }
    savingType.value = preset.type
    try {
      const policy = preset.policy
      const response = await examPresetApi.update(preset.type, {
        violationLimit: policy.violationLimit,
        focusThresholdMs: policy.focusThresholdMs,
        heartbeatIntervalMs: policy.heartbeatIntervalMs,
        gapRecordedMs: policy.gapRecordedMs,
        gapTokenMs: policy.gapTokenMs,
        gapViolationFrom: policy.gapViolationFrom,
        tokenSlotSeconds: policy.tokenSlotSeconds,
        lateToleranceMinutes: policy.lateToleranceMinutes,
        minSubmitMinutes: policy.minSubmitMinutes,
        shuffleQuestions: policy.shuffleQuestions,
        shuffleChoices: policy.shuffleChoices,
        allowWeb: policy.allowWeb,
      })
      remember([response])
      presets.value = presets.value.map((item) =>
        item.type === preset.type ? response : item,
      )
      toast.success(`Preset ${examTypeLabel(preset.type)} disimpan.`)
    } catch (err: unknown) {
      const lastSaved = savedPolicies.get(preset.type)
      if (lastSaved !== undefined) Object.assign(preset.policy, lastSaved)
      toast.error(readServiceError(err, 'Gagal menyimpan preset kebijakan.'))
    } finally {
      savingType.value = null
    }
  }

  onMounted(load)

  return {
    presets,
    loading,
    error,
    savingType,
    load,
    savePreset,
    setPolicyNumber,
    setPolicySwitch,
  }
}
