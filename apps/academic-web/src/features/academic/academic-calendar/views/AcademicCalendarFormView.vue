<script setup lang="ts">
import { ref } from 'vue'
import { useRoute } from 'vue-router'
import { Loader2 } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardHeader, CardTitle } from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import CalendarFormFields from '../components/CalendarFormFields.vue'
import { useCalendarFormPage } from '../composables/useCalendarFormPage'

const route = useRoute()
const isDeleteAlertOpen = ref(false)

const {
  eventTitle,
  isEditMode,
  isLoadingEvent,
  isSaving,
  isDeleting,
  canReadCalendarTypes,
  canReadAcademicYears,
  canDelete,
  selectableTypes,
  dateRangeValue,
  dateRangeError,
  submitError,
  handleRangeUpdate,
  onSubmit,
  onDelete,
  onCancel,
} = useCalendarFormPage()

useBreadcrumbs(() => {
  const name = isEditMode.value ? eventTitle.value : null
  if (!name) return null
  const trail = route.meta.breadcrumbs ?? []
  return [...trail.slice(0, -1), { title: name }]
})

async function confirmDelete() {
  await onDelete()
  isDeleteAlertOpen.value = false
}
</script>

<template>
  <div class="space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke manajemen kalender"
            @click="onCancel"
          />
          <CardTitle size="lg">
            {{ isEditMode ? 'Edit Agenda Kalender' : 'Tambah Agenda Kalender' }}
          </CardTitle>
        </div>
      </CardHeader>

      <div
        v-if="isLoadingEvent"
        class="flex flex-col items-center justify-center space-y-4 p-6 py-20"
      >
        <span class="animate-pulse text-sm text-muted-foreground">
          Memuat data detail agenda...
        </span>
      </div>

      <form
        v-else
        class="flex flex-col"
        @submit.prevent="onSubmit"
      >
        <CalendarFormFields
          :selectable-types="selectableTypes"
          :can-read-calendar-types="canReadCalendarTypes"
          :can-read-academic-years="canReadAcademicYears"
          :is-edit-mode="isEditMode"
          :disabled="isSaving || isDeleting"
          :date-range-value="dateRangeValue"
          :date-range-error="dateRangeError"
          :submit-error="submitError"
          @update:date-range="handleRangeUpdate"
        />

        <div
          class="flex items-center justify-between border-t bg-background px-6 py-4"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="isSaving || isDeleting"
            @click="onCancel"
          >
            Batal
          </Button>
          <div class="flex items-center gap-2">
            <Button
              v-if="isEditMode && canDelete"
              type="button"
              variant="destructive"
              :disabled="isSaving || isDeleting"
              @click="isDeleteAlertOpen = true"
            >
              {{ isDeleting ? 'Menghapus...' : 'Hapus' }}
            </Button>
            <Button
              type="submit"
              :disabled="isSaving || isDeleting"
            >
              <Loader2
                v-if="isSaving"
                class="size-4 animate-spin"
              />
              {{ isSaving ? 'Menyimpan...' : 'Simpan' }}
            </Button>
          </div>
        </div>
      </form>
    </Card>

    <AlertDialog v-model:open="isDeleteAlertOpen">
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Apakah Anda yakin?</AlertDialogTitle>
          <AlertDialogDescription>
            Tindakan ini tidak dapat dibatalkan. Agenda kalender ini akan
            dihapus secara permanen.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <Button
            type="button"
            variant="outline"
            :disabled="isDeleting"
            @click="isDeleteAlertOpen = false"
          >
            Batal
          </Button>
          <Button
            type="button"
            variant="destructive"
            :disabled="isDeleting"
            @click="confirmDelete"
          >
            {{ isDeleting ? 'Menghapus...' : 'Hapus' }}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  </div>
</template>
