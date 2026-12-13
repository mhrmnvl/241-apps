import { computed, ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import { notifyError } from '@mts241alikhlash/web-shared/utils/notify-error'
import {
  examEventService,
  type CandidateStudent,
} from '@/features/exam-event/services/examEventService'
import type { IssueParticipantNumbersResult } from '../api/participantNumberApi'
import type { ParticipantNumberRow } from '../components/participantNumberColumns'
import { participantNumberService } from '../services/participantNumberService'

export function useParticipantNumbers() {
  const semesterId = ref('')
  const candidates = ref<CandidateStudent[]>([])
  const numbers = ref(new Map<string, string>())
  const loading = ref(false)
  const issuing = ref(false)
  const search = ref('')
  const page = ref(1)
  const pageSize = ref(25)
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

  const filteredRows = computed(() => {
    const keyword = search.value.trim().toLocaleLowerCase('id')
    if (!keyword) return rows.value
    return rows.value.filter(
      (row) =>
        (row.name ?? '').toLocaleLowerCase('id').includes(keyword) ||
        (row.nis ?? '').toLowerCase().includes(keyword),
    )
  })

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
    try {
      const roster = await examEventService.loadCandidates(id)
      const found = await participantNumberService.loadNumbers(
        id,
        roster.map((row) => row.studentId),
      )
      if (current !== requestId) return
      candidates.value = roster
      numbers.value = found
    } catch (err: unknown) {
      if (current !== requestId) return
      candidates.value = []
      numbers.value = new Map()
      notifyError(err, 'Gagal memuat nomor peserta.')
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
    page.value = 1
    lastIssue.value = null
    if (id) void load(id)
    else {
      candidates.value = []
      numbers.value = new Map()
    }
  })

  watch(search, () => {
    page.value = 1
  })

  return {
    semesterId,
    loading,
    issuing,
    search,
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
