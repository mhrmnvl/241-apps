import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { notifyError } from '@mts241alikhlash/web-shared/utils/notify-error'
import {
  examEventService,
  type CandidateStudent,
} from '@/features/exam-event/services/examEventService'
import type { IssueParticipantNumbersResult } from '../api/participantNumberApi'
import type { ParticipantNumberRow } from '../components/participantNumberColumns'
import { participantNumberService } from '../services/participantNumberService'

const gradeKey = (row: CandidateStudent) => gradeText(row.gradeName)
const classroomKey = (row: CandidateStudent) =>
  row.classroomName?.trim() || row.className?.trim() || ''

export function useParticipantNumbers() {
  const semesterId = ref('')
  const candidates = ref<CandidateStudent[]>([])
  const numbers = ref(new Map<string, string>())
  const loading = ref(false)
  const loadFailed = ref(false)
  const issuing = ref(false)
  const search = ref('')
  const grade = ref('ALL')
  const classroom = ref('ALL')
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const lastIssue = ref<IssueParticipantNumbersResult | null>(null)
  let requestId = 0

  const rows = computed<ParticipantNumberRow[]>(() =>
    candidates.value.map((row) => ({
      ...row,
      number: numbers.value.get(row.studentId) ?? null,
    })),
  )

  const issuedCount = computed(
    () => rows.value.filter((row) => row.number !== null).length,
  )

  const gradeOptions = computed(() => {
    const set = new Set<string>()
    for (const row of rows.value) {
      const label = gradeKey(row)
      if (label && label !== '-') set.add(label)
    }
    return [...set].sort((a, b) => a.localeCompare(b, 'id', { numeric: true }))
  })

  const classroomOptions = computed(() => {
    const set = new Set<string>()
    for (const row of rows.value) {
      if (grade.value !== 'ALL' && gradeKey(row) !== grade.value) continue
      const label = classroomKey(row)
      if (label) set.add(label)
    }
    return [...set].sort((a, b) => a.localeCompare(b, 'id', { numeric: true }))
  })

  const filteredRows = computed(() => {
    const keyword = search.value.trim().toLocaleLowerCase('id')
    return rows.value.filter((row) => {
      if (grade.value !== 'ALL' && gradeKey(row) !== grade.value) return false
      if (classroom.value !== 'ALL' && classroomKey(row) !== classroom.value) {
        return false
      }
      if (!keyword) return true
      return (
        (row.name ?? '').toLocaleLowerCase('id').includes(keyword) ||
        (row.nis ?? '').toLowerCase().includes(keyword) ||
        (row.number ?? '').toLowerCase().includes(keyword)
      )
    })
  })

  const hasActiveFilter = computed(
    () =>
      search.value.trim() !== '' ||
      grade.value !== 'ALL' ||
      classroom.value !== 'ALL',
  )

  const skippedNames = computed(() => {
    const byId = new Map(candidates.value.map((row) => [row.studentId, row]))
    return (lastIssue.value?.skipped ?? []).map((id) => {
      const row = byId.get(id)
      return row ? `${row.name ?? '-'} (${row.nis ?? '-'})` : id
    })
  })

  function changePageSize(size: number) {
    pageSize.value = size
    page.value = 1
  }

  async function load(id: string) {
    const current = ++requestId
    loading.value = true
    loadFailed.value = false
    try {
      const roster = await examEventService.loadCandidates(id)
      const found = await participantNumberService.loadNumbers(
        id,
        roster.map((row) => row.studentId),
      )
      if (current !== requestId) return
      candidates.value = roster
      numbers.value = found
    } catch {
      if (current !== requestId) return
      candidates.value = []
      numbers.value = new Map()
      loadFailed.value = true
    } finally {
      if (current === requestId) loading.value = false
    }
  }

  async function issue() {
    if (!semesterId.value || issuing.value) return
    issuing.value = true
    try {
      const result = await participantNumberService.issue(semesterId.value)
      lastIssue.value = result
      toast.success(`${result.issued} nomor peserta diterbitkan.`)
      await load(semesterId.value)
    } catch (err: unknown) {
      notifyError(err, 'Gagal menerbitkan nomor.')
    } finally {
      issuing.value = false
    }
  }

  watch(semesterId, (id) => {
    grade.value = 'ALL'
    classroom.value = 'ALL'
    page.value = 1
    lastIssue.value = null
    if (id) void load(id)
    else {
      candidates.value = []
      numbers.value = new Map()
    }
  })

  watch(grade, () => {
    if (
      classroom.value !== 'ALL' &&
      !classroomOptions.value.includes(classroom.value)
    ) {
      classroom.value = 'ALL'
    }
  })

  watch([search, grade, classroom], () => {
    page.value = 1
  })

  return {
    semesterId,
    loading,
    loadFailed,
    reload: () => void load(semesterId.value),
    issuing,
    search,
    grade,
    classroom,
    gradeOptions,
    classroomOptions,
    hasActiveFilter,
    page,
    pageSize,
    lastIssue,
    rows,
    issuedCount,
    filteredRows,
    skippedNames,
    changePageSize,
    issue,
  }
}
