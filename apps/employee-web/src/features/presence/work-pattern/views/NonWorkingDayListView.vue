<script setup lang="ts">
import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { Plus } from '@lucide/vue'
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
import AddHolidayDialog from '../components/AddHolidayDialog.vue'
import { createNonWorkingDayColumns } from '../components/nonWorkingDayColumns'
import {
  useNonWorkingDays,
  useWorkPatternMutations,
} from '../composables/useWorkPatterns'
import type { Holiday, StaffHoliday } from '../types'

const { can } = useRoleGuard()
const currentYear = currentYearWib()
const YEAR_OPTIONS = yearOptions(currentYear)

const year = ref(currentYear)
const addDialogOpen = ref(false)
const deleteDialogOpen = ref(false)
const deletingDay = ref<Holiday | null>(null)

const daysQuery = useNonWorkingDays(year)
const { addHolidayMutation, deleteHolidayMutation } = useWorkPatternMutations()

const days = computed(() => daysQuery.data.value ?? [])
const selectedYear = computed({
  get: () => String(year.value),
  set: (val: string) => {
    year.value = Number(val)
  },
})

function requestDelete(day: Holiday) {
  deletingDay.value = day
  deleteDialogOpen.value = true
}

async function addHoliday(day: StaffHoliday) {
  try {
    const result = await addHolidayMutation.mutateAsync(day)
    if (result.imported === 0) {
      toast.error('Tanggal itu sudah tercatat sebagai hari libur.')
      return
    }
    toast.success('Hari libur pegawai ditambahkan.')
    addDialogOpen.value = false
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menambahkan hari libur.')
  }
}

async function confirmDelete() {
  if (!deletingDay.value?.id) return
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
        @click="addDialogOpen = true"
      >
        <Plus class="h-4 w-4" /> Tambah Libur Pegawai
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
      <AddHolidayDialog
        v-if="can('non-working-days.create')"
        v-model:open="addDialogOpen"
        :is-saving="addHolidayMutation.isPending.value"
        @submit="void addHoliday($event)"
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
