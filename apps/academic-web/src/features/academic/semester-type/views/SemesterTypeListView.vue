<script setup lang="ts">
import { computed } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ReferenceCrudView } from '@/features/academic/reference-data'
import type { ReferenceCrudConfig } from '@/features/academic/reference-data'
import { semesterTypeApi } from '../api/semesterTypeApi'
import type {
  CreateSemesterTypePayload,
  SemesterType,
  UpdateSemesterTypePayload,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

const { can } = useRoleGuard()

const config = computed<
  ReferenceCrudConfig<
    SemesterType,
    CreateSemesterTypePayload,
    UpdateSemesterTypePayload
  >
>(() => ({
  queryKey: queryKeys.semesterTypes,
  entityLabel: { singular: 'Tipe Semester', plural: 'Tipe Semester' },
  permissions: {
    canCreate: can('academic-calendar-types.create'),
    canUpdate: can('academic-calendar-types.update'),
    canDelete: can('academic-calendar-types.delete'),
  },
  fields: [
    {
      key: 'name',
      kind: 'text',
      label: 'Tipe Semester',
      required: true,
      maxLength: 50,
      placeholder: 'Misal: Ganjil',
    },
    {
      key: 'code',
      kind: 'text',
      label: 'Paruh Tahun',
      required: true,
      placeholder: 'Pilih paruh tahun',
      options: [
        { value: 'ODD', label: 'Pertama' },
        { value: 'EVEN', label: 'Kedua' },
      ],
    },
    {
      key: 'sequence',
      kind: 'number',
      label: 'Urutan',
      min: 1,
      placeholder: 'Misal: 1',
    },
    {
      key: 'isActive',
      kind: 'boolean',
      label: 'Status',
      required: true,
      default: true,
    },
  ],
  list: () => semesterTypeApi.list(),
  create: (payload) => semesterTypeApi.create(payload),
  update: (id, payload) => semesterTypeApi.update(id, payload),
  remove: (id) => semesterTypeApi.remove(id),
  toCreatePayload: (values) => ({
    code: values.code === 'EVEN' ? 'EVEN' : 'ODD',
    name: String(values.name ?? ''),
    ...(typeof values.sequence === 'number'
      ? { sequence: values.sequence }
      : {}),
    isActive: Boolean(values.isActive ?? true),
  }),
  toUpdatePayload: (values) => ({
    code: values.code === 'EVEN' ? 'EVEN' : 'ODD',
    name: String(values.name ?? ''),
    ...(typeof values.sequence === 'number'
      ? { sequence: values.sequence }
      : {}),
    isActive: Boolean(values.isActive ?? true),
  }),
}))
</script>

<template>
  <ReferenceCrudView :config="config" />
</template>
