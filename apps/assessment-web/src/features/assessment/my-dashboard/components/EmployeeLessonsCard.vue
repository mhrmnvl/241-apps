<script setup lang="ts">
import { computed } from 'vue'
import { Clock } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { MyDashboardLesson } from '../types'
import { createTodayLessonColumns } from './todayLessonColumns'

const props = defineProps<{
  lessons: MyDashboardLesson[]
  isWeeklyHoliday: boolean
  loading?: boolean
  todayDate?: string
}>()

const columns = computed(() => createTodayLessonColumns(props.todayDate))
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <div class="flex items-center gap-2">
        <Clock class="size-4 text-muted-foreground" />
        <CardTitle size="md">Jadwal Hari Ini</CardTitle>
      </div>
    </CardHeader>
    <CardContent variant="standard">
      <DataTable
        mobile="cards"
        :columns="columns"
        :data="lessons"
        :is-loading="loading"
        item-label="jadwal"
        hide-per-page
        hide-pagination
      >
        <template #empty>
          <DataTableEmpty
            :message="
              isWeeklyHoliday
                ? 'Hari ini libur mingguan.'
                : 'Tidak ada jadwal hari ini.'
            "
          />
        </template>
      </DataTable>
    </CardContent>
  </Card>
</template>
