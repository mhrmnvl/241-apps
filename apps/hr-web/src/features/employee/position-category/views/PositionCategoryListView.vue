<script setup lang="ts">
import { computed } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ReferenceListCard } from '@/features/shared/reference-crud'
import { extractErrorMessage } from '@/shared/api/errorMessage'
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
const errorMessage = computed(() =>
  listQuery.isError.value
    ? extractErrorMessage(
        listQuery.error.value,
        'Gagal memuat kategori jabatan.',
      )
    : null,
)
</script>

<template>
  <ReferenceListCard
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
    :search="search"
    :is-loading="listQuery.isPending.value"
    :error-message="errorMessage"
    :can-create="can('positions.create')"
    :can-update="can('positions.update')"
    :can-delete="can('positions.delete')"
    :on-retry="() => void listQuery.refetch()"
    :on-create="
      async (payload) => void (await createMutation.mutateAsync(payload))
    "
    :on-update="async (input) => void (await updateMutation.mutateAsync(input))"
    :on-delete="(id) => deleteMutation.mutateAsync(id)"
    @update:page="page = $event"
    @update:page-size="
      (next) => {
        pageSize = next
        page = 1
      }
    "
    @update:search="
      (next) => {
        search = next
        page = 1
      }
    "
  />
</template>
