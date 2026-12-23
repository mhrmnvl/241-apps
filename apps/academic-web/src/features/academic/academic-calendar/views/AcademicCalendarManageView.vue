<script setup lang="ts">
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import AcademicCalendarTableView from '../components/AcademicCalendarTableView.vue'
import { useAcademicCalendars } from '../composables/useAcademicCalendars'
import type { CalendarEventData } from '../types'

const router = useRouter()
const tableViewRef = ref<{ clearSelection: () => void } | null>(null)

const {
  events,
  isLoading,
  isError,
  errorMessage,
  isDeletingBulk,
  canCreate,
  canUpdate,
  canDelete,
  refetch,
  deleteCalendar,
  deleteBulkCalendars,
} = useAcademicCalendars()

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
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke kalender pendidikan"
            @click="void router.push('/academic/education-calendar')"
          />
          <CardTitle size="lg">Manajemen Kalender</CardTitle>
        </div>
        <div
          v-if="canCreate"
          class="flex gap-2"
        >
          <Button
            type="button"
            @click="navigateToCreate"
          >
            <Plus class="size-4" />
            Tambah Agenda
          </Button>
        </div>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-3 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat daftar agenda kalender</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>{{ errorMessage }}</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <AcademicCalendarTableView
          v-else
          ref="tableViewRef"
          :table-events="events"
          :is-loading="isLoading"
          :is-deleting-bulk="isDeletingBulk"
          :can-update="canUpdate"
          :can-delete="canDelete"
          @delete-bulk="handleDeleteBulk"
          @delete-one="handleDeleteOne"
          @edit="navigateToEdit"
        />
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
