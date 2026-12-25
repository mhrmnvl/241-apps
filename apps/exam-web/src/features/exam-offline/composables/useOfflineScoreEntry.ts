import { computed, nextTick, reactive, ref, type Ref } from 'vue'
import { examOfflineService } from '../services/examOfflineService'
import {
  SCORE_PUBLISHED_CODE,
  type OfflineRosterRow,
  type OfflineSchedule,
} from '../types'
import { applyPastedScores } from './offlineScorePaste'
import {
  NOTE_UNSAVED,
  SAVE_DELAY_MS,
  adoptRowDraft,
  applyRosterDrafts,
  blockingRosterRows,
  loadScheduleAndRoster,
  offlineRosterCounts,
  payloadForRow,
  scoreText,
  type RowDraft,
  type RowState,
  type RowStatus,
} from './offlineScoreState'

export type { RowDraft, RowState, RowStatus }

export function useOfflineScoreEntry(scheduleId: Ref<string>) {
  const schedule = ref<OfflineSchedule | null>(null)
  const rows = ref<OfflineRosterRow[]>([])
  const loading = ref(false)
  const loadError = ref<string | null>(null)
  const lastError = ref('')
  const drafts = reactive<Record<string, RowDraft>>({})
  const rowStates = reactive<Record<string, RowState>>({})
  const timers = new Map<string, ReturnType<typeof setTimeout>>()
  const inFlight = new Set<string>()
  const again = new Set<string>()
  const queued = ref(0)

  const maxScore = computed(() => schedule.value?.maxScore ?? 0)
  const rowOf = (studentId: string) =>
    rows.value.find((item) => item.studentId === studentId)

  function setState(
    studentId: string,
    status: RowStatus,
    message: string | null = null,
  ) {
    rowStates[studentId] = { status, message }
  }

  function applyRoster(list: OfflineRosterRow[]) {
    rows.value = list
    applyRosterDrafts(list, drafts, rowStates)
  }

  async function reloadRoster(): Promise<boolean> {
    const roster = await examOfflineService.loadRoster(scheduleId.value)
    if (!roster.success) {
      loadError.value = roster.error
      return false
    }
    applyRoster(roster.data)
    return true
  }

  async function load() {
    loading.value = true
    loadError.value = null
    try {
      const outcome = await loadScheduleAndRoster(scheduleId.value)
      if (!outcome.ok) {
        loadError.value = outcome.error
        return
      }
      schedule.value = outcome.schedule
      applyRoster(outcome.roster)
    } finally {
      loading.value = false
    }
  }

  function setScore(studentId: string, text: string) {
    const draft = drafts[studentId]
    if (!draft) return
    draft.score = text
    if (rowStates[studentId]?.status === 'saved') setState(studentId, 'idle')
  }

  function setNote(studentId: string, text: string) {
    const draft = drafts[studentId]
    if (!draft) return
    draft.note = text
    if (rowStates[studentId]?.status === 'saved') setState(studentId, 'idle')
  }

  async function announce(message: string) {
    lastError.value = ''
    await nextTick()
    lastError.value = message
  }

  const payloadOf = (studentId: string) =>
    payloadForRow(rowOf(studentId), drafts[studentId], maxScore.value)

  function validate(studentId: string): boolean {
    const payload = payloadOf(studentId)
    if (typeof payload === 'string') {
      setState(studentId, 'invalid', payload)
      return false
    }
    if (rowStates[studentId]?.status === 'invalid') setState(studentId, 'idle')
    return payload !== null
  }

  async function save(studentId: string) {
    if (inFlight.has(studentId)) {
      again.add(studentId)
      return
    }
    const payload = payloadOf(studentId)
    if (payload === null || typeof payload === 'string') {
      validate(studentId)
      return
    }
    inFlight.add(studentId)
    setState(studentId, 'saving')
    const sent = { ...drafts[studentId] }
    const result = await examOfflineService.save(
      scheduleId.value,
      studentId,
      payload,
    )
    inFlight.delete(studentId)
    if (result.success) {
      again.delete(studentId)
      rows.value = rows.value.map((item) =>
        item.studentId === studentId ? result.data : item,
      )
      const draft = drafts[studentId]
      if (draft.score === sent.score && draft.note === sent.note) {
        adoptRowDraft(drafts, result.data)
        setState(studentId, 'saved')
      } else {
        setState(studentId, 'idle')
        commit(studentId)
      }
      return
    }
    const row = rowOf(studentId)
    let message = result.error
    if (result.code === SCORE_PUBLISHED_CODE && row) {
      drafts[studentId].score = scoreText(row.rawScore)
      if (drafts[studentId].note !== (row.note ?? '')) {
        message = `${result.error} ${NOTE_UNSAVED}`
      }
    }
    setState(studentId, 'error', message)
    await announce(`${row?.name ?? 'Siswa'}: ${result.error}`)
    if (again.delete(studentId)) await save(studentId)
  }

  function commit(studentId: string) {
    const existing = timers.get(studentId)
    if (existing !== undefined) {
      clearTimeout(existing)
      queued.value -= 1
    }
    if (!validate(studentId)) {
      timers.delete(studentId)
      return
    }
    queued.value += 1
    timers.set(
      studentId,
      setTimeout(() => {
        timers.delete(studentId)
        queued.value -= 1
        void save(studentId)
      }, SAVE_DELAY_MS),
    )
  }

  const paste = (studentId: string, text: string) =>
    applyPastedScores({
      rows: rows.value,
      studentId,
      text,
      maxScore: maxScore.value,
      setScore,
      commit,
    })

  const pending = computed(
    () =>
      queued.value > 0 ||
      Object.values(rowStates).some((state) => state.status === 'saving'),
  )
  const counts = computed(() => offlineRosterCounts(rows.value))
  const missingRows = computed(() =>
    rows.value.filter((item) => item.status === 'MISSING'),
  )
  const blockingRows = computed(() =>
    blockingRosterRows(rows.value, rowStates, payloadOf),
  )
  const absentSentRows = computed(() =>
    rows.value.filter(
      (item) => item.status === 'ABSENT' && item.publication === 'SENT',
    ),
  )

  return {
    schedule,
    rows,
    loading,
    loadError,
    lastError,
    drafts,
    rowStates,
    pending,
    counts,
    missingRows,
    absentSentRows,
    blockingRows,
    load,
    reloadRoster,
    setScore,
    setNote,
    commit,
    paste,
  }
}
