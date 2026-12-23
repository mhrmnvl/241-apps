<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'
import type { SchoolProfileRef } from '@/features/counseling/references/types'
import type {
  CreateGatePassInput,
  GatePass,
  UpdateGatePassInput,
} from '../types'
import GatePassFormDialog from './GatePassFormDialog.vue'
import GatePassReturnDialog from './GatePassReturnDialog.vue'
import GatePassSlipDialog from './GatePassSlipDialog.vue'

defineProps<{
  canManage: boolean
  formOpen: boolean
  returnOpen: boolean
  slipOpen: boolean
  cancelOpen: boolean
  editing: GatePass | null
  returningPass: GatePass | null
  slipPass: GatePass | null
  cancellingPass: GatePass | null
  schoolProfile: SchoolProfileRef | null
  defaultStudentId?: string
  defaultSemesterId?: string
  submitting?: boolean
  cancelling?: boolean
  formError?: string | null
  returnError?: string | null
}>()

const emit = defineEmits<{
  'update:formOpen': [value: boolean]
  'update:returnOpen': [value: boolean]
  'update:slipOpen': [value: boolean]
  'update:cancelOpen': [value: boolean]
  create: [payload: CreateGatePassInput]
  update: [payload: { id: string; data: UpdateGatePassInput }]
  markReturned: [payload: { id: string; data: UpdateGatePassInput }]
  confirmCancel: []
}>()
</script>

<template>
  <GatePassFormDialog
    v-if="canManage"
    :open="formOpen"
    :editing="editing"
    :default-student-id="defaultStudentId"
    :default-semester-id="defaultSemesterId"
    :submitting="submitting"
    :error-message="formError"
    @update:open="emit('update:formOpen', $event)"
    @create="emit('create', $event)"
    @update="emit('update', $event)"
  />

  <GatePassReturnDialog
    v-if="canManage"
    :open="returnOpen"
    :gate-pass="returningPass"
    :submitting="submitting"
    :error-message="returnError"
    @update:open="emit('update:returnOpen', $event)"
    @submit="emit('markReturned', $event)"
  />

  <GatePassSlipDialog
    :open="slipOpen"
    :gate-pass="slipPass"
    :school-profile="schoolProfile"
    @update:open="emit('update:slipOpen', $event)"
  />

  <ConfirmDialog
    v-if="canManage"
    :open="cancelOpen"
    title="Batalkan izin keluar-masuk?"
    :description="`Izin ${cancellingPass?.passNumber ?? ''} untuk ${cancellingPass?.studentNameSnapshot ?? ''} akan ditandai berstatus Dibatalkan.`"
    :confirm-label="cancelling ? 'Membatalkan...' : 'Batalkan Izin'"
    cancel-label="Tutup"
    :busy="cancelling"
    destructive
    @update:open="emit('update:cancelOpen', $event)"
    @confirm="emit('confirmCancel')"
  />
</template>
