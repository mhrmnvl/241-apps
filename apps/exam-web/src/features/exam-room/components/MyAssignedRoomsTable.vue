<script setup lang="ts">
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch } from 'vue'
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import MyAssignedRoomsFilterDialog from './MyAssignedRoomsFilterDialog.vue'
import MyAssignedRoomsFilterFields from './MyAssignedRoomsFilterFields.vue'
import {
  buildMyAssignedRoomColumns,
  pickDefaultAssignedDay,
  type MyAssignedRoomRow,
} from './myAssignedRoomColumns'
import type { RoomSlotPhase } from './roomOverviewColumns'

const props = defineProps<{
  rows: MyAssignedRoomRow[]
  loading: boolean
}>()

const emit = defineEmits<{
  openRoom: [row: MyAssignedRoomRow]
}>()

const search = ref('')
const dayFilter = ref('ALL')
const roomFilter = ref('ALL')
const statusFilter = ref<'ALL' | RoomSlotPhase>('ALL')
const dayInitialized = ref(false)
const page = ref(1)
const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
const filterOpen = ref(false)

const dayOptions = computed(() => {
  const map = new Map<string, string>()
  for (const row of props.rows) {
    if (row.dayKey && row.dayLabel && !map.has(row.dayKey)) {
      map.set(row.dayKey, row.dayLabel)
    }
  }
  return [...map.entries()]
    .sort(([a], [b]) => b.localeCompare(a))
    .map(([key, label]) => ({ key, label }))
})

const roomOptions = computed(() => {
  const map = new Map<string, { id: string; code: string; name: string }>()
  for (const row of props.rows) {
    if (!map.has(row.roomId)) {
      map.set(row.roomId, { id: row.roomId, code: row.code, name: row.name })
    }
  }
  return [...map.values()].sort(
    (a, b) =>
      a.code.localeCompare(b.code, 'id', { numeric: true }) ||
      a.name.localeCompare(b.name, 'id', { numeric: true }),
  )
})

watch(
  () => props.rows,
  (list) => {
    if (dayInitialized.value || list.length === 0) return
    dayInitialized.value = true
    dayFilter.value = pickDefaultAssignedDay(list)
  },
  { immediate: true },
)

const columns = computed(() =>
  buildMyAssignedRoomColumns((row) => emit('openRoom', row)),
)

const filtered = computed(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  return props.rows.filter((row) => {
    if (dayFilter.value !== 'ALL' && row.dayKey !== dayFilter.value) {
      return false
    }
    if (roomFilter.value !== 'ALL' && row.roomId !== roomFilter.value) {
      return false
    }
    if (statusFilter.value !== 'ALL' && row.phase !== statusFilter.value) {
      return false
    }
    if (!keyword) return true
    return [row.name, row.subject].some((value) =>
      value.toLocaleLowerCase('id').includes(keyword),
    )
  })
})

const activeFiltersCount = computed(
  () =>
    (dayFilter.value !== 'ALL' ? 1 : 0) +
    (roomFilter.value !== 'ALL' ? 1 : 0) +
    (statusFilter.value !== 'ALL' ? 1 : 0),
)
const hasActiveFilter = computed(
  () => activeFiltersCount.value > 0 || search.value.trim() !== '',
)
function resetFilters() {
  dayFilter.value = 'ALL'
  roomFilter.value = 'ALL'
  statusFilter.value = 'ALL'
}

watch([search, dayFilter, roomFilter, statusFilter], () => {
  page.value = 1
})

function changePageSize(size: number) {
  pageSize.value = size
  page.value = 1
}
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="filtered"
    :page="page"
    :page-size="pageSize"
    :is-loading="loading"
    item-label="ruangan"
    @row-click="emit('openRoom', $event)"
    @update:page="page = $event"
    @update:page-size="changePageSize"
  >
    <template #filters>
      <MyAssignedRoomsFilterFields
        v-model:day-filter="dayFilter"
        v-model:room-filter="roomFilter"
        v-model:status-filter="statusFilter"
        :day-options="dayOptions"
        :room-options="roomOptions"
      />
    </template>
    <template #header-right>
      <SearchInput
        v-model="search"
        class="sm:w-48"
        label="Cari ruangan atau mapel"
      />
    </template>
    <template #mobile-toolbar>
      <SearchInput
        v-model="search"
        label="Cari ruangan atau mapel"
        class="w-full"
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
          v-if="activeFiltersCount"
          class="absolute -top-1.5 -right-1.5 flex size-5 items-center justify-center rounded-full bg-primary text-xs text-primary-foreground"
        >
          {{ activeFiltersCount }}
        </span>
      </Button>
    </template>
    <template #empty>
      <DataTableEmpty
        :message="
          hasActiveFilter
            ? 'Tidak ada ruang tugas yang cocok dengan filter.'
            : 'Belum ada ruang ujian yang ditugaskan kepada Anda.'
        "
      />
    </template>
  </DataTable>
  <MyAssignedRoomsFilterDialog
    v-if="filterOpen"
    v-model:day-filter="dayFilter"
    v-model:room-filter="roomFilter"
    v-model:status-filter="statusFilter"
    :open="true"
    :day-options="dayOptions"
    :room-options="roomOptions"
    :active-filters-count="activeFiltersCount"
    @update:open="(value: boolean) => !value && (filterOpen = false)"
    @reset="resetFilters"
  />
</template>
