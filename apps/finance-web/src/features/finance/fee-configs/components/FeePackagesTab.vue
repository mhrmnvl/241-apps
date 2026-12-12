<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { FeePackageItem } from '../../shared/types'
import { createFeePackageColumns } from './feePackageColumns'

const props = defineProps<{
  feePackages: FeePackageItem[]
  isLoading: boolean
  isError: boolean
  canManage: boolean
}>()

const emit = defineEmits<{
  edit: [row: FeePackageItem]
  toggleStatus: [row: FeePackageItem]
  retry: []
}>()

const statusFilter = ref<'ALL' | 'ACTIVE' | 'INACTIVE'>('ALL')
const search = ref('')
const statusId = useId()
const mobileStatusId = useId()

const activeFiltersCount = computed(() =>
  statusFilter.value !== 'ALL' ? 1 : 0,
)

function resetFilters() {
  statusFilter.value = 'ALL'
  search.value = ''
}

const filteredPackages = computed(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  return props.feePackages.filter((pkg) => {
    if (statusFilter.value === 'ACTIVE' && !pkg.isActive) return false
    if (statusFilter.value === 'INACTIVE' && pkg.isActive) return false
    if (!keyword) return true
    return (
      pkg.code.toLocaleLowerCase('id').includes(keyword) ||
      pkg.name.toLocaleLowerCase('id').includes(keyword)
    )
  })
})

const columns = computed(() =>
  createFeePackageColumns({
    canManage: props.canManage,
    onEdit: (row) => emit('edit', row),
    onToggleStatus: (row) => emit('toggleStatus', row),
  }),
)
</script>

<template>
  <div class="space-y-4">
    <Alert
      v-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat paket biaya PPDB</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Terjadi gangguan saat mengambil daftar paket biaya.</span>
        <Button
          type="button"
          variant="outline"
          @click="emit('retry')"
        >
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="filteredPackages"
      :is-loading="isLoading"
      item-label="paket biaya"
    >
      <template #filters>
        <FloatingLabelField
          label="Status"
          :for="statusId"
          class="w-fit min-w-32"
          floating
        >
          <Select v-model="statusFilter">
            <SelectTrigger
              :id="statusId"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="ALL">Semua</SelectItem>
              <SelectItem value="ACTIVE">Aktif</SelectItem>
              <SelectItem value="INACTIVE">Nonaktif</SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </template>

      <template #header-right>
        <SearchInput
          v-model="search"
          class="sm:w-44"
          label="Cari kode atau nama paket"
        />
      </template>

      <template #mobile-filter>
        <FloatingLabelField
          label="Status"
          :for="mobileStatusId"
          class="w-fit min-w-32"
          data-testid="fee-packages-mobile-filter"
          floating
        >
          <Select v-model="statusFilter">
            <SelectTrigger
              :id="mobileStatusId"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="ALL">Semua</SelectItem>
              <SelectItem value="ACTIVE">Aktif</SelectItem>
              <SelectItem value="INACTIVE">Nonaktif</SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </template>

      <template #mobile-toolbar>
        <SearchInput
          v-model="search"
          class="w-full"
          label="Cari kode atau nama paket"
        />
      </template>

      <template #mobile-chips>
        <div
          v-if="activeFiltersCount"
          class="flex flex-wrap gap-2"
        >
          <Button
            type="button"
            variant="outline"
            @click="resetFilters"
          >
            Atur Ulang Filter ({{ activeFiltersCount }})
          </Button>
        </div>
      </template>

      <template #empty>
        <DataTableEmpty
          :message="
            activeFiltersCount || search
              ? 'Tidak ada paket biaya PPDB yang sesuai dengan filter.'
              : 'Belum ada paket biaya PPDB yang terdaftar atau cocok dengan pencarian.'
          "
        >
          <Button
            v-if="activeFiltersCount || search"
            type="button"
            variant="outline"
            @click="resetFilters"
          >
            Atur Ulang Filter
          </Button>
        </DataTableEmpty>
      </template>
    </DataTable>
  </div>
</template>
