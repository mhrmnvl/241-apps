<script setup lang="ts">
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  confirmedDelete,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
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

const loadError = computed(
  () => detail.loadError.value ?? metadataState.errorMessage.value,
)

const isFormDisabled = computed(
  () =>
    updateMutation.isPending.value || Boolean(metadataState.errorMessage.value),
)

function reload() {
  if (detail.loadError.value) void detail.refetch()
  if (metadataState.errorMessage.value) void metadataState.refetch()
}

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
      unitId: payload.unitId,
      data: payload.data,
    })
    isUnitEditOpen.value = false
  } catch {
    return
  }
}

function handleDeleteUnit(payload: {
  unit: InventoryAssetUnit
  callbacks: DeleteActionCallbacks
}) {
  return confirmedDelete(() => removeUnitMutation.mutateAsync(payload.unit.id))(
    payload.callbacks,
  )
}

useBreadcrumbs(() => {
  const name = detail.asset.value?.name
  if (!name) return null
  const trail = route.meta.breadcrumbs ?? []
  return [...trail.slice(0, -1), { title: name }]
})
</script>

<template>
  <PageCard
    title="Ubah Detail Aset"
    back-label="Kembali ke daftar aset"
    @back="handleCancel"
  >
    <ServiceUnavailable
      v-if="loadError"
      subject="Data aset"
      :message="loadError"
      :retry="reload"
      :is-retrying="detail.isFetching.value || metadataState.isFetching.value"
    />

    <div
      v-if="detail.isPending.value"
      class="space-y-4"
    >
      <Skeleton
        v-for="i in 4"
        :key="i"
        class="h-9 w-full"
      />
    </div>

    <template v-else-if="detail.asset.value">
      <AssetForm
        id="asset-form"
        :asset="detail.asset.value"
        :metadata="metadataState.metadata.value"
        :disabled="isFormDisabled"
        @update="handleUpdate"
      />

      <AssetUnitsCard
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
    </template>

    <template
      v-if="detail.asset.value"
      #footer
    >
      <Button
        type="button"
        variant="outline"
        :disabled="updateMutation.isPending.value"
        @click="handleCancel"
      >
        Batal
      </Button>
      <Button
        type="submit"
        form="asset-form"
        :disabled="isFormDisabled"
      >
        {{ updateMutation.isPending.value ? 'Menyimpan...' : 'Simpan' }}
      </Button>
    </template>

    <template #dialogs>
      <UnitEditDialog
        v-model:open="isUnitEditOpen"
        :unit="editingUnit"
        :metadata="metadataState.metadata.value"
        :is-saving="updateUnitMutation.isPending.value"
        :metadata-error="metadataState.errorMessage.value"
        @save="void handleSaveUnit($event)"
      />
    </template>
  </PageCard>
</template>
