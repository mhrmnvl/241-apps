<script setup lang="ts">
import { computed } from 'vue'
import { RefreshCw } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { createPermissionColumns } from '../components/permissionColumns'
import { usePermissions } from '../composables/usePermissions'

const { permissionsQuery, syncMutation } = usePermissions()
const permissions = computed(() => permissionsQuery.data.value ?? [])
const columns = createPermissionColumns()
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Manajemen Permission</CardTitle>
        <Button
          type="button"
          variant="outline"
          data-testid="sync-permissions-button"
          :disabled="syncMutation.isPending.value"
          @click="syncMutation.mutate()"
        >
          <RefreshCw
            class="size-4"
            :class="{ 'animate-spin': syncMutation.isPending.value }"
          />
          {{
            syncMutation.isPending.value ? 'Menyinkronkan...' : 'Sinkronisasi'
          }}
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-3 pb-4"
      >
        <Alert
          v-if="permissionsQuery.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat data permission</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil katalog permission.</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="() => void permissionsQuery.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="columns"
          :data="permissions"
          :is-loading="permissionsQuery.isPending.value"
          filter-column="code"
          filter-placeholder="Cari permission..."
          item-label="permission"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada permission terdaftar." />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
