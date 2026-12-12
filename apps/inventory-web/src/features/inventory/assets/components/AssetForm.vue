<script setup lang="ts">
import { computed, watch } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import { useForm } from '@mts241alikhlash/ui/form'
import type { InventoryMetadata } from '../../reference-data/types'
import {
  ASSET_NONE_FUNDING_VALUE,
  buildAssetCreatePayload,
  buildAssetUpdatePayload,
  createAssetSchema,
  updateAssetSchema,
} from '../schemas/assetSchemas'
import type {
  CreateAssetInput,
  InventoryAsset,
  UpdateAssetInput,
} from '../types'
import AssetFormInfoSection from './AssetFormInfoSection.vue'
import AssetFormPurchaseSection from './AssetFormPurchaseSection.vue'

const props = defineProps<{
  asset?: InventoryAsset | null
  metadata: InventoryMetadata
  isSaving: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  create: [payload: CreateAssetInput]
  update: [payload: UpdateAssetInput]
  cancel: []
}>()

const isEdit = computed(() => Boolean(props.asset))
const formDisabled = computed(() => props.isSaving || props.disabled === true)

function buildInitialValues(asset?: InventoryAsset | null) {
  if (asset) {
    return {
      name: asset.name,
      categoryId: asset.categoryId,
      brand: asset.brand ?? '',
      model: asset.model ?? '',
      purchaseDate: asset.purchaseDate.split('T')[0] ?? '',
      purchasePrice: Number(asset.purchasePrice),
      fundingSourceId: asset.fundingSourceId ?? ASSET_NONE_FUNDING_VALUE,
      quantity: 1,
      locationId: asset.units[0]?.locationId ?? '',
      statusId: asset.units[0]?.statusId ?? '',
      conditionId: asset.units[0]?.conditionId ?? '',
      notes: asset.notes ?? '',
    }
  }
  return {
    name: '',
    categoryId: '',
    brand: '',
    model: '',
    purchaseDate: '',
    purchasePrice: 0,
    fundingSourceId: ASSET_NONE_FUNDING_VALUE,
    quantity: 1,
    locationId: '',
    statusId: '',
    conditionId: '',
    notes: '',
  }
}

const { handleSubmit, resetForm } = useForm({
  validationSchema: props.asset ? updateAssetSchema : createAssetSchema,
  initialValues: buildInitialValues(props.asset),
})

watch(
  () => props.asset,
  (nextAsset) => {
    resetForm({ values: buildInitialValues(nextAsset) })
  },
)

const onSubmit = handleSubmit((values) => {
  if (props.asset) {
    emit('update', buildAssetUpdatePayload(values))
    return
  }
  const parsed = createAssetSchema.safeParse(values)
  if (parsed.success) {
    emit('create', buildAssetCreatePayload(parsed.data))
  }
})
</script>

<template>
  <form
    class="space-y-6"
    @submit.prevent="onSubmit"
  >
    <div class="grid grid-cols-1 items-stretch gap-6 md:grid-cols-2">
      <AssetFormInfoSection
        :metadata="metadata"
        :is-edit="isEdit"
        :disabled="formDisabled"
      />
      <AssetFormPurchaseSection
        :metadata="metadata"
        :disabled="formDisabled"
      />
    </div>

    <div class="flex items-center justify-end gap-3">
      <Button
        type="button"
        variant="outline"
        :disabled="isSaving"
        @click="emit('cancel')"
      >
        Batal
      </Button>
      <Button
        type="submit"
        :disabled="formDisabled"
      >
        {{
          isSaving
            ? 'Menyimpan...'
            : isEdit
              ? 'Simpan Perubahan'
              : 'Simpan Aset'
        }}
      </Button>
    </div>
  </form>
</template>
