import { computed, ref, watch } from 'vue'
import { useMutation, useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { useSemestersQuery } from '@/features/lookup/semester'
import { rdmApi } from '../api/rdmApi'
import { rdmKeys } from '../queryKeys'
import { rdmErrorMessage } from '../utils/rdmDownload'

const POLL_MS = 3000
const ROMAN_ORDER = [
  'I',
  'II',
  'III',
  'IV',
  'V',
  'VI',
  'VII',
  'VIII',
  'IX',
  'X',
  'XI',
  'XII',
]

function gradeOfClass(className: string): string {
  const cleaned = className.trim().replace(/^(?:kelas|tingkat)\s+/i, '')
  const roman = /^(XII|XI|IX|X|VIII|VII|VI|IV|V|III|II|I)\b/i.exec(cleaned)
  if (roman?.[1]) return roman[1].toUpperCase()
  const num = /^(\d+)/.exec(cleaned)
  if (num?.[1]) return ROMAN_ORDER[Number(num[1]) - 1] ?? num[1]
  return cleaned.split(/[\s-]+/)[0] ?? ''
}

function compareGrades(a: string, b: string): number {
  const ia = ROMAN_ORDER.indexOf(a)
  const ib = ROMAN_ORDER.indexOf(b)
  if (ia !== -1 && ib !== -1) return ia - ib
  return a.localeCompare(b, 'id', { numeric: true })
}

export function useRdmPushAll() {
  const { can } = useRoleGuard()
  const canReadSemesters = computed(() => can('semesters.read'))
  const canRdm = computed(() => can('assessment-items.rdm'))

  const accountQuery = useQuery({
    queryKey: rdmKeys.account(),
    queryFn: () => rdmApi.getAccount(),
    enabled: canRdm,
    retry: false,
  })
  const configured = computed(
    () => accountQuery.data.value?.configured ?? false,
  )

  const semesterId = ref('')
  const selectedGrade = ref('')
  const selectedClassroom = ref('')
  const search = ref('')
  const resend = ref(false)
  const activeBatchId = ref<string | null>(null)
  const batchStartedAt = ref(0)
  const actionError = ref('')

  const semestersQuery = useSemestersQuery({ enabled: canReadSemesters })
  const semesters = computed(() => semestersQuery.data.value ?? [])

  watch(
    semesters,
    (list) => {
      if (list.length === 0 || semesterId.value) return
      const active = list.find((s) => s.isActive) ?? list[0]
      if (active) semesterId.value = active.id
    },
    { immediate: true },
  )

  const running = computed(() => activeBatchId.value !== null)

  const statusQuery = useQuery({
    queryKey: computed(() => rdmKeys.pushStatus(semesterId.value)),
    queryFn: () => rdmApi.pushStatus(semesterId.value),
    enabled: computed(
      () => canReadSemesters.value && semesterId.value.length > 0,
    ),
    refetchInterval: computed(() =>
      activeBatchId.value !== null ? POLL_MS : false,
    ),
  })

  const rows = computed(() => statusQuery.data.value ?? [])

  const gradeOptions = computed(() => {
    const set = new Set<string>()
    for (const row of rows.value) {
      const g = gradeOfClass(row.className)
      if (g) set.add(g)
    }
    return Array.from(set).sort(compareGrades)
  })

  const classroomOptions = computed(() => {
    if (!selectedGrade.value) return []
    const set = new Set<string>()
    for (const row of rows.value) {
      if (gradeOfClass(row.className) !== selectedGrade.value) continue
      const cls = row.className.trim()
      if (cls) set.add(cls)
    }
    return Array.from(set).sort((a, b) =>
      a.localeCompare(b, 'id', { numeric: true }),
    )
  })

  watch(semesterId, (next, prev) => {
    if (prev && next !== prev) {
      selectedGrade.value = ''
      selectedClassroom.value = ''
    }
  })

  watch(selectedGrade, () => {
    if (
      selectedClassroom.value &&
      !classroomOptions.value.includes(selectedClassroom.value)
    ) {
      selectedClassroom.value = ''
    }
  })

  const filteredRows = computed(() => {
    if (!selectedGrade.value || !selectedClassroom.value) return []
    const keyword = search.value.trim().toLowerCase()
    return rows.value.filter((row) => {
      if (row.className.trim() !== selectedClassroom.value) return false
      if (!keyword) return true
      return `${row.className} ${row.subjectName} ${row.teacherName ?? ''}`
        .toLowerCase()
        .includes(keyword)
    })
  })

  watch(
    () => [statusQuery.dataUpdatedAt.value, statusQuery.data.value] as const,
    ([updatedAt, data]) => {
      if (!activeBatchId.value || !data || updatedAt <= batchStartedAt.value) {
        return
      }
      const pending = data.some(
        (row) => row.lastPush?.batchId !== activeBatchId.value,
      )
      if (!pending) {
        activeBatchId.value = null
      }
    },
  )

  const pushAllMutation = useMutation({
    mutationFn: () => rdmApi.pushAll(semesterId.value, resend.value),
    onSuccess: (res) => {
      actionError.value = ''
      batchStartedAt.value = statusQuery.dataUpdatedAt.value
      activeBatchId.value = res.batchId
    },
    onError: (err) => {
      actionError.value = rdmErrorMessage(err, 'Gagal memulai kirim ke RDM.')
    },
  })

  const error = computed(() => {
    if (actionError.value) return actionError.value
    if (statusQuery.error.value) {
      return rdmErrorMessage(
        statusQuery.error.value,
        'Gagal memuat status kirim ke RDM.',
      )
    }
    return ''
  })

  const loading = computed(
    () =>
      canReadSemesters.value &&
      (semestersQuery.isPending.value ||
        (semesterId.value.length > 0 && statusQuery.isPending.value)),
  )

  return {
    canReadSemesters,
    configured,
    semesters,
    semesterId,
    selectedGrade,
    selectedClassroom,
    search,
    gradeOptions,
    classroomOptions,
    rows,
    filteredRows,
    loading,
    error,
    resend,
    running,
    pushAll: async () => {
      if (!semesterId.value || running.value) return
      actionError.value = ''
      try {
        await pushAllMutation.mutateAsync()
      } catch {
        return
      }
    },
  }
}
