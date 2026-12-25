<script setup lang="ts">
import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ReferenceCrudView } from '@mts241alikhlash/platform/reference-data/crud-view'
import type { ReferenceFormPayload } from '@mts241alikhlash/platform/reference-data/crud-view'
import { usePaginatedReferenceParams } from '@/features/reference-data'
import { bloodTypeApi } from '../api/bloodTypeApi'
import { queryKeys } from '@/shared/queryKeys'

const { can } = useRoleGuard()
const queryClient = useQueryClient()
const { page, limit, searchInput, queryParams, setPage, setPageSize } =
  usePaginatedReferenceParams()

const query = useQuery({
  queryKey: queryKeys.bloodTypesList(queryParams),
  queryFn: () => bloodTypeApi.list(queryParams.value),
})

const createMutation = useMutation({
  mutationFn: (payload: ReferenceFormPayload) =>
    bloodTypeApi.create({ name: payload.name, isActive: payload.isActive }),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: queryKeys.bloodTypes })
  },
})

const updateMutation = useMutation({
  mutationFn: ({ id, data }: { id: string; data: ReferenceFormPayload }) =>
    bloodTypeApi.update(id, { name: data.name, isActive: data.isActive }),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: queryKeys.bloodTypes })
  },
})

const deleteMutation = useMutation({
  mutationFn: (id: string) => bloodTypeApi.remove(id),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: queryKeys.bloodTypes })
  },
})

const items = computed(() => query.data.value?.data ?? [])
const totalItems = computed(() => query.data.value?.meta.total ?? 0)
</script>

<template>
  <ReferenceCrudView
    v-model:search-value="searchInput"
    title="Golongan Darah"
    singular-label="Golongan Darah"
    item-label="golongan darah"
    :items="items"
    :is-loading="query.isPending.value"
    :is-error="query.isError.value"
    :is-retrying="query.isFetching.value"
    has-status
    name-label="Golongan Darah"
    name-placeholder="Misal: A"
    :can-create="can('blood-types.create')"
    :can-update="can('blood-types.update')"
    :can-delete="can('blood-types.delete')"
    :total-items="totalItems"
    :page="page"
    :page-size="limit"
    :on-retry="() => void query.refetch()"
    :on-create="
      async (payload) => void (await createMutation.mutateAsync(payload))
    "
    :on-update="async (input) => void (await updateMutation.mutateAsync(input))"
    :on-delete="async (id) => void (await deleteMutation.mutateAsync(id))"
    @update:page="setPage"
    @update:page-size="setPageSize"
  />
</template>
