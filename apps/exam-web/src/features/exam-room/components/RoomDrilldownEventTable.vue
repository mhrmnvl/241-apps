<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  EVENT_STATUSES,
  eventStatusLabel,
  type ExamEvent,
} from '@/features/exam-event/types'
import { AcademicPeriodFilter } from '@/features/lookup/semester'
import { DRILL_ALL } from '../composables/roomDrilldownHelpers'
import RoomDrilldownEventFilters from './RoomDrilldownEventFilters.vue'
import { buildRoomEventColumns } from './roomEventColumns'

defineProps<{
  events: ExamEvent[]
  loading: boolean
  page: number
  pageSize: number
  search: string
  semesterId: string
  eventStatusFilter: typeof DRILL_ALL | ExamEvent['status']
}>()

const emit = defineEmits<{
  openEvent: [event: ExamEvent]
  'update:page': [value: number]
  'update:pageSize': [value: number]
  'update:search': [value: string]
  'update:semesterId': [value: string]
  'update:eventStatusFilter': [value: typeof DRILL_ALL | ExamEvent['status']]
}>()

const filterId = useId()
const filterOpen = ref(false)
const columns = computed(() =>
  buildRoomEventColumns({ onOpen: (event) => emit('openEvent', event) }),
)

function changePageSize(size: number) {
  emit('update:pageSize', size)
  emit('update:page', 1)
}
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="events"
    :page="page"
    :page-size="pageSize"
    :hide-pagination="events.length <= 50"
    :is-loading="loading"
    item-label="periode"
    @row-click="emit('openEvent', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="changePageSize"
  >
    <template #filters>
      <AcademicPeriodFilter
        :model-value="semesterId"
        @update:model-value="emit('update:semesterId', $event)"
      />
      <FloatingLabelField
        label="Status"
        :for="`${filterId}-event-status`"
        class="w-fit min-w-28"
        floating
      >
        <Select
          :model-value="eventStatusFilter"
          @update:model-value="
            emit(
              'update:eventStatusFilter',
              $event as typeof DRILL_ALL | ExamEvent['status'],
            )
          "
        >
          <SelectTrigger
            :id="`${filterId}-event-status`"
            class="w-full"
          >
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem :value="DRILL_ALL">Semua</SelectItem>
            <SelectItem
              v-for="item in EVENT_STATUSES"
              :key="item"
              :value="item"
            >
              {{ eventStatusLabel(item) }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>
    </template>
    <template #header-right>
      <SearchInput
        :model-value="search"
        class="sm:w-48"
        label="Cari periode"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>
    <template #mobile-toolbar>
      <SearchInput
        :model-value="search"
        label="Cari periode"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>
    <template #mobile-filter>
      <Button
        variant="outline"
        class="relative shrink-0"
        @click="filterOpen = true"
      >
        <Filter class="size-4" />
        Filter
        <span
          v-if="eventStatusFilter !== DRILL_ALL"
          class="absolute -top-1.5 -right-1.5 flex size-5 items-center justify-center rounded-full bg-primary text-xs text-primary-foreground"
        >
          1
        </span>
      </Button>
    </template>
    <template #mobile-chips>
      <div
        v-if="eventStatusFilter !== DRILL_ALL"
        class="flex flex-wrap gap-2 text-control"
      >
        <Button
          variant="outline"
          @click="emit('update:eventStatusFilter', DRILL_ALL)"
        >
          Hapus filter status: {{ eventStatusLabel(eventStatusFilter) }}
        </Button>
      </div>
    </template>
    <template #empty>
      <DataTableEmpty message="Belum ada periode ujian." />
    </template>
  </DataTable>

  <RoomDrilldownEventFilters
    v-model:open="filterOpen"
    :semester-id="semesterId"
    :event-status-filter="eventStatusFilter"
    @update:semester-id="emit('update:semesterId', $event)"
    @update:event-status-filter="emit('update:eventStatusFilter', $event)"
  />
</template>
