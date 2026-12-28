<script setup lang="ts" generic="T extends object">
import {
  DataTable,
  DataTableEmpty,
  FilterButton,
  SearchInput,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import type { ReportEventOption } from '../composables/useRoomReportList'
import RoomReportEventFilter from './RoomReportEventFilter.vue'

defineProps<{
  columns: DataTableColumnDef<T>[]
  data: T[]
  itemLabel: string
  events: ReportEventOption[]
  eventId: string
  activeEventName: string
  search: string
  page: number
  pageSize: number
  loading: boolean
}>()

const emit = defineEmits<{
  rowClick: [row: T]
  changeEvent: [value: AcceptableValue]
  openFilter: []
  'update:search': [value: string]
  'update:page': [value: number]
  'update:pageSize': [value: number]
}>()

function changePageSize(size: number) {
  emit('update:pageSize', size)
  emit('update:page', 1)
}
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="data"
    :page="page"
    :page-size="pageSize"
    :is-loading="loading"
    :item-label="itemLabel"
    @row-click="emit('rowClick', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="changePageSize"
  >
    <template #filters>
      <RoomReportEventFilter
        :events="events"
        :event-id="eventId"
        @change-event="emit('changeEvent', $event)"
      />
    </template>
    <template #search>
      <SearchInput
        :model-value="search"
        label="Cari ruangan atau mapel"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>
    <template #mobile-filter>
      <FilterButton @click="emit('openFilter')" />
    </template>
    <template #mobile-chips>
      <div
        v-if="activeEventName"
        class="flex flex-wrap gap-2 text-control"
      >
        <Button
          variant="outline"
          class="max-w-full"
          :title="`Hapus filter periode: ${activeEventName}`"
          @click="emit('changeEvent', '')"
        >
          <span class="truncate">Hapus filter periode</span>
        </Button>
      </div>
    </template>
    <template #empty>
      <DataTableEmpty
        :message="
          search
            ? 'Tidak ada berita acara yang cocok dengan pencarian.'
            : 'Belum ada jadwal pengawasan pada periode ini.'
        "
      />
    </template>
  </DataTable>
</template>
