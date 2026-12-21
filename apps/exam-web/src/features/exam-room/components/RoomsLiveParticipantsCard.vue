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
import { LIVE_ALL, type LiveFilterField } from '../composables/useRoomsLive'
import type { RoomMonitorParticipant } from '../types'

defineProps<{
  columns: DataTableColumnDef<RoomMonitorParticipant>[]
  participants: RoomMonitorParticipant[]
  totalItems: number
  page: number
  pageSize: number
  loading: boolean
  search: string
  filterFields: LiveFilterField[]
  activeFilters: number
}>()

const emit = defineEmits<{
  'update:page': [value: number]
  'update:pageSize': [value: number]
  'update:search': [value: string]
  openFilter: []
}>()

const filterId = useId()

function changePageSize(size: number) {
  emit('update:pageSize', size)
  emit('update:page', 1)
}
</script>

<template>
  <Card
    gap="none"
    class="shrink-0"
  >
    <CardHeader standard>
      <CardTitle size="md">Peserta Semua Ruang</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <DataTable
        mobile="cards"
        :columns="columns"
        :data="participants"
        :page="page"
        :page-size="pageSize"
        :total-items="totalItems"
        :hide-pagination="totalItems <= 50"
        :is-loading="loading"
        item-label="peserta"
        @update:page="emit('update:page', $event)"
        @update:page-size="changePageSize"
      >
        <template #filters>
          <FloatingLabelField
            v-for="field in filterFields"
            :key="field.key"
            :label="field.label"
            :for="`${filterId}-${field.key}`"
            class="w-fit min-w-28"
            floating
          >
            <Select
              :model-value="field.value"
              @update:model-value="(value) => field.set(String(value))"
            >
              <SelectTrigger
                :id="`${filterId}-${field.key}`"
                class="w-full"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem :value="LIVE_ALL">{{ field.allLabel }}</SelectItem>
                <SelectItem
                  v-for="option in field.options"
                  :key="option.value"
                  :value="option.value"
                >
                  {{ option.label }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingLabelField>
        </template>
        <template #header-right>
          <SearchInput
            :model-value="search"
            class="sm:w-48"
            label="Cari nama, NIS atau nomor"
            @update:model-value="emit('update:search', $event ?? '')"
          />
        </template>
        <template #mobile-toolbar>
          <SearchInput
            :model-value="search"
            label="Cari nama, NIS atau nomor"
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
              v-if="activeFilters > 0"
              class="absolute -top-1.5 -right-1.5 flex size-5 items-center justify-center rounded-full bg-primary text-xs text-primary-foreground"
            >
              {{ activeFilters }}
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
