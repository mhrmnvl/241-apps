<script setup lang="ts">
import { computed, ref } from 'vue'
import { RefreshCw } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { createPermissionColumns } from '../components/permissionColumns'
import { usePermissions } from '../composables/usePermissions'

const { permissionsQuery, syncMutation } = usePermissions()
const search = ref('')
const permissions = computed(() => {
  const code = search.value.trim().toLowerCase()
  return (permissionsQuery.data.value ?? []).filter((permission) =>
    permission.code.toLowerCase().includes(code),
  )
})
const columns = createPermissionColumns()
</script>

<template>
  <PageCard title="Manajemen Permission">
    <template #actions>
      <Button
        type="button"
        variant="outline"
        class="shrink-0"
        data-testid="sync-permissions-button"
        :disabled="syncMutation.isPending.value"
        @click="syncMutation.mutate()"
      >
        <RefreshCw
          class="size-4"
          :class="{ 'animate-spin': syncMutation.isPending.value }"
        />
        {{ syncMutation.isPending.value ? 'Menyinkronkan...' : 'Sinkronisasi' }}
      </Button>
    </template>

    <ServiceUnavailable
      v-if="permissionsQuery.isError.value"
      subject="Data permission"
      :message="
        readServiceError(
          permissionsQuery.error.value,
          'Terjadi kesalahan saat mengambil katalog permission.',
        )
      "
      :retry="() => void permissionsQuery.refetch()"
      :is-retrying="permissionsQuery.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="permissions"
      :is-loading="permissionsQuery.isPending.value"
      item-label="permission"
    >
      <template #header-right>
        <SearchInput
          v-model="search"
          label="Cari kode permission"
        />
      </template>
      <template #empty>
        <DataTableEmpty
          :message="
            search.trim()
              ? 'Tidak ada permission yang cocok dengan pencarian.'
              : 'Belum ada permission terdaftar.'
          "
        />
      </template>
    </DataTable>
  </PageCard>
</template>
