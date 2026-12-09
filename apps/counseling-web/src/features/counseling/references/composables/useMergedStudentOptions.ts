import { computed, ref, toValue, watch } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { useStudentContextQuery } from './useCounselingReferences'
import type { StudentContext, StudentSearchItem } from '../types'

function contextToSearchItem(ctx: StudentContext): StudentSearchItem {
  return {
    id: ctx.studentId,
    userId: ctx.studentUserId,
    nis: ctx.nis,
    nisn: null,
    status: 'ACTIVE',
    fullName: ctx.fullName,
    gradeId: null,
    gradeName: null,
    classroomId: ctx.classroomId ?? null,
    classroomName: ctx.classroomName ?? null,
  }
}

export function formatStudentLabel(item: StudentSearchItem): string {
  const displayName = item.fullName ?? item.nis
  const classroom = item.classroomName ? ` (${item.classroomName})` : ''
  return `${displayName} · ${item.nis}${classroom}`
}

export function useMergedStudentOptions(
  studentId: MaybeRefOrGetter<string>,
  students: MaybeRefOrGetter<readonly StudentSearchItem[]>,
  isPending: MaybeRefOrGetter<boolean>,
) {
  const selectedCache = ref<StudentSearchItem | null>(null)

  watch(
    () => toValue(studentId),
    (nextId) => {
      if (!nextId || selectedCache.value?.id !== nextId) {
        selectedCache.value = null
      }
    },
    { immediate: true },
  )

  const missingStudentId = computed(() => {
    const id = toValue(studentId).trim()
    if (!id || toValue(isPending)) return ''
    if (selectedCache.value?.id === id) return ''
    if (toValue(students).some((item) => item.id === id)) return ''
    return id
  })

  const { data: contextData } = useStudentContextQuery(missingStudentId)

  const mergedStudents = computed<StudentSearchItem[]>(() => {
    const list = [...toValue(students)]
    const currentId = toValue(studentId)
    const cached =
      selectedCache.value?.id === currentId ? selectedCache.value : null
    if (cached && !list.some((item) => item.id === cached.id)) {
      list.unshift(cached)
    }
    const missingId = missingStudentId.value
    const ctx = contextData.value
    if (
      missingId &&
      ctx?.studentId === missingId &&
      !list.some((item) => item.id === ctx.studentId)
    ) {
      list.unshift(contextToSearchItem(ctx))
    }
    return list
  })

  const selectedLabel = computed(() => {
    const id = toValue(studentId).trim()
    if (!id) return ''
    const matched = mergedStudents.value.find((item) => item.id === id)
    return matched ? formatStudentLabel(matched) : ''
  })

  function rememberSelected(item: StudentSearchItem) {
    selectedCache.value = item
  }

  return { mergedStudents, selectedLabel, rememberSelected }
}
