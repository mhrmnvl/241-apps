<script setup lang="ts">
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, nextTick, ref } from 'vue'
import { Plus, Printer } from '@lucide/vue'
import { DataTable } from '@mts241alikhlash/ui'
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
import type { InventoryMetadata } from '../../reference-data/types'
import {
  DEFAULT_PAPER_ID,
  PAPER_SIZES,
  labelSheetLayout,
} from '../logic/labelSheetLayout'
import type { InventoryAsset, InventoryAssetUnit, LabelUnit } from '../types'
import { createUnitColumns } from './unitColumns'
import UnitLabelSheet from './UnitLabelSheet.vue'

const props = defineProps<{
  asset: InventoryAsset
  metadata: InventoryMetadata
  isSaving: boolean
  canCreate: boolean
  canUpdate: boolean
  canDelete: boolean
  disableAdd?: boolean
}>()

const emit = defineEmits<{
  addUnit: []
  editUnit: [unit: InventoryAssetUnit]
  deleteUnit: [
    payload: { unit: InventoryAssetUnit; callbacks: DeleteActionCallbacks },
  ]
}>()

const paperSize = ref(DEFAULT_PAPER_ID)
const selectedUnits = ref<InventoryAssetUnit[]>([])
const printUnits = ref<LabelUnit[]>([])
const labelSheetRef = ref<{ print: () => Promise<void> } | null>(null)

const sheetPlan = computed(() => labelSheetLayout(paperSize.value))

async function printLabels(units: InventoryAssetUnit[]) {
  if (units.length === 0) return
  printUnits.value = units.map((unit) => ({
    id: unit.id,
    unitNumber: unit.unitNumber,
    assetName: props.asset.name,
  }))
  await nextTick()
  await labelSheetRef.value?.print()
}

const unitColumns = computed(() =>
  createUnitColumns({
    statuses: props.metadata.statuses,
    isSaving: props.isSaving,
    canUpdate: props.canUpdate,
    canDelete: props.canDelete && props.asset.units.length > 1,
    onPrint: (unit) => {
      void printLabels([unit])
    },
    onEdit: (unit) => {
      emit('editUnit', unit)
    },
    onDelete: (unit, callbacks) => {
      emit('deleteUnit', { unit, callbacks })
    },
  }),
)
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <div>
        <CardTitle size="md">Unit ({{ asset.units.length }})</CardTitle>
        <p class="mt-1 text-sm text-muted-foreground">
          Tiap unit punya nomornya sendiri untuk ditempel & dipinjam.
        </p>
      </div>
      <div class="flex flex-wrap items-center gap-2">
        <span class="mr-1 text-xs text-muted-foreground">
          {{ sheetPlan.labelsPerPage }} label/halaman
        </span>
        <Select
          :model-value="paperSize"
          @update:model-value="paperSize = String($event ?? DEFAULT_PAPER_ID)"
        >
          <SelectTrigger class="w-[190px]">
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
          v-if="selectedUnits.length > 0"
          variant="outline"
          @click="void printLabels(selectedUnits)"
        >
          <Printer class="size-4" />
          Cetak Terpilih ({{ selectedUnits.length }})
        </Button>
        <Button
          variant="outline"
          :disabled="asset.units.length === 0"
          @click="void printLabels(asset.units)"
        >
          <Printer class="size-4" />
          Cetak Semua
        </Button>
        <Button
          v-if="canCreate"
          variant="outline"
          :disabled="isSaving || disableAdd"
          @click="emit('addUnit')"
        >
          <Plus class="size-4" />
          Tambah Unit
        </Button>
      </div>
    </CardHeader>
    <CardContent variant="standard">
      <DataTable
        :columns="unitColumns"
        :data="asset.units"
        :is-loading="false"
        item-label="unit"
        @selection-change="selectedUnits = $event"
      />
    </CardContent>
  </Card>

  <UnitLabelSheet
    ref="labelSheetRef"
    :units="printUnits"
    :paper-size="paperSize"
  />
</template>
