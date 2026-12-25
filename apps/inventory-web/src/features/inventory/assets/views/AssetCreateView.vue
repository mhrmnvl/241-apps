<script setup lang="ts">
import { useRouter } from 'vue-router'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { useInventoryMetadata } from '../../reference-data/composables/useInventoryMetadata'
import AssetForm from '../components/AssetForm.vue'
import { useAssetMutations } from '../composables/useAssetDetail'
import type { CreateAssetInput } from '../types'

const router = useRouter()
const metadataState = useInventoryMetadata({ requireRead: true })
const { createMutation } = useAssetMutations()

async function handleCreate(payload: CreateAssetInput) {
  try {
    await createMutation.mutateAsync(payload)
    void router.push({ name: 'inventory-assets' })
  } catch {
    return
  }
}

function handleCancel() {
  void router.push({ name: 'inventory-assets' })
}
</script>

<template>
  <PageCard
    title="Tambah Aset"
    back-label="Kembali ke daftar aset"
    @back="handleCancel"
  >
    <ServiceUnavailable
      v-if="metadataState.errorMessage.value"
      subject="Data referensi"
      :message="metadataState.errorMessage.value"
      :retry="() => void metadataState.refetch()"
      :is-retrying="metadataState.isFetching.value"
    />

    <AssetForm
      id="asset-form"
      :metadata="metadataState.metadata.value"
      :disabled="
        createMutation.isPending.value ||
        Boolean(metadataState.errorMessage.value)
      "
      @create="handleCreate"
    />

    <template #footer>
      <Button
        type="button"
        variant="outline"
        :disabled="createMutation.isPending.value"
        @click="handleCancel"
      >
        Batal
      </Button>
      <Button
        type="submit"
        form="asset-form"
        :disabled="
          createMutation.isPending.value ||
          Boolean(metadataState.errorMessage.value)
        "
      >
        {{ createMutation.isPending.value ? 'Menyimpan...' : 'Simpan' }}
      </Button>
    </template>
  </PageCard>
</template>
