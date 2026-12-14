<script setup lang="ts">
import { computed } from 'vue'
import { Clock, FileText, UserCheck, UserX } from '@lucide/vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { MyDashboardAttendance } from '../types'

const props = defineProps<{
  attendance: MyDashboardAttendance
  loading?: boolean
}>()

const attendanceItems = computed(() => {
  const recap = props.attendance
  return [
    {
      key: 'present',
      label: 'Hadir',
      value: recap.present,
      icon: UserCheck,
      iconColor: 'text-success',
      bgColor: 'bg-success/10',
      valueColor: 'text-success',
    },
    {
      key: 'absent',
      label: 'Alpha',
      value: recap.absent,
      icon: UserX,
      iconColor: 'text-destructive',
      bgColor: 'bg-destructive/10',
      valueColor: 'text-destructive',
    },
    {
      key: 'late',
      label: 'Terlambat',
      value: recap.late,
      icon: Clock,
      iconColor: 'text-warning',
      bgColor: 'bg-warning/10',
      valueColor: 'text-warning',
    },
    {
      key: 'excused',
      label: 'Izin',
      value: recap.excused,
      icon: FileText,
      iconColor: 'text-info',
      bgColor: 'bg-info/10',
      valueColor: 'text-info',
    },
    {
      key: 'sick',
      label: 'Sakit',
      value: recap.sick,
      icon: FileText,
      iconColor: 'text-muted-foreground',
      bgColor: 'bg-muted/30',
      valueColor: 'text-muted-foreground',
    },
  ]
})

const totalAttendance = computed(() =>
  attendanceItems.value.reduce((sum, item) => sum + item.value, 0),
)
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <div class="flex items-center gap-2">
        <UserCheck class="size-4 text-muted-foreground" />
        <CardTitle size="md">Rekap Kehadiran</CardTitle>
      </div>
    </CardHeader>
    <CardContent variant="standard">
      <div
        v-if="loading"
        class="grid grid-cols-2 gap-3 sm:grid-cols-5"
      >
        <Skeleton
          v-for="i in 5"
          :key="i"
          class="h-16 w-full rounded-lg"
        />
      </div>
      <p
        v-else-if="totalAttendance === 0"
        class="py-6 text-center text-control text-muted-foreground"
      >
        Belum ada catatan kehadiran semester ini.
      </p>
      <div
        v-else
        class="grid grid-cols-2 gap-3 sm:grid-cols-5"
      >
        <div
          v-for="item in attendanceItems"
          :key="item.key"
          class="flex flex-col items-center rounded-lg border px-3 py-3"
          :class="item.bgColor"
        >
          <component
            :is="item.icon"
            class="mb-1 size-4"
            :class="item.iconColor"
          />
          <p
            class="text-xl font-semibold"
            :class="item.valueColor"
          >
            {{ item.value }}
          </p>
          <p class="text-xs font-medium text-muted-foreground">
            {{ item.label }}
          </p>
        </div>
      </div>
    </CardContent>
  </Card>
</template>
