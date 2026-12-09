<script setup lang="ts">
import type { EthicsRule } from '@/features/counseling/ethics/types'
import type { SchoolProfileRef } from '@/features/counseling/references/types'
import type { IncidentDetail, UpdateIncidentInput } from '../types'
import IncidentFormDialog from './IncidentFormDialog.vue'
import TardinessQuickDialog from './TardinessQuickDialog.vue'
import TardinessSlipDialog from './TardinessSlipDialog.vue'

defineProps<{
  canUpdate: boolean
  editOpen: boolean
  slipOpen: boolean
  incident: IncidentDetail | null
  ethicsRules: readonly EthicsRule[]
  schoolProfile: SchoolProfileRef | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:editOpen': [value: boolean]
  'update:slipOpen': [value: boolean]
  update: [payload: { id: string; data: UpdateIncidentInput }]
}>()
</script>

<template>
  <IncidentFormDialog
    v-if="canUpdate && incident?.kind === 'VIOLATION'"
    :open="editOpen"
    :editing="incident"
    :ethics-rules="ethicsRules"
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:editOpen', $event)"
    @update="emit('update', $event)"
  />

  <TardinessQuickDialog
    v-if="canUpdate && incident?.kind === 'TARDINESS'"
    :open="editOpen"
    :editing="incident"
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:editOpen', $event)"
    @update="emit('update', $event)"
  />

  <TardinessSlipDialog
    :open="slipOpen"
    :incident="incident"
    :school-profile="schoolProfile"
    @update:open="emit('update:slipOpen', $event)"
  />
</template>
