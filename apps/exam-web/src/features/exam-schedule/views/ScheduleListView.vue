<script setup lang="ts">
import { Plus } from '@lucide/vue'
import { BackButton, DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import ScheduleListDialogs from '../components/ScheduleListDialogs.vue'
import { useScheduleListView } from '../composables/useScheduleListView'

const {
  category,
  subjectName,
  loading,
  listError,
  filtersPending,
  refresh,
  periodId,
  dayId,
  hasPeriods,
  level,
  levelTitle,
  backLabel,
  canCreate,
  go,
  goBack,
  openCreate,
  formOpen,
  editing,
  cancelTarget,
  accessTarget,
  makeupTarget,
  participantsTarget,
  cancelling,
  confirmCancel,
  periodRows,
  dayRows,
  scheduleRows,
  periodColumns,
  dayColumns,
  visibleScheduleColumns,
  canOpenSchedule,
  openSchedule,
} = useScheduleListView()
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            v-if="level !== 'period' && (level === 'schedule' || hasPeriods)"
            :label="backLabel"
            @click="goBack"
          />
          <CardTitle size="lg">{{ levelTitle }}</CardTitle>
        </div>
        <Button
          v-if="canCreate"
          class="shrink-0"
          @click="openCreate"
        >
          <Plus class="size-4" />
          Tambah
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <div
          v-if="listError"
          class="space-y-3 rounded-md border p-4"
          role="alert"
        >
          <p class="text-control">
            {{ listError }}
          </p>
          <Button
            variant="outline"
            @click="refresh()"
          >
            Coba lagi
          </Button>
        </div>
        <DataTable
          v-else-if="level === 'period'"
          mobile="cards"
          :columns="periodColumns"
          :data="filtersPending ? [] : periodRows"
          hide-pagination
          :is-loading="loading || filtersPending"
          item-label="periode"
          :row-clickable="() => true"
          @row-click="(row) => go(row.id)"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada jadwal ujian." />
          </template>
        </DataTable>
        <DataTable
          v-else-if="level === 'day'"
          mobile="cards"
          :columns="dayColumns"
          :data="filtersPending ? [] : dayRows"
          hide-pagination
          :is-loading="loading || filtersPending"
          item-label="hari"
          :row-clickable="() => true"
          @row-click="(row) => go(hasPeriods ? periodId : null, row.id)"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada jadwal ujian." />
          </template>
        </DataTable>
        <DataTable
          v-else
          mobile="cards"
          :columns="visibleScheduleColumns"
          :data="filtersPending ? [] : scheduleRows"
          hide-pagination
          :is-loading="loading || filtersPending"
          item-label="jadwal"
          :row-clickable="canOpenSchedule"
          @row-click="openSchedule"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada jadwal ujian." />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <ScheduleListDialogs
      v-model:form-open="formOpen"
      v-model:access-target="accessTarget"
      v-model:makeup-target="makeupTarget"
      v-model:participants-target="participantsTarget"
      v-model:cancel-target="cancelTarget"
      :editing="editing"
      :category="category"
      :has-periods="hasPeriods"
      :period-id="periodId"
      :day-id="dayId"
      :level="level"
      :cancelling="cancelling"
      :subject-name="subjectName"
      @refresh="refresh()"
      @confirm-cancel="confirmCancel"
    />
  </div>
</template>
