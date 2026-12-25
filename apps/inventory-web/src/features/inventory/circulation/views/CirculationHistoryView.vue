<script setup lang="ts">
import { computed } from 'vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { useInventoryMetadata } from '../../reference-data/composables/useInventoryMetadata'
import { createHistoryColumns } from '../components/historyColumns'
import { useHistories } from '../composables/useHistories'

const { metadata } = useInventoryMetadata()
const {
  page,
  pageSize,
  histories,
  totalItems,
  isPending,
  isFetching,
  loadError,
  refetch,
} = useHistories()

const columns = computed(() =>
  createHistoryColumns({
    rowOffset: (page.value - 1) * pageSize.value,
    metadata: metadata.value,
  }),
)
</script>

<template>
  <PageCard title="Riwayat Sirkulasi">
    <ServiceUnavailable
      v-if="loadError"
      subject="Riwayat sirkulasi"
      :message="loadError"
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="histories"
      :total-items="totalItems"
      :page="page"
      :page-size="pageSize"
      :is-loading="isPending"
      item-label="riwayat"
      @update:page="page = $event"
      @update:page-size="pageSize = $event"
    >
      <template #empty>
        <DataTableEmpty message="Belum ada riwayat sirkulasi." />
      </template>
    </DataTable>
  </PageCard>
</template>
