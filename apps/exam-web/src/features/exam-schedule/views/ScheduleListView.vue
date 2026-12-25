<script setup lang="ts">
import { Plus } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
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
  <PageCard
    :title="levelTitle"
    :back-label="
      level !== 'period' && (level === 'schedule' || hasPeriods)
        ? backLabel
        : undefined
    "
    @back="goBack"
  >
    <template #actions>
      <Button
        v-if="canCreate"
        class="shrink-0"
        @click="openCreate"
      >
        <Plus class="size-4" />
        Tambah
      </Button>
    </template>

    <ServiceUnavailable
      v-if="listError"
      :message="listError"
      :retry="() => void refresh()"
    />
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

    <template #dialogs>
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
    </template>
  </PageCard>
</template>
