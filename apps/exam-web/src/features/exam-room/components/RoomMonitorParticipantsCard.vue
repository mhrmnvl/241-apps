<script setup lang="ts">
import { useId } from 'vue'
import { Filter } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  SearchInput,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { MONITOR_ALL } from '../composables/useRoomMonitorDetail'
import {
  MONITOR_STATUSES,
  monitorStatusLabel,
  type MonitorStatus,
  type RoomMonitorParticipant,
} from '../types'

defineProps<{
  columns: DataTableColumnDef<RoomMonitorParticipant>[]
  participants: RoomMonitorParticipant[]
  totalItems: number
  loading: boolean
  noSlotAssigned: boolean
  status: MonitorStatus
  search: string
}>()

const emit = defineEmits<{
  'update:status': [value: MonitorStatus]
  'update:search': [value: string]
  openFilter: []
}>()

const statusFieldId = useId()
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Daftar Peserta</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <p
        v-if="noSlotAssigned"
        class="mb-4 text-control text-muted-foreground"
      >
        Anda tidak bertugas pada jam ini.
      </p>
      <DataTable
        mobile="cards"
        :columns="columns"
        :data="participants"
        :page-size="MONITOR_ALL"
        :total-items="totalItems"
        hide-pagination
        hide-per-page
        :is-loading="loading && participants.length === 0"
        item-label="peserta"
      >
        <template #filters>
          <FloatingLabelField
            label="Status"
            :for="statusFieldId"
            class="w-fit min-w-28"
            floating
          >
            <Select
              :model-value="status"
              @update:model-value="
                emit('update:status', $event as MonitorStatus)
              "
            >
              <SelectTrigger
                :id="statusFieldId"
                class="w-full"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem
                  v-for="option in MONITOR_STATUSES"
                  :key="option"
                  :value="option"
                >
                  {{ monitorStatusLabel(option) }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingLabelField>
        </template>
        <template #header-right>
          <SearchInput
            :model-value="search"
            class="sm:w-48"
            label="Cari nama atau NIS"
            @update:model-value="emit('update:search', $event ?? '')"
          />
        </template>
        <template #mobile-toolbar>
          <SearchInput
            :model-value="search"
            label="Cari nama atau NIS"
            class="w-full"
            @update:model-value="emit('update:search', $event ?? '')"
          />
        </template>
        <template #mobile-filter>
          <Button
            variant="outline"
            class="relative shrink-0"
            @click="emit('openFilter')"
          >
            <Filter class="size-4" />
            Filter
            <span
              v-if="status !== 'ALL'"
              class="absolute -top-1.5 -right-1.5 flex size-5 items-center justify-center rounded-full bg-primary text-xs text-primary-foreground"
            >
              1
            </span>
          </Button>
        </template>
        <template #empty>
          <DataTableEmpty
            message="Tidak ada peserta yang cocok dengan filter."
          />
        </template>
      </DataTable>
    </CardContent>
  </Card>
</template>
