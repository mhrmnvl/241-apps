<script setup lang="ts">
import { computed, ref } from 'vue'
import { RotateCcw } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import AuditLogDetailSheet from '../components/AuditLogDetailSheet.vue'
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
  isError,
  refetch,
  setPage,
  setPageSize,
  resetFilters,
} = useAuditLogs()

const selectedLog = ref<AuditLog | null>(null)
const isSheetOpen = ref(false)

function openDetail(log: AuditLog) {
  selectedLog.value = log
  isSheetOpen.value = true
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
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Log Aktivitas Sistem</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-3 pb-4"
      >
        <div class="flex flex-col items-end gap-4 md:flex-row">
          <div class="grid w-full flex-1 grid-cols-1 gap-4 sm:grid-cols-3">
            <div class="pt-3">
              <SearchInput
                v-model="searchInput"
                label="Cari kata kunci, IP, agent"
                class="w-full"
              />
            </div>

            <FloatingLabelField
              label="Filter Modul"
              :floating="resourceInput.length > 0"
            >
              <Input
                v-model="resourceInput"
                data-testid="audit-filter-resource"
                placeholder="Contoh: students, roles"
              />
            </FloatingLabelField>

            <FloatingLabelField
              label="Filter Aksi"
              :floating="actionInput.length > 0"
            >
              <Input
                v-model="actionInput"
                data-testid="audit-filter-action"
                placeholder="Contoh: create, update"
              />
            </FloatingLabelField>
          </div>

          <Button
            type="button"
            variant="outline"
            data-testid="reset-audit-filters"
            class="w-full gap-1 md:w-auto"
            @click="resetFilters"
          >
            <RotateCcw class="size-3.5" />
            Atur Ulang
          </Button>
        </div>

        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat log aktivitas</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar log aktivitas.</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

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
          <template #empty>
            <DataTableEmpty message="Belum ada log aktivitas yang sesuai." />
          </template>
        </DataTable>
      </CardContent>
    </Card>

    <AuditLogDetailSheet
      v-if="isSheetOpen"
      v-model:open="isSheetOpen"
      :log="selectedLog"
    />
  </div>
</template>
