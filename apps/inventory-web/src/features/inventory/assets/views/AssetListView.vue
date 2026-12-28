<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  activeFilter,
  confirmedDelete,
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { useInventoryMetadata } from '../../reference-data/composables/useInventoryMetadata'
import AssetFilters from '../components/AssetFilters.vue'
import { createAssetColumns } from '../components/assetColumns'
import { useAssets } from '../composables/useAssets'

const router = useRouter()
const { can } = useRoleGuard()
const { metadata } = useInventoryMetadata()
const {
  page,
  pageSize,
  search,
  categoryId,
  locationId,
  statusId,
  conditionId,
  assets,
  totalItems,
  isPending,
  isFetching,
  loadError,
  refetch,
  deleteMutation,
} = useAssets()

const tableColumns = computed(() =>
  createAssetColumns({
    rowOffset: (page.value - 1) * pageSize.value,
    showActions:
      can('inventory-assets.update') || can('inventory-assets.delete'),
    canUpdate: can('inventory-assets.update'),
    canDelete: can('inventory-assets.delete'),
    onEdit: (asset) => {
      void router.push(`/assets/${asset.id}/edit`)
    },
    onDelete: (asset, callbacks) =>
      confirmedDelete(() => deleteMutation.mutateAsync(asset.id))(callbacks),
  }),
)

const activeFilters = computed(() => [
  ...activeFilter('Kategori', categoryId, metadata.value.categories, 'all'),
  ...activeFilter('Lokasi', locationId, metadata.value.locations, 'all'),
  ...activeFilter('Status', statusId, metadata.value.statuses, 'all'),
  ...activeFilter('Kondisi', conditionId, metadata.value.conditions, 'all'),
])
</script>

<template>
  <PageCard title="Daftar Aset">
    <template
      v-if="can('inventory-assets.create')"
      #actions
    >
      <Button @click="void router.push('/assets/create')">
        <Plus class="size-4" /> Tambah Aset
      </Button>
    </template>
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
      :active-filters="
        can('inventory-reference-data.read') ? activeFilters : undefined
      "
      @update:page="page = $event"
      @update:page-size="pageSize = $event"
    >
      <template
        v-if="can('inventory-reference-data.read')"
        #filters
      >
        <AssetFilters
          v-model:category-id="categoryId"
          v-model:location-id="locationId"
          v-model:status-id="statusId"
          v-model:condition-id="conditionId"
          :metadata="metadata"
        />
      </template>
      <template #search>
        <SearchInput
          v-model="search"
          label="Cari aset"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada aset yang sesuai." />
      </template>
    </DataTable>
  </PageCard>
</template>
