<script setup lang="ts">
import { ref } from 'vue'
import { useRoute } from 'vue-router'
import { Loader2, Save } from '@lucide/vue'
import { ConfirmDialog, PageCard } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import CalendarFormFields from '../components/CalendarFormFields.vue'
import { useCalendarFormPage } from '../composables/useCalendarFormPage'

const route = useRoute()
const isDeleteAlertOpen = ref(false)

const {
  values,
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
  handleMarkUpdate,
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
  <PageCard
    :title="isEditMode ? 'Ubah Agenda Kalender' : 'Tambah Agenda Kalender'"
    back-label="Kembali ke manajemen kalender"
    @back="onCancel"
  >
    <div
      v-if="isLoadingEvent"
      class="space-y-4"
    >
      <Skeleton
        v-for="i in 4"
        :key="i"
        class="h-9 w-full"
      />
    </div>
    <form
      v-else
      id="calendar-form"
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
        :is-public="values.isPublic ?? false"
        @update:date-range="handleRangeUpdate"
        @update:is-public="handleMarkUpdate"
      />
    </form>
    <template
      v-if="!isLoadingEvent"
      #footer
    >
      <Button
        v-if="isEditMode && canDelete"
        type="button"
        variant="destructive"
        class="mr-auto"
        :disabled="isSaving || isDeleting"
        @click="isDeleteAlertOpen = true"
      >
        Hapus
      </Button>
      <Button
        type="button"
        variant="outline"
        :disabled="isSaving || isDeleting"
        @click="onCancel"
      >
        Batal
      </Button>
      <Button
        type="submit"
        form="calendar-form"
        :disabled="isSaving || isDeleting"
      >
        <Loader2
          v-if="isSaving"
          class="size-4 animate-spin"
        />
        <Save
          v-else
          class="size-4"
        />
        Simpan
      </Button>
    </template>
    <template #dialogs>
      <ConfirmDialog
        v-model:open="isDeleteAlertOpen"
        title="Apakah Anda yakin?"
        description="Tindakan ini tidak dapat dibatalkan. Agenda kalender ini akan dihapus secara permanen."
        :confirm-label="isDeleting ? 'Menghapus...' : 'Hapus'"
        :busy="isDeleting"
        destructive
        @confirm="confirmDelete"
      />
    </template>
  </PageCard>
</template>
