<script setup lang="ts">
import { computed, watch } from 'vue'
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
  disabled: boolean
}>()

const emit = defineEmits<{
  create: [payload: CreateAssetInput]
  update: [payload: UpdateAssetInput]
}>()

const isEdit = computed(() => Boolean(props.asset))

const EMPTY_VALUES = {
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

function buildInitialValues(asset?: InventoryAsset | null) {
  if (!asset) return EMPTY_VALUES
  return {
    ...EMPTY_VALUES,
    name: asset.name,
    categoryId: asset.categoryId,
    brand: asset.brand ?? '',
    model: asset.model ?? '',
    purchaseDate: asset.purchaseDate.split('T')[0] ?? '',
    purchasePrice: Number(asset.purchasePrice),
    fundingSourceId: asset.fundingSourceId ?? ASSET_NONE_FUNDING_VALUE,
    notes: asset.notes ?? '',
  }
}

const { handleSubmit, resetForm } = useForm({
  validationSchema: props.asset ? updateAssetSchema : createAssetSchema,
  initialValues: buildInitialValues(props.asset),
})

watch(
  () => JSON.stringify(buildInitialValues(props.asset)),
  () => {
    resetForm({ values: buildInitialValues(props.asset) })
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
    class="grid grid-cols-1 items-stretch gap-4 md:grid-cols-2"
    @submit.prevent="onSubmit"
  >
    <AssetFormInfoSection
      :metadata="metadata"
      :is-edit="isEdit"
      :disabled="disabled"
    />
    <AssetFormPurchaseSection
      :metadata="metadata"
      :disabled="disabled"
    />
  </form>
</template>
