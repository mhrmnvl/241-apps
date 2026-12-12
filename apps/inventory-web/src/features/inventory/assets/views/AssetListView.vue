<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Filter, Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { clampPageLimit } from '@/shared/format'
import type { DeleteActionCallbacks } from '@/shared/table'
import { useInventoryMetadata } from '../../reference-data/composables/useInventoryMetadata'
import AssetFilterDialog from '../components/AssetFilterDialog.vue'
import { createAssetColumns } from '../components/assetColumns'
import { useAssets } from '../composables/useAssets'
import type { InventoryAsset } from '../types'

const router = useRouter()
const { can } = useRoleGuard()
const { metadata } = useInventoryMetadata()
const {
  page,
  pageSize,
  keyword,
  categoryId,
  locationId,
  statusId,
  conditionId,
  activeFiltersCount,
  resetFilters,
  assets,
  totalItems,
  isPending,
  loadError,
  refetch,
  deleteMutation,
} = useAssets()

const isFilterOpen = ref(false)

async function handleDelete(
  asset: InventoryAsset,
  callbacks: DeleteActionCallbacks,
) {
  callbacks.setLoading(true)
  try {
    await deleteMutation.mutateAsync(asset.id)
    callbacks.closeAlert()
  } catch {
    return
  } finally {
    callbacks.setLoading(false)
  }
}

const tableColumns = computed(() =>
  createAssetColumns({
    rowOffset: (page.value - 1) * clampPageLimit(pageSize.value),
    statuses: metadata.value.statuses,
    showActions:
      can('inventory-assets.update') || can('inventory-assets.delete'),
    canUpdate: can('inventory-assets.update'),
    canDelete: can('inventory-assets.delete'),
    onEdit: (asset) => {
      void router.push(`/assets/${asset.id}/edit`)
    },
    onDelete: handleDelete,
  }),
)
</script>

<template>
  <div class="space-y-6 px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Daftar Aset</CardTitle>
        <div class="flex items-center gap-2">
          <Button
            v-if="can('inventory-assets.create')"
            size="sm"
            @click="void router.push('/assets/create')"
          >
            <Plus class="size-4" />
            Tambah Aset
          </Button>
        </div>
      </CardHeader>

      <CardContent variant="standard">
        <div class="space-y-4">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <Button
              v-if="can('inventory-reference-data.read')"
              variant="outline"
              size="sm"
              @click="isFilterOpen = true"
            >
              <Filter class="size-4" />
              Filter
              <Badge
                v-if="activeFiltersCount > 0"
                variant="secondary"
                class="ml-1"
              >
                {{ activeFiltersCount }}
              </Badge>
            </Button>

            <SearchInput
              :model-value="keyword"
              label="Cari aset"
              class="sm:ml-auto"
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

    <AssetFilterDialog
      v-model:open="isFilterOpen"
      :metadata="metadata"
      :category-id="categoryId"
      :location-id="locationId"
      :status-id="statusId"
      :condition-id="conditionId"
      @update:category-id="categoryId = $event"
      @update:location-id="locationId = $event"
      @update:status-id="statusId = $event"
      @update:condition-id="conditionId = $event"
      @reset="resetFilters"
    />
  </div>
</template>
