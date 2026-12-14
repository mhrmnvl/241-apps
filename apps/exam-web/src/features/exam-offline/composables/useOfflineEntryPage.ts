import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { buildOfflineEntryColumns } from '../components/offlineScoreColumns'
import { examOfflineService } from '../services/examOfflineService'
import { OFFLINE_SCORES_PATH, offlineKindLabel } from '../types'
import { pastedColumn } from '../utils/score'
import { useOfflineScoreEntry } from './useOfflineScoreEntry'

function focusNextScoreInput(event: KeyboardEvent) {
  const current = event.target as HTMLElement
  const scope = current.closest('table, [data-slot="data-table-cards"]')
  if (scope === null) return
  const inputs = [
    ...scope.querySelectorAll<HTMLInputElement>(
      'input[data-score-input]:not(:disabled)',
    ),
  ]
  inputs[inputs.indexOf(current as HTMLInputElement) + 1]?.focus()
}

export function useOfflineEntryPage() {
  const route = useRoute()
  const router = useRouter()
  const { hasPermission } = useAuthSession()
  const scheduleId = computed(() => String(route.params.scheduleId ?? ''))
  const canWrite = computed(
    () =>
      hasPermission('exam-grading.grade') ||
      hasPermission('exam-grading.manage-all'),
  )

  const entry = useOfflineScoreEntry(scheduleId)
  void entry.load()

  const importOpen = ref(false)
  const downloading = ref(false)
  const pasteSummary = ref('')
  const publishOpen = ref(false)
  const publishing = ref(false)
  const publishMessage = ref<string | null>(null)
  const publishResult = ref('')

  const blockingNames = computed(() =>
    entry.blockingRows.value.map((item) => item.name ?? '-').join(', '),
  )

  const missingNames = computed(() =>
    entry.missingRows.value.map(
      (item) => item.name ?? item.participantNumber ?? '-',
    ),
  )

  function openPublish() {
    publishMessage.value = null
    publishOpen.value = true
  }

  async function publish() {
    publishing.value = true
    const outcome = await examOfflineService.publish(
      scheduleId.value,
      entry.missingRows.value.length > 0,
    )
    publishing.value = false
    if (!outcome.success) {
      if (outcome.missing) await entry.reloadRoster()
      publishMessage.value = outcome.error
      return
    }
    publishOpen.value = false
    publishResult.value = `${outcome.data.queued} nilai masuk antrean pengiriman ke penilaian; ${outcome.data.missing} belum dinilai tidak dikirim; ${outcome.data.absent} siswa tidak hadir tidak dikirim.`
    await entry.reloadRoster()
  }

  const title = computed(() =>
    entry.schedule.value
      ? `${entry.schedule.value.subjectName ?? '-'} · ${entry.schedule.value.classroomName ?? '-'}`
      : 'Nilai Offline',
  )

  useBreadcrumbs(() => [
    { title: 'Ujian', href: '#' },
    { title: 'Nilai Offline', href: OFFLINE_SCORES_PATH },
    { title: title.value, href: '#' },
  ])

  const summary = computed(() => {
    const current = entry.schedule.value
    if (current === null) return []
    return [
      { label: 'Mata Pelajaran', value: current.subjectName ?? '-' },
      { label: 'Kelas', value: current.classroomName ?? '-' },
      {
        label: 'Jenis',
        value: `Offline · ${offlineKindLabel(current.offlineKind)}`,
      },
      { label: 'Maksimum', value: String(current.maxScore) },
      { label: 'Dinilai', value: String(entry.counts.value.scored) },
      { label: 'Tidak hadir', value: String(entry.counts.value.absent) },
      { label: 'Belum dinilai', value: String(entry.counts.value.missing) },
      { label: 'Terkirim', value: String(entry.counts.value.sent) },
    ]
  })

  function onScoreKeydown(studentId: string, event: KeyboardEvent) {
    if (event.key !== 'Enter') return
    event.preventDefault()
    entry.commit(studentId)
    focusNextScoreInput(event)
  }

  function onPaste(studentId: string, event: ClipboardEvent) {
    const text = event.clipboardData?.getData('text/plain') ?? ''
    const column = pastedColumn(text)
    if (column.ok && column.lines.length <= 1) return
    event.preventDefault()
    pasteSummary.value = entry.paste(studentId, text)
  }

  const columns = computed(() =>
    buildOfflineEntryColumns({
      drafts: entry.drafts,
      rowStates: entry.rowStates,
      canWrite: canWrite.value,
      onScore: entry.setScore,
      onNote: entry.setNote,
      onCommit: entry.commit,
      onScoreKeydown,
      onPaste,
    }),
  )

  async function download() {
    downloading.value = true
    await examOfflineService.downloadSheet(scheduleId.value)
    downloading.value = false
  }

  return {
    router,
    scheduleId,
    canWrite,
    entry,
    importOpen,
    downloading,
    pasteSummary,
    publishOpen,
    publishing,
    publishMessage,
    publishResult,
    blockingNames,
    missingNames,
    title,
    summary,
    columns,
    openPublish,
    publish,
    download,
  }
}
