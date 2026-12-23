<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ReferenceListCard } from '@/features/shared/reference-crud'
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
const errorMessage = computed(() =>
  listQuery.isError.value
    ? readServiceError(
        listQuery.error.value,
        'Gagal memuat status kepegawaian.',
      )
    : null,
)
</script>

<template>
  <ReferenceListCard
    title="Status Kepegawaian"
    singular-label="Status Kepegawaian"
    item-label="status kepegawaian"
    code-label="Kode Status"
    code-placeholder="Misal: PNS, GTT, dll."
    :code-max-length="20"
    name-label="Status Kepegawaian"
    name-placeholder="Misal: Pegawai Negeri Sipil"
    :items="items"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :search="search"
    :is-loading="listQuery.isPending.value"
    :error-message="errorMessage"
    :can-create="can('employment-types.create')"
    :can-update="can('employment-types.update')"
    :can-delete="can('employment-types.delete')"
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
