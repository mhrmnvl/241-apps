<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import FinanceFilterDialog from '../../shared/components/FinanceFilterDialog.vue'
import type { FeeTypeItem, StudentFeeConcessionItem } from '../../shared/types'
import type { PayerLookupDisplay } from '../composables/useFeeConfigs'
import { createConcessionColumns } from './concessionColumns'
import ConcessionsFilterFields from './ConcessionsFilterFields.vue'

const props = defineProps<{
  concessions: StudentFeeConcessionItem[]
  feeTypes: FeeTypeItem[]
  payersByUserId: ReadonlyMap<string, PayerLookupDisplay>
  isLoading: boolean
  isError: boolean
  canManage: boolean
}>()

const emit = defineEmits<{
  edit: [row: StudentFeeConcessionItem]
  toggleStatus: [row: StudentFeeConcessionItem]
  retry: []
}>()

const feeTypeFilter = ref('ALL')
const statusFilter = ref<'ALL' | 'ACTIVE' | 'INACTIVE'>('ALL')
const search = ref('')
const filterOpen = ref(false)

const feeTypesById = computed(
  () => new Map(props.feeTypes.map((ft) => [ft.id, ft])),
)

const filteredConcessions = computed(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  return props.concessions.filter((item) => {
    if (
      feeTypeFilter.value !== 'ALL' &&
      item.feeTypeId !== feeTypeFilter.value
    ) {
      return false
    }
    if (statusFilter.value === 'ACTIVE' && !item.isActive) return false
    if (statusFilter.value === 'INACTIVE' && item.isActive) return false
    if (!keyword) return true
    const payer = props.payersByUserId.get(item.userId)
    const feeType = feeTypesById.value.get(item.feeTypeId)
    return (
      (payer?.name.toLocaleLowerCase('id').includes(keyword) ?? false) ||
      (payer?.code.toLocaleLowerCase('id').includes(keyword) ?? false) ||
      (feeType?.name.toLocaleLowerCase('id').includes(keyword) ?? false) ||
      item.reason.toLocaleLowerCase('id').includes(keyword)
    )
  })
})

const activeFiltersCount = computed(() => {
  let count = 0
  if (feeTypeFilter.value !== 'ALL') count += 1
  if (statusFilter.value !== 'ALL') count += 1
  return count
})

function resetFilters() {
  feeTypeFilter.value = 'ALL'
  statusFilter.value = 'ALL'
  search.value = ''
}

const columns = computed(() =>
  createConcessionColumns({
    payersByUserId: props.payersByUserId,
    feeTypesById: feeTypesById.value,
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
      <AlertTitle>Gagal memuat daftar keringanan</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Terjadi gangguan saat mengambil data keringanan santri.</span>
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
      :data="filteredConcessions"
      :is-loading="isLoading"
      item-label="keringanan santri"
    >
      <template #filters>
        <ConcessionsFilterFields
          v-model:fee-type-filter="feeTypeFilter"
          v-model:status-filter="statusFilter"
          :fee-types="feeTypes"
          inline
        />
      </template>

      <template #header-right>
        <SearchInput
          v-model="search"
          class="sm:w-44"
          label="Cari santri atau alasan"
        />
      </template>

      <template #mobile-filter>
        <Button
          type="button"
          variant="outline"
          class="relative shrink-0"
          data-testid="concessions-mobile-filter"
          @click="filterOpen = true"
        >
          <Filter aria-hidden="true" />
          Filter
          <span
            v-if="activeFiltersCount"
            class="absolute -top-1.5 -right-1.5 flex size-4 items-center justify-center rounded-full bg-primary text-xs text-primary-foreground"
          >
            {{ activeFiltersCount }}
          </span>
        </Button>
      </template>

      <template #mobile-toolbar>
        <SearchInput
          v-model="search"
          class="w-full"
          label="Cari santri atau alasan"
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
              ? 'Tidak ada keringanan yang cocok dengan filter.'
              : 'Belum ada keringanan santri yang terdaftar.'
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

    <FinanceFilterDialog
      v-model:open="filterOpen"
      title="Filter Keringanan Santri"
      description="Saring daftar keringanan berdasarkan jenis biaya dan status aktif."
      @reset="resetFilters"
    >
      <ConcessionsFilterFields
        v-model:fee-type-filter="feeTypeFilter"
        v-model:status-filter="statusFilter"
        :fee-types="feeTypes"
      />
    </FinanceFilterDialog>
  </div>
</template>
