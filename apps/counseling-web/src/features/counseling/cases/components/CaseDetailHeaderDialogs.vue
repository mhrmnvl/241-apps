<script setup lang="ts">
import { RouterLink } from 'vue-router'
import { FilePlus2, Pencil } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { EmployeeRef } from '@/features/counseling/references/types'
import type { CaseDetail, UpdateCaseInput } from '../types'
import CaseFormDialog from './CaseFormDialog.vue'
import CaseIncidentsDialog from './CaseIncidentsDialog.vue'

defineProps<{
  caseDetail: CaseDetail
  canUpdate: boolean
  canCreateLetter: boolean
  employees: readonly EmployeeRef[]
  editOpen: boolean
  incidentsOpen: boolean
  editSubmitting?: boolean
  incidentsSubmitting?: boolean
  editError?: string | null
  incidentsError?: string | null
}>()

const emit = defineEmits<{
  'update:editOpen': [value: boolean]
  'update:incidentsOpen': [value: boolean]
  updateCase: [payload: { id: string; data: UpdateCaseInput }]
  syncIncidents: [incidentIds: string[]]
}>()
</script>

<template>
  <div class="flex flex-wrap items-center gap-2">
    <Button
      v-if="canUpdate"
      type="button"
      variant="outline"
      data-testid="edit-case-button"
      @click="emit('update:editOpen', true)"
    >
      <Pencil aria-hidden="true" />
      Ubah Kasus
    </Button>
    <Button
      v-if="canCreateLetter"
      as-child
      data-testid="create-case-letter"
    >
      <RouterLink
        :to="{
          path: '/letters/create',
          query: {
            caseId: caseDetail.id,
            studentId: caseDetail.studentId,
          },
        }"
      >
        <FilePlus2 aria-hidden="true" />
        Buat Surat Terkait
      </RouterLink>
    </Button>
  </div>

  <CaseFormDialog
    v-if="canUpdate"
    :open="editOpen"
    :editing="caseDetail"
    :employees="employees"
    :submitting="editSubmitting"
    :error-message="editError"
    @update:open="emit('update:editOpen', $event)"
    @update="emit('updateCase', $event)"
  />

  <CaseIncidentsDialog
    v-if="canUpdate"
    :open="incidentsOpen"
    :student-id="caseDetail.studentId"
    :linked-incidents="caseDetail.linkedIncidents"
    :submitting="incidentsSubmitting"
    :error-message="incidentsError"
    @update:open="emit('update:incidentsOpen', $event)"
    @submit="emit('syncIncidents', $event)"
  />
</template>
