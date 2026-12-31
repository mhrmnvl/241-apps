<script setup lang="ts">
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { PageCard, SelectFilter, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  queryEnum,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import AcademicCalendarTableView from '../components/AcademicCalendarTableView.vue'
import { useAcademicCalendars } from '../composables/useAcademicCalendars'
import type { CalendarEventData } from '../types'

const router = useRouter()
const tableViewRef = ref<{ clearSelection: () => void } | null>(null)

const MARK_OPTIONS = [
  { value: '', label: 'Semua agenda' },
  { value: 'true', label: 'Tampil di situs' },
  { value: 'false', label: 'Tidak tampil' },
] as const

const markFilter = useQueryState(
  'isPublic',
  queryEnum(['', 'true', 'false'], ''),
)
const shownMark = computed(() =>
  markFilter.value ? markFilter.value === 'true' : undefined,
)

const {
  events,
  isLoading,
  isFetching,
  errorMessage,
  isDeletingBulk,
  isMarking,
  canCreate,
  canUpdate,
  canDelete,
  refetch,
  deleteCalendar,
  deleteBulkCalendars,
  setCalendarsPublic,
} = useAcademicCalendars(shownMark)

function navigateToCreate() {
  void router.push({ name: 'academic-calendar-create' })
}

function navigateToEdit(eventObj: CalendarEventData) {
  void router.push({
    name: 'academic-calendar-edit',
    params: { id: eventObj.id },
  })
}

async function handleDeleteOne(
  eventObj: CalendarEventData,
  { closeAlert, setLoading }: DeleteActionCallbacks,
) {
  setLoading(true)
  if (await deleteCalendar(eventObj.id)) {
    closeAlert()
  }
  setLoading(false)
}

async function handleDeleteBulk(ids: string[]) {
  if (await deleteBulkCalendars(ids)) {
    tableViewRef.value?.clearSelection()
  }
}

async function handleSetPublic(ids: string[], isPublic: boolean) {
  if (await setCalendarsPublic(ids, isPublic)) {
    tableViewRef.value?.clearSelection()
  }
}
</script>

<template>
  <PageCard
    title="Manajemen Kalender"
    back-label="Kembali ke kalender pendidikan"
    @back="void router.push('/academic/education-calendar')"
  >
    <template
      v-if="canCreate"
      #actions
    >
      <Button
        type="button"
        class="shrink-0"
        @click="navigateToCreate"
      >
        <Plus class="size-4" />
        Tambah Agenda
      </Button>
    </template>

    <ServiceUnavailable
      v-if="errorMessage"
      subject="Agenda kalender"
      :message="errorMessage"
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <AcademicCalendarTableView
      v-else
      ref="tableViewRef"
      :table-events="events"
      :is-loading="isLoading"
      :is-deleting-bulk="isDeletingBulk"
      :is-marking="isMarking"
      :can-update="canUpdate"
      :can-delete="canDelete"
      @delete-bulk="handleDeleteBulk"
      @delete-one="handleDeleteOne"
      @edit="navigateToEdit"
      @set-public="handleSetPublic"
    >
      <template #filters>
        <SelectFilter
          v-model="markFilter"
          label="Situs madrasah"
          :options="MARK_OPTIONS"
        />
      </template>
    </AcademicCalendarTableView>
  </PageCard>
</template>
