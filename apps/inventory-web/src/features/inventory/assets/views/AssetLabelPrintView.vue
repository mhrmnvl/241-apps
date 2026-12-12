<script setup lang="ts">
import { computed, nextTick, ref } from 'vue'
import { Printer } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { clampPageLimit } from '@/shared/format'
import { useInventoryMetadata } from '../../reference-data/composables/useInventoryMetadata'
import { createAssetColumns } from '../components/assetColumns'
import UnitLabelSheet from '../components/UnitLabelSheet.vue'
import { useAssetLabelPrint } from '../composables/useAssetLabelPrint'
import {
  DEFAULT_PAPER_ID,
  PAPER_SIZES,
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
  loadError,
  refetch,
  selection,
  selectedUnits,
} = useAssetLabelPrint()

const paperSize = ref(DEFAULT_PAPER_ID)
const labelSheetRef = ref<{ print: () => Promise<void> } | null>(null)

const sheetPlan = computed(() => labelSheetLayout(paperSize.value))
const selectedUnitCount = computed(() => selectedUnits.value.length)

const tableColumns = computed(() =>
  createAssetColumns({
    rowOffset: (page.value - 1) * clampPageLimit(pageSize.value),
    statuses: metadata.value.statuses,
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
  if (selectedUnitCount.value === 0) return
  await nextTick()
  await labelSheetRef.value?.print()
}
</script>

<template>
  <div class="space-y-6 px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <div>
          <CardTitle size="lg">Cetak Label Aset</CardTitle>
          <p class="mt-1 text-sm text-muted-foreground">
            Pilih satu atau beberapa aset untuk mencetak label seluruh unitnya
            sekaligus.
          </p>
          <p
            v-if="selectedUnitCount > 0"
            class="mt-1.5 text-xs text-muted-foreground"
          >
            {{ sheetPlan.paper.label.split(' (')[0] }} –
            <strong class="text-foreground">
              {{ sheetPlan.labelsPerPage }} label/halaman
            </strong>
            ({{ sheetPlan.columns }} × {{ sheetPlan.rowsPerPage }}), butuh
            {{ Math.ceil(selectedUnitCount / sheetPlan.labelsPerPage) }} halaman
          </p>
        </div>

        <div
          v-if="selection.selectedCount.value > 0"
          class="flex w-full flex-col gap-2 sm:w-auto sm:flex-row"
        >
          <Select
            :model-value="paperSize"
            @update:model-value="paperSize = String($event ?? DEFAULT_PAPER_ID)"
          >
            <SelectTrigger class="w-full sm:w-[190px]">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="paper in PAPER_SIZES"
                :key="paper.id"
                :value="paper.id"
              >
                {{ paper.label }}
              </SelectItem>
            </SelectContent>
          </Select>
          <Button
            :disabled="selectedUnitCount === 0"
            @click="void printSelectedLabels()"
          >
            <Printer class="size-4" />
            Cetak Label ({{ selectedUnitCount }} unit)
          </Button>
          <Button
            variant="outline"
            @click="selection.clear()"
          >
            Reset Pilihan
          </Button>
        </div>
      </CardHeader>

      <CardContent variant="standard">
        <div class="space-y-4">
          <div class="flex flex-col gap-3 lg:flex-row lg:items-center">
            <Select
              v-if="can('inventory-reference-data.read')"
              :model-value="categoryId"
              @update:model-value="
                categoryId = typeof $event === 'string' ? $event : 'all'
              "
            >
              <SelectTrigger class="w-full lg:w-[220px]">
                <SelectValue placeholder="Pilih kategori" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="all">Semua Kategori</SelectItem>
                <SelectItem
                  v-for="cat in metadata.categories"
                  :key="cat.id"
                  :value="cat.id"
                >
                  {{ cat.name }}
                </SelectItem>
              </SelectContent>
            </Select>

            <SearchInput
              :model-value="keyword"
              label="Cari aset"
              class="lg:ml-auto"
              @update:model-value="keyword = $event ?? ''"
            />
          </div>

          <Alert
            v-if="loadError"
            variant="destructive"
          >
            <AlertTitle>Gagal Memuat Daftar Aset</AlertTitle>
            <AlertDescription class="flex items-center justify-between gap-4">
              <span>{{ loadError }}</span>
              <Button
                type="button"
                variant="outline"
                size="sm"
                @click="void refetch()"
              >
                Coba Lagi
              </Button>
            </AlertDescription>
          </Alert>

          <DataTable
            :columns="tableColumns"
            :data="assets"
            :total-items="totalItems"
            :page="page"
            :page-size="clampPageLimit(pageSize)"
            :is-loading="isPending"
            item-label="aset"
            @update:page="page = $event"
            @update:page-size="pageSize = clampPageLimit($event)"
          />
        </div>
      </CardContent>
    </Card>

    <UnitLabelSheet
      ref="labelSheetRef"
      :units="selectedUnits"
      :paper-size="paperSize"
    />
  </div>
</template>
