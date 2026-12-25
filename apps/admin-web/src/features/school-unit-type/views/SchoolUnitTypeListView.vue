<script setup lang="ts">
import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ReferenceCrudView } from '@mts241alikhlash/platform/reference-data/crud-view'
import type { ReferenceFormPayload } from '@mts241alikhlash/platform/reference-data/crud-view'
import { schoolUnitTypeApi } from '../api/schoolUnitTypeApi'
import { queryKeys } from '@/shared/queryKeys'

const { can } = useRoleGuard()
const queryClient = useQueryClient()

const query = useQuery({
  queryKey: queryKeys.schoolUnitTypes,
  queryFn: schoolUnitTypeApi.list,
})

const createMutation = useMutation({
  mutationFn: (payload: ReferenceFormPayload) =>
    schoolUnitTypeApi.create({
      code: payload.code,
      name: payload.name,
      isActive: payload.isActive,
    }),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: queryKeys.schoolUnitTypes })
  },
})

const updateMutation = useMutation({
  mutationFn: ({ id, data }: { id: string; data: ReferenceFormPayload }) =>
    schoolUnitTypeApi.update(id, {
      name: data.name,
      isActive: data.isActive,
    }),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: queryKeys.schoolUnitTypes })
  },
})

const deleteMutation = useMutation({
  mutationFn: (id: string) => schoolUnitTypeApi.remove(id),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: queryKeys.schoolUnitTypes })
  },
})

const items = computed(() => query.data.value ?? [])
</script>

<template>
  <ReferenceCrudView
    title="Tipe Sekolah"
    singular-label="Tipe Sekolah"
    item-label="tipe sekolah"
    :items="items"
    :is-loading="query.isPending.value"
    :is-error="query.isError.value"
    :is-retrying="query.isFetching.value"
    has-status
    code-label="Kode Tipe Sekolah"
    code-placeholder="Misal: MTS, MA"
    name-label="Nama Tipe Sekolah"
    name-placeholder="Misal: Madrasah Tsanawiyah"
    :can-create="can('school-units.create')"
    :can-update="can('school-units.update')"
    :can-delete="can('school-units.update')"
    :on-retry="() => void query.refetch()"
    :on-create="
      async (payload) => void (await createMutation.mutateAsync(payload))
    "
    :on-update="async (input) => void (await updateMutation.mutateAsync(input))"
    :on-delete="async (id) => void (await deleteMutation.mutateAsync(id))"
  />
</template>
