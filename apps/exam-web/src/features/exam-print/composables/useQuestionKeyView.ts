import { nextTick, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { provideCardHeader } from '@/features/exam-room/components/cardHeader'
import { closePrintTab, openPrintTab, printStack } from '../printDocument'
import { waitForPrintImages } from '../printImages'
import {
  questionKeySheetService,
  type LoadedQuestionKeySheet,
  type QuestionKeyTarget,
} from '../services/questionKeySheetService'
import { useQuestionKeyData } from './useQuestionKeyData'

export function useQuestionKeyView() {
  const router = useRouter()
  const data = useQuestionKeyData()
  const printing = ref(false)
  const previewOpen = ref(false)
  const preview = ref<LoadedQuestionKeySheet | null>(null)
  const printList = ref<LoadedQuestionKeySheet[]>([])

  function goTo(nextEventId: string | null, nextSubjectId?: string | null) {
    const params: Record<string, string> = {}
    if (nextEventId !== null) params.eventId = nextEventId
    if (nextEventId !== null && nextSubjectId) params.subjectId = nextSubjectId
    void router.push({ name: 'ExamPrintQuestionKeys', params })
  }

  async function printLoadedTargets(list: QuestionKeyTarget[]) {
    const loaded = await questionKeySheetService.loadSheets(list)
    if (loaded.length === 0) {
      toast.info('Tidak ada soal untuk dicetak.')
      return
    }
    await questionKeySheetService.preloadSheetImages(loaded)
    printList.value = loaded
    try {
      await nextTick()
      await waitForPrintImages()
      await printStack()
    } finally {
      printList.value = []
    }
  }

  async function printTargets(list: QuestionKeyTarget[]) {
    if (printing.value || list.length === 0) return
    printing.value = true
    openPrintTab()
    try {
      await printLoadedTargets(list)
    } catch {
      toast.error('Gagal memuat daftar soal dan kunci.')
    } finally {
      closePrintTab()
      printing.value = false
    }
  }

  async function printEvent(targetEventId: string) {
    if (printing.value) return
    printing.value = true
    openPrintTab()
    try {
      const list =
        data.targetsForEvent.value === targetEventId && data.targetsLoaded.value
          ? data.targets.value
          : await questionKeySheetService.loadTargets(targetEventId)
      if (list.length === 0) {
        toast.info('Tidak ada paket soal pada periode ini.')
        return
      }
      await printLoadedTargets(list)
    } catch {
      toast.error('Gagal memuat daftar soal dan kunci.')
    } finally {
      closePrintTab()
      printing.value = false
    }
  }

  async function openPreview(target: QuestionKeyTarget) {
    if (printing.value) return
    printing.value = true
    try {
      const [loaded] = await questionKeySheetService.loadSheets([target])
      if (loaded === undefined) {
        toast.info('Paket soal tidak ditemukan.')
        return
      }
      await questionKeySheetService.preloadSheetImages([loaded])
      preview.value = loaded
      previewOpen.value = true
    } catch {
      toast.error('Gagal memuat daftar soal dan kunci.')
    } finally {
      printing.value = false
    }
  }

  watch(data.eventId, (next) => void data.loadTargets(next), {
    immediate: true,
  })
  watch([data.eventId, data.subjectId], () => {
    data.search.value = ''
    data.page.value = 1
  })
  watch([data.search, data.semesterId, data.status], () => {
    data.page.value = 1
  })
  watch(
    [
      data.loading,
      data.eventsLoaded,
      data.targetsLoaded,
      data.activeEvent,
      data.activeSubject,
    ],
    () => {
      if (data.loading.value) return
      if (
        data.eventId.value !== null &&
        data.eventsLoaded.value &&
        data.activeEvent.value === null
      ) {
        goTo(null)
        return
      }
      if (
        data.subjectId.value !== null &&
        data.activeEvent.value !== null &&
        data.targetsLoaded.value &&
        data.targetsForEvent.value === data.activeEvent.value.id &&
        data.activeSubject.value === null
      ) {
        goTo(data.activeEvent.value.id)
      }
    },
  )

  useBreadcrumbs(() => [
    { title: 'Ujian', href: '#' },
    { title: 'Cetak Dokumen', href: '#' },
    {
      title: 'Daftar Soal dan Kunci',
      href: data.activeEvent.value ? '/exam/print/question-keys' : '#',
    },
    ...(data.activeEvent.value
      ? [
          {
            title: data.activeEvent.value.name,
            href: data.activeSubject.value
              ? `/exam/print/question-keys/${data.activeEvent.value.id}`
              : '#',
          },
        ]
      : []),
    ...(data.activeSubject.value
      ? [{ title: data.activeSubject.value.subject, href: '#' }]
      : []),
  ])

  void data.loadEvents()
  provideCardHeader(data.activeEvent)

  return {
    ...data,
    printing,
    previewOpen,
    preview,
    printList,
    goTo,
    printTargets,
    printEvent,
    openPreview,
  }
}
