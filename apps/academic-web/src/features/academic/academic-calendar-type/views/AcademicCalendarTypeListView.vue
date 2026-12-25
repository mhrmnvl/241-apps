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
import { queryKeys } from '@/shared/queryKeys'

const { can } = useRoleGuard()

const config = computed<
  ReferenceCrudConfig<
    AcademicCalendarType,
    CreateAcademicCalendarTypePayload,
    UpdateAcademicCalendarTypePayload
  >
>(() => ({
  queryKey: queryKeys.academicCalendarTypes,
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
      maxLength: 50,
      placeholder: 'Misal: Libur Nasional',
    },
    {
      key: 'isHoliday',
      kind: 'boolean',
      label: 'Hari Libur',
      default: false,
      trueLabel: 'Libur',
      falseLabel: 'Bukan Libur',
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
    isHoliday: Boolean(values.isHoliday),
    isActive: Boolean(values.isActive ?? true),
  }),
  toUpdatePayload: (values) => ({
    name: String(values.name ?? ''),
    isHoliday: Boolean(values.isHoliday),
    isActive: Boolean(values.isActive ?? true),
  }),
}))
</script>

<template>
  <ReferenceCrudView :config="config" />
</template>
