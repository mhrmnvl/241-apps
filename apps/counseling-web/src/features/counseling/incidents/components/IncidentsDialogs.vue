<script setup lang="ts">
import type { EthicsRule } from '@/features/counseling/ethics/types'
import type { SchoolProfileRef } from '@/features/counseling/references/types'
import type {
  CreateIncidentInput,
  Incident,
  IncidentDetail,
  UpdateIncidentInput,
} from '../types'
import IncidentFormDialog from './IncidentFormDialog.vue'
import TardinessQuickDialog from './TardinessQuickDialog.vue'
import TardinessSlipDialog from './TardinessSlipDialog.vue'

defineProps<{
  canWrite: boolean
  violationOpen: boolean
  tardinessOpen: boolean
  slipOpen: boolean
  isViolationEdit?: boolean
  loadingEdit?: boolean
  editLoadError?: string | null
  editingViolation: IncidentDetail | null
  editingTardiness: Incident | null
  slipIncident: Incident | null
  ethicsRules: readonly EthicsRule[]
  schoolProfile: SchoolProfileRef | null
  defaultStudentId?: string
  defaultSemesterId?: string
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:violationOpen': [value: boolean]
  'update:tardinessOpen': [value: boolean]
  'update:slipOpen': [value: boolean]
  create: [payload: CreateIncidentInput]
  update: [payload: { id: string; data: UpdateIncidentInput }]
}>()
</script>

<template>
  <IncidentFormDialog
    v-if="canWrite"
    :open="violationOpen"
    :editing="editingViolation"
    :is-edit-mode="isViolationEdit"
    :loading="loadingEdit"
    :load-error="editLoadError"
    :ethics-rules="ethicsRules"
    :default-student-id="defaultStudentId"
    :default-semester-id="defaultSemesterId"
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:violationOpen', $event)"
    @create="emit('create', $event)"
    @update="emit('update', $event)"
  />

  <TardinessQuickDialog
    v-if="canWrite"
    :open="tardinessOpen"
    :editing="editingTardiness"
    :default-student-id="defaultStudentId"
    :default-semester-id="defaultSemesterId"
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:tardinessOpen', $event)"
    @create="emit('create', $event)"
    @update="emit('update', $event)"
  />

  <TardinessSlipDialog
    :open="slipOpen"
    :incident="slipIncident"
    :school-profile="schoolProfile"
    @update:open="emit('update:slipOpen', $event)"
  />
</template>
