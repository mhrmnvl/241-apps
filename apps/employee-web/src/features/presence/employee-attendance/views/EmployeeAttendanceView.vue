<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { AlertTriangle, Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty, DatePicker } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { notifyEmployeeError } from '@/shared/api/errorMessage'
import { createAttendanceColumns } from '../components/attendanceColumns'
import CorrectionDialog from '../components/CorrectionDialog.vue'
import ManualEntryDialog from '../components/ManualEntryDialog.vue'
import {
  useAttendanceMutations,
  useDailyAttendance,
} from '../composables/useEmployeeAttendance'
import { hasAttendanceAnomaly } from '../schemas/attendanceSchemas'
import type {
  CreateDailyPresenceInput,
  DailyPresenceItem,
  UpdateDailyPresenceInput,
} from '../types'

const { can } = useRoleGuard()
const selectedDate = ref(todayWib())
const correctionOpen = ref(false)
const manualOpen = ref(false)
const selected = ref<DailyPresenceItem | null>(null)

const dayQuery = useDailyAttendance(selectedDate)
const { createManualMutation, correctMutation } = useAttendanceMutations()

const days = computed(() => dayQuery.data.value ?? [])
const anomalies = computed(() => days.value.filter(hasAttendanceAnomaly))

function openCorrection(day: DailyPresenceItem) {
  selected.value = day
  correctionOpen.value = true
}

async function handleCreateManual(payload: CreateDailyPresenceInput) {
  try {
    await createManualMutation.mutateAsync(payload)
    toast.success('Kehadiran manual berhasil dicatat.')
    manualOpen.value = false
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal mencatat kehadiran manual.')
  }
}

async function handleCorrect(payload: {
  id: string
  body: UpdateDailyPresenceInput
}) {
  try {
    await correctMutation.mutateAsync(payload)
    toast.success('Koreksi kehadiran berhasil disimpan.')
    correctionOpen.value = false
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menyimpan koreksi kehadiran.')
  }
}

const tableColumns = computed(() =>
  createAttendanceColumns(can('presence-records.update'), openCorrection),
)
</script>

<template>
  <div class="px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Kehadiran Pegawai</CardTitle>
        <Button
          v-if="can('presence-records.create')"
          @click="manualOpen = true"
        >
          <Plus class="h-4 w-4" />
          Catat Manual
        </Button>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-6"
      >
        <div class="flex flex-wrap items-center gap-3">
          <DatePicker
            v-model="selectedDate"
            class="w-[180px]"
          />
        </div>

        <div
          v-if="anomalies.length > 0"
          class="flex items-start gap-2 rounded-md border border-warning/30 bg-warning/10 p-3 text-sm text-warning"
        >
          <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
          <p>
            {{ anomalies.length }} catatan perlu diperiksa, ada yang tidak tap
            pulang, atau tap pulang tanpa tap masuk.
          </p>
        </div>

        <DataTable
          :columns="tableColumns"
          :data="days"
          :is-loading="dayQuery.isPending.value"
          item-label="kehadiran pegawai"
        >
          <template #empty>
            <DataTableEmpty
              message="Belum ada data kehadiran pada tanggal ini."
            />
          </template>
        </DataTable>

        <CorrectionDialog
          v-if="can('presence-records.update')"
          v-model:open="correctionOpen"
          :record="selected"
          :is-saving="correctMutation.isPending.value"
          @submit="void handleCorrect($event)"
        />

        <ManualEntryDialog
          v-if="can('presence-records.create')"
          v-model:open="manualOpen"
          :default-date="selectedDate"
          :is-saving="createManualMutation.isPending.value"
          @submit="void handleCreateManual($event)"
        />
      </CardContent>
    </Card>
  </div>
</template>
