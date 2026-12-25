<script setup lang="ts">
import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ReferenceCrudView } from '@mts241alikhlash/platform/reference-data/crud-view'
import type { ReferenceFormPayload } from '@mts241alikhlash/platform/reference-data/crud-view'
import { usePaginatedReferenceParams } from '@/features/reference-data'
import { religionApi } from '../api/religionApi'
import { queryKeys } from '@/shared/queryKeys'

const { can } = useRoleGuard()
const queryClient = useQueryClient()
const { page, limit, searchInput, queryParams, setPage, setPageSize } =
  usePaginatedReferenceParams()

const query = useQuery({
  queryKey: queryKeys.religionsList(queryParams),
  queryFn: () => religionApi.list(queryParams.value),
})

const createMutation = useMutation({
  mutationFn: (payload: ReferenceFormPayload) =>
    religionApi.create({ name: payload.name, isActive: payload.isActive }),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: queryKeys.religions })
  },
})

const updateMutation = useMutation({
  mutationFn: ({ id, data }: { id: string; data: ReferenceFormPayload }) =>
    religionApi.update(id, { name: data.name, isActive: data.isActive }),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: queryKeys.religions })
  },
})

const deleteMutation = useMutation({
  mutationFn: (id: string) => religionApi.remove(id),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: queryKeys.religions })
  },
})

const items = computed(() => query.data.value?.data ?? [])
const totalItems = computed(() => query.data.value?.meta.total ?? 0)
</script>

<template>
  <ReferenceCrudView
    v-model:search-value="searchInput"
    title="Agama"
    singular-label="Agama"
    item-label="agama"
    :items="items"
    :is-loading="query.isPending.value"
    :is-error="query.isError.value"
    :is-retrying="query.isFetching.value"
    has-status
    name-label="Nama Agama"
    name-placeholder="Misal: Islam"
    :can-create="can('religions.create')"
    :can-update="can('religions.update')"
    :can-delete="can('religions.delete')"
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
