<script setup lang="ts">
import { useRouter } from 'vue-router'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
  <div class="w-full space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke daftar aset"
            @click="handleCancel"
          />
          <div>
            <CardTitle size="lg">Tambah Aset Baru</CardTitle>
            <p class="mt-1 text-sm text-muted-foreground">
              Isi detail data aset logistik sekolah secara lengkap.
            </p>
          </div>
        </div>
      </CardHeader>
      <CardContent variant="standard">
        <div class="space-y-4">
          <Alert
            v-if="metadataState.errorMessage.value"
            variant="destructive"
            role="alert"
          >
            <AlertTitle>Data Referensi Tidak Tersedia</AlertTitle>
            <AlertDescription>
              {{ metadataState.errorMessage.value }}
            </AlertDescription>
          </Alert>

          <AssetForm
            :metadata="metadataState.metadata.value"
            :is-saving="createMutation.isPending.value"
            :disabled="Boolean(metadataState.errorMessage.value)"
            @create="handleCreate"
            @cancel="handleCancel"
          />
        </div>
      </CardContent>
    </Card>
  </div>
</template>
