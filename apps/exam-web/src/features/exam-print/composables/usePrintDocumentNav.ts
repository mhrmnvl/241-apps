import { onScopeDispose, watch, type Ref } from 'vue'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import type { ExamEvent } from '@/features/exam-event/types'
import { provideCardHeader } from '@/features/exam-room/components/cardHeader'
import type { PrintDocumentKey, PrintPackRoom } from '../types'

function warnBeforeLeave(event: BeforeUnloadEvent) {
  event.preventDefault()
}

export function usePrintDocumentNav(options: {
  doc: Ref<PrintDocumentKey>
  definitionTitle: Ref<string>
  credentialsHeld: Ref<boolean>
  loading: Ref<boolean>
  eventsLoaded: Ref<boolean>
  dataLoaded: Ref<boolean>
  dataForEvent: Ref<string | null>
  eventId: Ref<string | null>
  roomId: Ref<string | null>
  activeEvent: Ref<ExamEvent | null>
  activeRoom: Ref<PrintPackRoom | null>
  search: Ref<string>
  semesterId: Ref<string>
  status: Ref<string>
  page: Ref<number>
  loadEventData: (targetEventId: string | null) => Promise<void>
  goTo: (nextEventId: string | null, nextRoomId?: string | null) => void
}) {
  watch(options.credentialsHeld, (held) => {
    if (held) window.addEventListener('beforeunload', warnBeforeLeave)
    else window.removeEventListener('beforeunload', warnBeforeLeave)
  })
  onScopeDispose(() =>
    window.removeEventListener('beforeunload', warnBeforeLeave),
  )
  watch(options.eventId, (next) => void options.loadEventData(next), {
    immediate: true,
  })
  watch(
    [options.search, options.semesterId, options.status],
    () => {
      options.page.value = 1
    },
    { flush: 'sync' },
  )
  watch([options.eventId, options.roomId], () => {
    options.search.value = ''
    options.page.value = 1
  })
  watch(
    [
      options.loading,
      options.eventsLoaded,
      options.dataLoaded,
      options.activeEvent,
      options.activeRoom,
    ],
    () => {
      if (options.loading.value) return
      if (
        options.eventId.value !== null &&
        options.eventsLoaded.value &&
        options.activeEvent.value === null
      ) {
        options.goTo(null)
        return
      }
      if (
        options.roomId.value !== null &&
        options.activeEvent.value !== null &&
        options.dataLoaded.value &&
        options.dataForEvent.value === options.activeEvent.value.id &&
        options.activeRoom.value === null
      ) {
        options.goTo(options.activeEvent.value.id)
      }
    },
  )

  useBreadcrumbs(() => {
    const baseHref = `/exam/print/${options.doc.value}`
    return [
      { title: 'Ujian', href: '#' },
      { title: 'Cetak Dokumen', href: '#' },
      {
        title: options.definitionTitle.value,
        href: options.activeEvent.value ? baseHref : '#',
      },
      ...(options.activeEvent.value
        ? [
            {
              title: options.activeEvent.value.name,
              href: options.activeRoom.value
                ? `${baseHref}/${options.activeEvent.value.id}`
                : '#',
            },
          ]
        : []),
      ...(options.activeRoom.value
        ? [
            {
              title: `${options.activeRoom.value.code} · ${options.activeRoom.value.name}`,
              href: '#',
            },
          ]
        : []),
    ]
  })

  provideCardHeader(options.activeEvent)
}
