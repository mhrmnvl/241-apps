<script setup lang="ts">
import { computed } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ReferenceCrudView } from '@mts241alikhlash/platform/reference-data/crud-view'
import { useEmploymentTypes } from '../composables/useEmploymentTypes'

const { can } = useRoleGuard()
const {
  page,
  pageSize,
  search,
  listQuery,
  createMutation,
  updateMutation,
  deleteMutation,
} = useEmploymentTypes()

const items = computed(() => listQuery.data.value?.data ?? [])
const totalItems = computed(() => listQuery.data.value?.meta.total ?? 0)
</script>

<template>
  <ReferenceCrudView
    title="Status Kepegawaian"
    singular-label="Status Kepegawaian"
    item-label="status kepegawaian"
    code-label="Kode Status"
    code-placeholder="Misal: PNS, GTT, dll."
    name-label="Status Kepegawaian"
    name-placeholder="Misal: Pegawai Negeri Sipil"
    :items="items"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :search-value="search"
    :is-loading="listQuery.isPending.value"
    :is-error="listQuery.isError.value"
    :is-retrying="listQuery.isFetching.value"
    :can-create="can('employment-types.create')"
    :can-update="can('employment-types.update')"
    :can-delete="can('employment-types.delete')"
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
