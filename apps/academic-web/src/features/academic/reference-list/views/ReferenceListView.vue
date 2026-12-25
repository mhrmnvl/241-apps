<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ReferenceCrudView } from '@/features/academic/reference-data'
import type { ReferenceCrudConfig } from '@/features/academic/reference-data'
import { referenceListApi } from '../api/referenceListApi'
import { OCCUPATIONS, REFERENCE_LISTS } from '../lists'
import type {
  CreateReferenceListPayload,
  ReferenceListItem,
  UpdateReferenceListPayload,
} from '../lists'
import { queryKeys } from '@/shared/queryKeys'

const route = useRoute()
const { can } = useRoleGuard()

const list = computed(
  () =>
    REFERENCE_LISTS.find((item) => item.path === route.meta.referenceList) ??
    OCCUPATIONS,
)

const config = computed<
  ReferenceCrudConfig<
    ReferenceListItem,
    CreateReferenceListPayload,
    UpdateReferenceListPayload
  >
>(() => {
  const current = list.value
  return {
    queryKey: queryKeys.referenceList(current.path),
    entityLabel: { singular: current.singular, plural: current.singular },
    permissions: {
      canCreate: can(`${current.path}.create`),
      canUpdate: can(`${current.path}.update`),
      canDelete: can(`${current.path}.delete`),
    },
    fields: [
      {
        key: 'name',
        kind: 'text',
        label: 'Nama',
        required: true,
        maxLength: 100,
        placeholder: `Masukkan nama ${current.singular.toLowerCase()}`,
      },
      {
        key: 'sortOrder',
        kind: 'number',
        label: 'Urutan',
        min: 0,
        default: 0,
        placeholder: 'Misal: 0',
      },
      {
        key: 'isActive',
        kind: 'boolean',
        label: 'Status',
        default: true,
      },
    ],
    list: () => referenceListApi.list(current),
    create: (payload) => referenceListApi.create(current, payload),
    update: (id, payload) => referenceListApi.update(current, id, payload),
    remove: (id) => referenceListApi.remove(current, id),
    toCreatePayload: (values) => ({
      name: String(values.name ?? ''),
      sortOrder: typeof values.sortOrder === 'number' ? values.sortOrder : 0,
      isActive: Boolean(values.isActive ?? true),
    }),
    toUpdatePayload: (values) => ({
      name: String(values.name ?? ''),
      sortOrder: typeof values.sortOrder === 'number' ? values.sortOrder : 0,
      isActive: Boolean(values.isActive ?? true),
    }),
  }
})
</script>

<template>
  <ReferenceCrudView
    :key="list.path"
    :config="config"
  />
</template>
