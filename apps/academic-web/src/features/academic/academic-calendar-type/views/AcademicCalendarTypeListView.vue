<script setup lang="ts">
import { computed } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ReferenceCrudView } from '@/features/academic/reference-data'
import type { ReferenceCrudConfig } from '@/features/academic/reference-data'
import { academicCalendarTypeApi } from '../api/academicCalendarTypeApi'
import type {
  AcademicCalendarType,
  CreateAcademicCalendarTypePayload,
  UpdateAcademicCalendarTypePayload,
} from '../types'

const { can } = useRoleGuard()

const config = computed<
  ReferenceCrudConfig<
    AcademicCalendarType,
    CreateAcademicCalendarTypePayload,
    UpdateAcademicCalendarTypePayload
  >
>(() => ({
  queryKey: ['academic', 'academic-calendar-types'],
  entityLabel: { singular: 'Tipe Kalender', plural: 'Tipe Kalender' },
  permissions: {
    canCreate: can('academic-calendar-types.create'),
    canUpdate: can('academic-calendar-types.update'),
    canDelete: can('academic-calendar-types.delete'),
  },
  fields: [
    {
      key: 'name',
      kind: 'text',
      label: 'Tipe Kalender',
      required: true,
      maxLength: 100,
      placeholder: 'Misal: Libur Nasional',
    },
    {
      key: 'isActive',
      kind: 'boolean',
      label: 'Status',
      default: true,
    },
  ],
  list: () => academicCalendarTypeApi.list(),
  create: (payload) => academicCalendarTypeApi.create(payload),
  update: (id, payload) => academicCalendarTypeApi.update(id, payload),
  remove: (id) => academicCalendarTypeApi.remove(id),
  toCreatePayload: (values) => ({
    name: String(values.name ?? ''),
    isActive: Boolean(values.isActive ?? true),
  }),
  toUpdatePayload: (values) => ({
    name: String(values.name ?? ''),
    isActive: Boolean(values.isActive ?? true),
  }),
}))
</script>

<template>
  <ReferenceCrudView :config="config" />
</template>
