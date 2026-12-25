<script setup lang="ts">
import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ConfirmDialog, DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { notifyEmployeeError } from '@/shared/api/errorMessage'
import AddHolidayDialog from '../components/AddHolidayDialog.vue'
import { createNonWorkingDayColumns } from '../components/nonWorkingDayColumns'
import {
  useNonWorkingDays,
  useWorkPatternMutations,
} from '../composables/useWorkPatterns'
import type { Holiday, StaffHoliday } from '../types'

const { can } = useRoleGuard()
const currentYear = currentYearWib()
const YEAR_OPTIONS = Array.from({ length: 5 }, (_, i) => currentYear - 2 + i)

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
  <div class="px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Hari Libur</CardTitle>
        <Button
          v-if="can('non-working-days.create')"
          @click="addDialogOpen = true"
        >
          <Plus class="h-4 w-4" />
          Tambah Libur Pegawai
        </Button>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-6"
      >
        <div class="flex flex-wrap items-center gap-3">
          <Select v-model="selectedYear">
            <SelectTrigger class="w-[120px]">
              <SelectValue placeholder="Tahun" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="y in YEAR_OPTIONS"
                :key="y"
                :value="String(y)"
              >
                {{ y }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>

        <DataTable
          :columns="tableColumns"
          :data="days"
          :is-loading="daysQuery.isPending.value"
          item-label="hari libur"
        >
          <template #empty>
            <DataTableEmpty
              message="Belum ada hari libur terdaftar pada tahun ini."
            />
          </template>
        </DataTable>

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
      </CardContent>
    </Card>
  </div>
</template>
