<script setup lang="ts">
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { CalendarSync } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  ConfirmDialog,
  DataTable,
  DataTableEmpty,
  PageCard,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { notifyEmployeeError } from '@/shared/api/errorMessage'
import { yearOptions } from '@/shared/period'
import { createNonWorkingDayColumns } from '../components/nonWorkingDayColumns'
import SyncHolidayDialog from '../components/SyncHolidayDialog.vue'
import {
  useNonWorkingDays,
  useWorkPatternMutations,
} from '../composables/useWorkPatterns'
import type { BulkNonWorkingDayItem, NonWorkingDay } from '../types'

const { can } = useRoleGuard()
const currentYear = new Date().getFullYear()
const YEAR_OPTIONS = yearOptions(currentYear)

const year = ref(currentYear)
const syncDialogOpen = ref(false)
const deleteDialogOpen = ref(false)
const deletingDay = ref<NonWorkingDay | null>(null)

const daysQuery = useNonWorkingDays(year)
const { bulkImportHolidaysMutation, deleteHolidayMutation } =
  useWorkPatternMutations()

const days = computed(() => daysQuery.data.value ?? [])
const selectedYear = computed({
  get: () => String(year.value),
  set: (val: string) => {
    year.value = Number(val)
  },
})

function requestDelete(day: NonWorkingDay) {
  deletingDay.value = day
  deleteDialogOpen.value = true
}

async function handleImport(entries: BulkNonWorkingDayItem[]) {
  try {
    const result = await bulkImportHolidaysMutation.mutateAsync(entries)
    toast.success(
      `Berhasil mengimpor ${result.imported} hari libur (${result.skipped} dilewati).`,
    )
    syncDialogOpen.value = false
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal mengimpor hari libur.')
  }
}

async function confirmDelete() {
  if (!deletingDay.value) return
  try {
    await deleteHolidayMutation.mutateAsync(deletingDay.value.id)
    toast.success('Hari libur dihapus.')
    deleteDialogOpen.value = false
    deletingDay.value = null
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menghapus hari libur.')
  }
}

const tableColumns = computed(() =>
  createNonWorkingDayColumns(can('non-working-days.delete'), requestDelete),
)
</script>

<template>
  <PageCard title="Hari Libur">
    <template #actions>
      <Button
        v-if="can('non-working-days.create')"
        @click="syncDialogOpen = true"
      >
        <CalendarSync class="h-4 w-4" />
        Sinkronisasi dari Kalender
      </Button>
    </template>

    <ServiceUnavailable
      v-if="daysQuery.isError.value"
      subject="Daftar hari libur"
      message="Terjadi gangguan saat mengambil daftar hari libur."
      :retry="() => void daysQuery.refetch()"
      :is-retrying="daysQuery.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="days"
      :is-loading="daysQuery.isPending.value"
      item-label="hari libur"
    >
      <template #filters>
        <SelectFilter
          v-model="selectedYear"
          label="Tahun"
          :options="YEAR_OPTIONS"
        />
      </template>
      <template #empty>
        <DataTableEmpty
          message="Belum ada hari libur terdaftar pada tahun ini."
        />
      </template>
    </DataTable>

    <template #dialogs>
      <SyncHolidayDialog
        v-if="can('non-working-days.create')"
        v-model:open="syncDialogOpen"
        :year="year"
        :is-importing="bulkImportHolidaysMutation.isPending.value"
        @import="void handleImport($event)"
      />
      <ConfirmDialog
        v-model:open="deleteDialogOpen"
        title="Hapus Hari Libur?"
        :description="`Hapus hari libur “${deletingDay?.name ?? ''}” (${deletingDay?.date ?? ''})?`"
        confirm-label="Hapus"
        :busy="deleteHolidayMutation.isPending.value"
        destructive
        @confirm="void confirmDelete()"
      />
    </template>
  </PageCard>
</template>
