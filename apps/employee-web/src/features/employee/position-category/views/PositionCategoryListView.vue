<script setup lang="ts">
import { computed } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ReferenceCrudView } from '@mts241alikhlash/platform/reference-data/crud-view'
import { usePositionCategories } from '../composables/usePositionCategories'

const { can } = useRoleGuard()
const {
  page,
  pageSize,
  search,
  listQuery,
  createMutation,
  updateMutation,
  deleteMutation,
} = usePositionCategories()

const items = computed(() => listQuery.data.value?.data ?? [])
const totalItems = computed(() => listQuery.data.value?.meta.total ?? 0)
</script>

<template>
  <ReferenceCrudView
    title="Kategori Jabatan"
    singular-label="Kategori Jabatan"
    item-label="kategori jabatan"
    code-label="Kode Kategori"
    code-placeholder="Misal: MANAGEMENT"
    :code-max-length="30"
    name-label="Nama Kategori"
    name-placeholder="Misal: Management"
    :items="items"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :search-value="search"
    :is-loading="listQuery.isPending.value"
    :is-error="listQuery.isError.value"
    :is-retrying="listQuery.isFetching.value"
    :can-create="can('positions.create')"
    :can-update="can('positions.update')"
    :can-delete="can('positions.delete')"
    :on-retry="() => void listQuery.refetch()"
    :on-create="
      async ({ code, name }) =>
        void (await createMutation.mutateAsync({ code, name }))
    "
    :on-update="
      async ({ id, data }) =>
        void (await updateMutation.mutateAsync({
          id,
          data: { name: data.name },
        }))
    "
    :on-delete="(id) => deleteMutation.mutateAsync(id)"
    @update:page="page = $event"
    @update:page-size="
      (next) => {
        pageSize = next
        page = 1
      }
    "
    @update:search-value="
      (next) => {
        search = next
        page = 1
      }
    "
  />
</template>
