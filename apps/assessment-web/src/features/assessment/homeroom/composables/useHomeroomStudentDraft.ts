import { computed, ref, watch, type Ref } from 'vue'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import type {
  HomeroomStudentDto,
  PredicateLetter,
  PromotionStatus,
} from '../types'

export const SELECT_NONE = 'none'

const cloneStudent = (student: HomeroomStudentDto): HomeroomStudentDto => ({
  ...student,
  extracurriculars: student.extracurriculars.map((item) => ({ ...item })),
  cocurriculars: student.cocurriculars.map((item) => ({ ...item })),
  achievements: student.achievements.map((item) => ({ ...item })),
})

export function parsePredicateSelect(
  value: AcceptableValue,
): PredicateLetter | null {
  if (value === 'A' || value === 'B' || value === 'C' || value === 'D') {
    return value
  }
  return null
}

export function parsePromotionSelect(
  value: AcceptableValue,
): PromotionStatus | null {
  if (value === 'PROMOTED' || value === 'RETAINED') {
    return value
  }
  return null
}

export type PendingSwitchTarget =
  { kind: 'student'; id: string } | { kind: 'back' }

export function useHomeroomStudentDraft(
  student: Ref<HomeroomStudentDto>,
  onSelect: (enrollmentId: string) => void,
  onBack: () => void,
) {
  const form = ref<HomeroomStudentDto>(cloneStudent(student.value))
  const pendingTarget = ref<PendingSwitchTarget | null>(null)

  watch(student, (next) => {
    form.value = cloneStudent(next)
  })

  const dirty = computed(
    () => JSON.stringify(form.value) !== JSON.stringify(student.value),
  )

  function go(enrollmentId: string | null) {
    if (!enrollmentId) return
    if (dirty.value) pendingTarget.value = { kind: 'student', id: enrollmentId }
    else onSelect(enrollmentId)
  }

  function goBack() {
    if (dirty.value) pendingTarget.value = { kind: 'back' }
    else onBack()
  }

  function discard() {
    const target = pendingTarget.value
    pendingTarget.value = null
    if (!target) return
    if (target.kind === 'back') onBack()
    else onSelect(target.id)
  }

  function cancelSwitch() {
    pendingTarget.value = null
  }

  function buildPayload(): HomeroomStudentDto {
    return {
      ...form.value,
      extracurriculars: form.value.extracurriculars.filter(
        (item) => item.name.trim() !== '',
      ),
    }
  }

  return {
    form,
    dirty,
    pendingTarget,
    go,
    goBack,
    discard,
    cancelSwitch,
    buildPayload,
  }
}
