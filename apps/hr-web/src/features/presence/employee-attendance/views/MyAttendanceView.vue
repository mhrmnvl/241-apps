<script setup lang="ts">
import { computed } from 'vue'
import { CheckCircle2, Clock, Timer, XCircle } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { myAttendanceColumns } from '../components/myAttendanceColumns'
import { useMyAttendance } from '../composables/useEmployeeAttendance'

const mineQuery = useMyAttendance()
const days = computed(() => mineQuery.data.value?.days ?? [])

const totals = computed(() => ({
  present: days.value.filter(
    (d) => d.status === 'PRESENT' || d.status === 'LATE',
  ).length,
  late: days.value.filter((d) => d.status === 'LATE').length,
  absent: days.value.filter((d) => d.status === 'ABSENT').length,
  lateMinutes: days.value.reduce((sum, d) => sum + d.lateMinutes, 0),
}))
</script>

<template>
  <div class="px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Kehadiran Saya</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-6"
      >
        <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
          <div class="rounded-xl border bg-card p-4 shadow-sm">
            <div
              class="flex items-center justify-between text-xs font-medium text-muted-foreground"
            >
              <span>Hadir</span>
              <CheckCircle2 class="h-4 w-4 text-success" />
            </div>
            <p
              class="mt-2 text-2xl font-semibold tracking-tight text-foreground"
            >
              {{ totals.present }}
            </p>
          </div>

          <div class="rounded-xl border bg-card p-4 shadow-sm">
            <div
              class="flex items-center justify-between text-xs font-medium text-muted-foreground"
            >
              <span>Terlambat</span>
              <Clock class="h-4 w-4 text-warning" />
            </div>
            <p
              class="mt-2 text-2xl font-semibold tracking-tight text-foreground"
            >
              {{ totals.late }}
            </p>
          </div>

          <div class="rounded-xl border bg-card p-4 shadow-sm">
            <div
              class="flex items-center justify-between text-xs font-medium text-muted-foreground"
            >
              <span>Alpa</span>
              <XCircle class="h-4 w-4 text-destructive" />
            </div>
            <p
              class="mt-2 text-2xl font-semibold tracking-tight text-foreground"
            >
              {{ totals.absent }}
            </p>
          </div>

          <div class="rounded-xl border bg-card p-4 shadow-sm">
            <div
              class="flex items-center justify-between text-xs font-medium text-muted-foreground"
            >
              <span>Total Menit Terlambat</span>
              <Timer class="h-4 w-4 text-warning" />
            </div>
            <p
              class="mt-2 text-2xl font-semibold tracking-tight text-foreground"
            >
              {{ totals.lateMinutes }}
            </p>
          </div>
        </div>

        <DataTable
          :columns="myAttendanceColumns"
          :data="days"
          :is-loading="mineQuery.isPending.value"
          item-label="catatan kehadiran saya"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada catatan kehadiran bulan ini." />
          </template>
        </DataTable>
      </CardContent>
    </Card>
  </div>
</template>
