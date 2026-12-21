<script setup lang="ts">
import { Plus } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { LiveNote, LiveRoom } from '../composables/useAllRoomsMonitor'
import type { LiveFilterField } from '../composables/useRoomsLive'
import type { MonitorAbilities, RoomMonitorParticipant } from '../types'
import RoomActionQueue from './RoomActionQueue.vue'
import RoomsLiveParticipantsCard from './RoomsLiveParticipantsCard.vue'
import RoomsLiveRoomCard from './RoomsLiveRoomCard.vue'
import RoomsLiveStatsRow from './RoomsLiveStatsRow.vue'

defineProps<{
  error: string | null
  loading: boolean
  totals: {
    registered: number
    notStarted: number
    inProgress: number
    finished: number
  }
  attentionTotal: number
  sortedRooms: LiveRoom[]
  nowMs: number
  attentionByRoom: Map<string, number>
  allParticipants: RoomMonitorParticipant[]
  abilities: MonitorAbilities
  roomNameOf: (row: RoomMonitorParticipant) => string
  noteColumns: DataTableColumnDef<LiveNote>[]
  notes: LiveNote[]
  participantColumns: DataTableColumnDef<RoomMonitorParticipant>[]
  paginatedParticipants: RoomMonitorParticipant[]
  filteredParticipantsCount: number
  participantPage: number
  participantPageSize: number
  search: string
  filterFields: LiveFilterField[]
  activeFilters: number
}>()

const emit = defineEmits<{
  openRoom: [roomId: string]
  copyToken: [code: string]
  reopen: [row: RoomMonitorParticipant]
  release: [row: RoomMonitorParticipant]
  timeline: [row: RoomMonitorParticipant]
  addNote: []
  openFilter: []
  'update:participantPage': [value: number]
  'update:participantPageSize': [value: number]
  'update:search': [value: string]
}>()
</script>

<template>
  <CardContent
    variant="standard"
    class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
  >
    <p
      v-if="error !== null"
      role="alert"
      class="text-control text-destructive"
    >
      {{ error }}
    </p>

    <RoomsLiveStatsRow
      :totals="totals"
      :attention-total="attentionTotal"
    />

    <p
      v-if="loading && sortedRooms.length === 0"
      class="text-control text-muted-foreground"
    >
      Memuat ruangan…
    </p>

    <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
      <RoomsLiveRoomCard
        v-for="roomLive in sortedRooms"
        :key="roomLive.room.id"
        :live="roomLive"
        :now-ms="nowMs"
        :attention-count="attentionByRoom.get(roomLive.room.id) ?? 0"
        @open="emit('openRoom', $event)"
        @copy-token="emit('copyToken', $event)"
      />
    </div>

    <RoomActionQueue
      class="shrink-0"
      title="Perlu Tindakan Semua Ruang"
      :participants="allParticipants"
      :can-recover="abilities.recover"
      :room-of="roomNameOf"
      @reopen="emit('reopen', $event)"
      @release="emit('release', $event)"
      @timeline="emit('timeline', $event)"
    />

    <Card
      gap="none"
      class="shrink-0"
    >
      <CardHeader standard>
        <CardTitle size="md">Catatan Semua Ruang</CardTitle>
        <Button
          v-if="abilities.supervise || abilities.recover"
          @click="emit('addNote')"
        >
          <Plus class="size-4" />
          Tambah
        </Button>
      </CardHeader>
      <CardContent variant="standard">
        <DataTable
          mobile="cards"
          hide-pagination
          hide-per-page
          :columns="noteColumns"
          :data="notes"
          :page-size="1000"
          :total-items="notes.length"
          item-label="catatan"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada catatan." />
          </template>
        </DataTable>
      </CardContent>
    </Card>

    <RoomsLiveParticipantsCard
      :page="participantPage"
      :page-size="participantPageSize"
      :search="search"
      :columns="participantColumns"
      :participants="paginatedParticipants"
      :total-items="filteredParticipantsCount"
      :loading="loading && allParticipants.length === 0"
      :filter-fields="filterFields"
      :active-filters="activeFilters"
      @update:page="emit('update:participantPage', $event)"
      @update:page-size="emit('update:participantPageSize', $event)"
      @update:search="emit('update:search', $event)"
      @open-filter="emit('openFilter')"
    />
  </CardContent>
</template>
