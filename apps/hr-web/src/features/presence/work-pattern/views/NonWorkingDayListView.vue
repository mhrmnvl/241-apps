<script setup lang="ts">
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { CalendarSync } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button, buttonVariants } from '@mts241alikhlash/ui/button'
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
import { notifyHrError } from '@/shared/api/errorMessage'
import { createNonWorkingDayColumns } from '../components/nonWorkingDayColumns'
import SyncHolidayDialog from '../components/SyncHolidayDialog.vue'
import {
  useNonWorkingDays,
  useWorkPatternMutations,
} from '../composables/useWorkPatterns'
import type { BulkNonWorkingDayItem, NonWorkingDay } from '../types'

const { can } = useRoleGuard()
const currentYear = new Date().getFullYear()
const YEAR_OPTIONS = Array.from({ length: 5 }, (_, i) => currentYear - 2 + i)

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
    notifyHrError(error, 'Gagal mengimpor hari libur.')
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
    notifyHrError(error, 'Gagal menghapus hari libur.')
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
          @click="syncDialogOpen = true"
        >
          <CalendarSync class="h-4 w-4" />
          Sinkronisasi dari Kalender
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

        <SyncHolidayDialog
          v-if="can('non-working-days.create')"
          v-model:open="syncDialogOpen"
          :year="year"
          :is-importing="bulkImportHolidaysMutation.isPending.value"
          @import="void handleImport($event)"
        />

        <AlertDialog v-model:open="deleteDialogOpen">
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Hapus Hari Libur?</AlertDialogTitle>
              <AlertDialogDescription>
                Hapus hari libur "<span class="font-medium text-foreground">{{
                  deletingDay?.name
                }}</span
                >" ({{ deletingDay?.date }})?
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Batal</AlertDialogCancel>
              <AlertDialogAction
                :class="buttonVariants({ variant: 'destructive' })"
                @click="void confirmDelete()"
              >
                Hapus
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      </CardContent>
    </Card>
  </div>
</template>
