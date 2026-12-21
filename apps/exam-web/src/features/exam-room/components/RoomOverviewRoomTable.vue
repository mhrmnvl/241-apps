<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  buildRoomOverviewColumns,
  type RoomOverviewRow,
  type RoomSlotPhase,
} from './roomOverviewColumns'

defineProps<{
  rooms: RoomOverviewRow[]
  loading: boolean
  page: number
  pageSize: number
  search: string
  statusFilter: 'ALL' | RoomSlotPhase
}>()

const emit = defineEmits<{
  openRoom: [room: RoomOverviewRow]
  'update:page': [value: number]
  'update:pageSize': [value: number]
  'update:search': [value: string]
  'update:statusFilter': [value: 'ALL' | RoomSlotPhase]
}>()

const filterId = useId()
const filterOpen = ref(false)
const columns = computed(() =>
  buildRoomOverviewColumns({ onOpen: (room) => emit('openRoom', room) }),
)

const slotStatusLabel = (value: RoomSlotPhase): string => {
  if (value === 'ACTIVE') return 'Berlangsung'
  if (value === 'FINISHED') return 'Selesai'
  return 'Menunggu'
}

function changePageSize(size: number) {
  emit('update:pageSize', size)
  emit('update:page', 1)
}
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="rooms"
    :page="page"
    :page-size="pageSize"
    :hide-pagination="rooms.length <= 50"
    :is-loading="loading"
    item-label="ruangan"
    @row-click="emit('openRoom', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="changePageSize"
  >
    <template #filters>
      <FloatingLabelField
        label="Status"
        :for="`${filterId}-status`"
        class="w-fit min-w-28"
        floating
      >
        <Select
          :model-value="statusFilter"
          @update:model-value="
            emit('update:statusFilter', $event as 'ALL' | RoomSlotPhase)
          "
        >
          <SelectTrigger
            :id="`${filterId}-status`"
            class="w-full"
          >
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="ALL">Semua</SelectItem>
            <SelectItem value="ACTIVE">Berlangsung</SelectItem>
            <SelectItem value="WAITING">Menunggu</SelectItem>
            <SelectItem value="FINISHED">Selesai</SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>
    </template>
    <template #header-right>
      <SearchInput
        :model-value="search"
        class="sm:w-48"
        label="Cari ruangan"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>
    <template #mobile-toolbar>
      <SearchInput
        :model-value="search"
        label="Cari ruangan"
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
          v-if="statusFilter !== 'ALL'"
          class="absolute -top-1.5 -right-1.5 flex size-5 items-center justify-center rounded-full bg-primary text-xs text-primary-foreground"
        >
          1
        </span>
      </Button>
    </template>
    <template #mobile-chips>
      <div
        v-if="statusFilter !== 'ALL'"
        class="flex flex-wrap gap-2 text-control"
      >
        <Button
          variant="outline"
          @click="emit('update:statusFilter', 'ALL')"
        >
          Hapus filter status: {{ slotStatusLabel(statusFilter) }}
        </Button>
      </div>
    </template>
    <template #empty>
      <DataTableEmpty
        :message="
          statusFilter !== 'ALL' || search
            ? 'Tidak ada ruangan yang cocok dengan filter.'
            : 'Belum ada ruangan aktif untuk mapel ini.'
        "
      />
    </template>
  </DataTable>

  <Dialog v-model:open="filterOpen">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter Ruang Ujian</DialogTitle>
        <DialogDescription>Filter ruangan berdasarkan status</DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <FloatingLabelField
          label="Status"
          :for="`${filterId}-m-status`"
          floating
        >
          <Select
            :model-value="statusFilter"
            @update:model-value="
              emit('update:statusFilter', $event as 'ALL' | RoomSlotPhase)
            "
          >
            <SelectTrigger
              :id="`${filterId}-m-status`"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="ALL">Semua</SelectItem>
              <SelectItem value="ACTIVE">Berlangsung</SelectItem>
              <SelectItem value="WAITING">Menunggu</SelectItem>
              <SelectItem value="FINISHED">Selesai</SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="statusFilter === 'ALL'"
          @click="emit('update:statusFilter', 'ALL')"
        >
          Atur Ulang
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
