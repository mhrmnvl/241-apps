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
  if (
    value === 'A' ||
    value === 'B' ||
    value === 'C' ||
    value === 'D'
  ) {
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

export function useHomeroomStudentDraft(
  student: Ref<HomeroomStudentDto>,
  onSelect: (enrollmentId: string) => void,
) {
  const form = ref<HomeroomStudentDto>(cloneStudent(student.value))
  const pendingId = ref<string | null>(null)

  watch(student, (next) => {
    form.value = cloneStudent(next)
  })

  const dirty = computed(
    () => JSON.stringify(form.value) !== JSON.stringify(student.value),
  )

  function go(enrollmentId: string | null) {
    if (!enrollmentId) return
    if (dirty.value) pendingId.value = enrollmentId
    else onSelect(enrollmentId)
  }

  function discard() {
    const target = pendingId.value
    pendingId.value = null
    if (target) onSelect(target)
  }

  function cancelSwitch() {
    pendingId.value = null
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
    pendingId,
    go,
    discard,
    cancelSwitch,
    buildPayload,
  }
}
