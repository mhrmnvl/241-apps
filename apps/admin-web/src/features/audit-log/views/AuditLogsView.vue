<script setup lang="ts">
import { computed, ref } from 'vue'
import { RotateCcw } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import AuditLogDetailDialog from '../components/AuditLogDetailDialog.vue'
import AuditLogFilters from '../components/AuditLogFilters.vue'
import { createAuditLogColumns } from '../components/auditLogColumns'
import { useAuditLogs } from '../composables/useAuditLogs'
import type { AuditLog } from '../types'

const {
  page,
  limit,
  searchInput,
  resourceInput,
  actionInput,
  logs,
  totalItems,
  isLoading,
  isFetching,
  errorMessage,
  refetch,
  setPage,
  setPageSize,
  resetFilters,
} = useAuditLogs()

const selectedLog = ref<AuditLog | null>(null)
const isDetailOpen = ref(false)

function openDetail(log: AuditLog) {
  selectedLog.value = log
  isDetailOpen.value = true
}

const columns = computed(() =>
  createAuditLogColumns({
    getPage: () => page.value,
    getLimit: () => limit.value,
    onSelect: openDetail,
  }),
)
</script>

<template>
  <PageCard title="Log Aktivitas Sistem">
    <ServiceUnavailable
      v-if="errorMessage"
      subject="Log aktivitas"
      :message="errorMessage"
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="logs"
      :is-loading="isLoading"
      :total-items="totalItems"
      :page="page"
      :page-size="limit"
      item-label="log aktivitas"
      @update:page="setPage"
      @update:page-size="setPageSize"
    >
      <template #filters>
        <AuditLogFilters
          v-model:resource="resourceInput"
          v-model:action="actionInput"
        />
      </template>
      <template #header-right>
        <SearchInput
          v-model="searchInput"
          label="Cari kata kunci, IP, agent"
        />
        <Button
          type="button"
          variant="outline"
          data-testid="reset-audit-filters"
          @click="resetFilters"
        >
          <RotateCcw class="size-4" />
          Atur Ulang
        </Button>
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada log aktivitas yang sesuai." />
      </template>
    </DataTable>

    <template #dialogs>
      <AuditLogDetailDialog
        v-model:open="isDetailOpen"
        :log="selectedLog"
      />
    </template>
  </PageCard>
</template>
