<script setup lang="ts">
import { computed, nextTick, ref } from 'vue'
import { Printer } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { useInventoryMetadata } from '../../reference-data/composables/useInventoryMetadata'
import { createAssetColumns } from '../components/assetColumns'
import UnitLabelSheet from '../components/UnitLabelSheet.vue'
import { useAssetLabelPrint } from '../composables/useAssetLabelPrint'
import {
  DEFAULT_PAPER_ID,
  PAPER_OPTIONS,
  labelSheetLayout,
} from '../logic/labelSheetLayout'

const { can } = useRoleGuard()
const { metadata } = useInventoryMetadata()
const {
  page,
  pageSize,
  keyword,
  categoryId,
  assets,
  totalItems,
  isPending,
  isFetching,
  loadError,
  refetch,
  selection,
  selectedUnitCount,
  labelUnits,
  loadLabelsMutation,
} = useAssetLabelPrint()

const paperSize = ref(DEFAULT_PAPER_ID)
const labelSheetRef = ref<{ print: () => Promise<void> } | null>(null)

const sheetPlan = computed(() => labelSheetLayout(paperSize.value))

const categoryOptions = computed(() => [
  { value: 'all', label: 'Semua Kategori' },
  ...metadata.value.categories.map(({ id, name }) => ({
    value: id,
    label: name,
  })),
])

const tableColumns = computed(() =>
  createAssetColumns({
    rowOffset: (page.value - 1) * pageSize.value,
    showActions: false,
    selection: {
      rows: () => assets.value,
      isSelected: selection.isSelected,
      toggleOne: selection.toggleOne,
      toggleAllVisible: (checked) => selection.toggleAll(assets.value, checked),
      ariaLabelAll: 'Pilih semua aset di halaman ini',
      ariaLabelRow: 'Pilih aset',
    },
  }),
)

async function printSelectedLabels() {
  try {
    await loadLabelsMutation.mutateAsync()
  } catch {
    return
  }
  await nextTick()
  await labelSheetRef.value?.print()
}
</script>

<template>
  <PageCard title="Cetak Label">
    <template
      v-if="selection.selectedCount.value > 0"
      #actions
    >
      <div class="flex flex-wrap items-center gap-2">
        <SelectFilter
          v-model="paperSize"
          label="Ukuran kertas"
          :options="PAPER_OPTIONS"
        />
        <Button
          variant="outline"
          @click="selection.clear()"
        >
          Reset Pilihan
        </Button>
        <Button
          :disabled="
            selectedUnitCount === 0 || loadLabelsMutation.isPending.value
          "
          @click="void printSelectedLabels()"
        >
          <Printer class="size-4" />
          Cetak Label ({{ selectedUnitCount }} unit)
        </Button>
      </div>
    </template>

    <p class="text-sm text-muted-foreground">
      <template v-if="selectedUnitCount > 0">
        {{ sheetPlan.paper.label.split(' (')[0] }}:
        {{ sheetPlan.labelsPerPage }} label per halaman ({{
          sheetPlan.columns
        }}
        × {{ sheetPlan.rowsPerPage }}), butuh
        {{ Math.ceil(selectedUnitCount / sheetPlan.labelsPerPage) }} halaman.
      </template>
      <template v-else>
        Pilih satu atau beberapa aset untuk mencetak label seluruh unitnya
        sekaligus.
      </template>
    </p>

    <ServiceUnavailable
      v-if="loadError"
      subject="Daftar aset"
      :message="loadError"
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="assets"
      :total-items="totalItems"
      :page="page"
      :page-size="pageSize"
      :is-loading="isPending"
      item-label="aset"
      @update:page="page = $event"
      @update:page-size="pageSize = $event"
    >
      <template
        v-if="can('inventory-reference-data.read')"
        #filters
      >
        <SelectFilter
          v-model="categoryId"
          label="Kategori"
          :options="categoryOptions"
        />
      </template>
      <template #header-right>
        <SearchInput
          v-model="keyword"
          label="Cari aset"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada aset yang sesuai." />
      </template>
    </DataTable>

    <template #dialogs>
      <UnitLabelSheet
        ref="labelSheetRef"
        :units="labelUnits"
        :paper-size="paperSize"
      />
    </template>
  </PageCard>
</template>
