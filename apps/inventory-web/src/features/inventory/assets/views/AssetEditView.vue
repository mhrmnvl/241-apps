<script setup lang="ts">
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { toast } from 'vue-sonner'
import { useInventoryMetadata } from '../../reference-data/composables/useInventoryMetadata'
import AssetForm from '../components/AssetForm.vue'
import AssetUnitsCard from '../components/AssetUnitsCard.vue'
import UnitEditDialog from '../components/UnitEditDialog.vue'
import {
  useAssetDetail,
  useAssetMutations,
} from '../composables/useAssetDetail'
import { resolveNewUnitDefaults } from '../logic/unitHelpers'
import type {
  InventoryAssetUnit,
  UpdateAssetInput,
  UpdateUnitInput,
} from '../types'

const router = useRouter()
const route = useRoute()
const { can } = useRoleGuard()
const assetId = computed(() => String(route.params.id ?? ''))

const metadataState = useInventoryMetadata({ requireRead: true })
const detail = useAssetDetail(assetId)
const {
  updateMutation,
  addUnitMutation,
  updateUnitMutation,
  removeUnitMutation,
} = useAssetMutations()

const isUnitEditOpen = ref(false)
const editingUnit = ref<InventoryAssetUnit | null>(null)

const isUnitBusy = computed(
  () =>
    addUnitMutation.isPending.value ||
    updateUnitMutation.isPending.value ||
    removeUnitMutation.isPending.value,
)

async function handleUpdate(payload: UpdateAssetInput) {
  try {
    await updateMutation.mutateAsync({ id: assetId.value, data: payload })
    void router.push({ name: 'inventory-assets' })
  } catch {
    return
  }
}

function handleCancel() {
  void router.push({ name: 'inventory-assets' })
}

async function handleAddUnit() {
  const defaults = resolveNewUnitDefaults(
    detail.asset.value,
    metadataState.metadata.value.statuses,
  )
  if (!defaults) {
    toast.error(
      'Tidak ada unit acuan atau status tersedia untuk menambah unit baru.',
    )
    return
  }
  try {
    await addUnitMutation.mutateAsync({
      assetId: assetId.value,
      data: { quantity: 1, ...defaults },
    })
  } catch {
    return
  }
}

function openEditUnit(unit: InventoryAssetUnit) {
  editingUnit.value = unit
  isUnitEditOpen.value = true
}

async function handleSaveUnit(payload: {
  unitId: string
  data: UpdateUnitInput
}) {
  try {
    await updateUnitMutation.mutateAsync({
      assetId: assetId.value,
      unitId: payload.unitId,
      data: payload.data,
    })
    isUnitEditOpen.value = false
  } catch {
    return
  }
}

async function handleDeleteUnit(payload: {
  unit: InventoryAssetUnit
  callbacks: DeleteActionCallbacks
}) {
  payload.callbacks.setLoading(true)
  try {
    await removeUnitMutation.mutateAsync({
      assetId: assetId.value,
      unitId: payload.unit.id,
    })
    payload.callbacks.closeAlert()
  } catch {
    return
  } finally {
    payload.callbacks.setLoading(false)
  }
}

useBreadcrumbs(() => {
  const name = detail.asset.value?.name
  if (!name) return null
  const trail = route.meta.breadcrumbs ?? []
  return [...trail.slice(0, -1), { title: name }]
})
</script>

<template>
  <div class="w-full space-y-6 p-4 sm:p-6">
    <Card gap="none">
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke daftar aset"
            @click="handleCancel"
          />
          <div>
            <CardTitle size="lg">Ubah Detail Aset</CardTitle>
            <p class="mt-1 text-sm text-muted-foreground">
              Sesuaikan informasi detail aset logistik sekolah di bawah ini.
            </p>
          </div>
        </div>
      </CardHeader>
      <CardContent variant="standard">
        <div class="space-y-4">
          <Alert
            v-if="detail.loadError.value || metadataState.errorMessage.value"
            variant="destructive"
            role="alert"
          >
            <AlertTitle>Gagal Memuat Data Formulir</AlertTitle>
            <AlertDescription>
              {{ detail.loadError.value ?? metadataState.errorMessage.value }}
            </AlertDescription>
          </Alert>

          <div
            v-if="detail.isPending.value"
            class="flex items-center justify-center py-12"
          >
            <span class="text-muted-foreground">Memuat data aset...</span>
          </div>

          <AssetForm
            v-else-if="detail.asset.value"
            :asset="detail.asset.value"
            :metadata="metadataState.metadata.value"
            :is-saving="updateMutation.isPending.value"
            :disabled="Boolean(metadataState.errorMessage.value)"
            @update="handleUpdate"
            @cancel="handleCancel"
          />
        </div>
      </CardContent>
    </Card>

    <AssetUnitsCard
      v-if="detail.asset.value"
      :asset="detail.asset.value"
      :metadata="metadataState.metadata.value"
      :is-saving="isUnitBusy"
      :can-create="can('inventory-assets.create')"
      :can-update="can('inventory-assets.update')"
      :can-delete="can('inventory-assets.delete')"
      :disable-add="Boolean(metadataState.errorMessage.value)"
      @add-unit="void handleAddUnit()"
      @edit-unit="openEditUnit"
      @delete-unit="void handleDeleteUnit($event)"
    />

    <UnitEditDialog
      v-model:open="isUnitEditOpen"
      :unit="editingUnit"
      :metadata="metadataState.metadata.value"
      :is-saving="updateUnitMutation.isPending.value"
      :metadata-error="metadataState.errorMessage.value"
      @save="void handleSaveUnit($event)"
    />
  </div>
</template>
