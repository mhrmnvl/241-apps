<script setup lang="ts">
import { computed } from 'vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { createUserColumns } from '../components/userColumns'
import { useUsers } from '../composables/useUsers'

const {
  page,
  limit,
  roleCode,
  searchInput,
  canReadRoles,
  usersQuery,
  rolesQuery,
  setRoleFilter,
  setPage,
  setPageSize,
} = useUsers()

const availableRoles = computed(() => rolesQuery.data.value ?? [])
const roleOptions = computed(() => [
  { value: 'ALL', label: 'Semua Role' },
  ...availableRoles.value.map(({ code, name }) => ({
    value: code,
    label: name,
  })),
])
const users = computed(() => usersQuery.data.value?.data ?? [])
const totalItems = computed(() => usersQuery.data.value?.meta.total ?? 0)
const columns = computed(() => createUserColumns(availableRoles.value))

const roleFilterModel = computed({
  get: () => roleCode.value || 'ALL',
  set: (value: string) => setRoleFilter(value),
})
</script>

<template>
  <PageCard title="Kelola Pengguna">
    <ServiceUnavailable
      v-if="usersQuery.isError.value"
      subject="Data pengguna"
      :message="
        readServiceError(
          usersQuery.error.value,
          'Terjadi kesalahan saat mengambil daftar pengguna.',
        )
      "
      :retry="() => void usersQuery.refetch()"
      :is-retrying="usersQuery.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="users"
      :is-loading="usersQuery.isPending.value"
      :total-items="totalItems"
      :page="page"
      :page-size="limit"
      item-label="pengguna"
      @update:page="setPage"
      @update:page-size="setPageSize"
    >
      <template
        v-if="canReadRoles"
        #filters
      >
        <SelectFilter
          v-model="roleFilterModel"
          label="Role"
          :options="roleOptions"
        />
      </template>
      <template #header-right>
        <SearchInput
          v-model="searchInput"
          label="Cari pengguna"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada data pengguna yang sesuai." />
      </template>
    </DataTable>
  </PageCard>
</template>
