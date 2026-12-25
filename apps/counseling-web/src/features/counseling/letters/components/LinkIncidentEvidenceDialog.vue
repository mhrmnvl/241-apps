<script setup lang="ts">
import { computed } from 'vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { useLinkIncidentEvidence } from '../composables/useLinkIncidentEvidence'
import type { LetterDetail, LinkEvidenceInput } from '../types'
import LinkEvidencePickerBody from './LinkEvidencePickerBody.vue'

const props = defineProps<{
  open: boolean
  letter: LetterDetail
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: LinkEvidenceInput]
}>()

const {
  canReadIncidents,
  allowedStudentIds,
  selectedIncidentId,
  selectedEvidenceId,
  label,
  includeInPrint,
  incidentsQuery,
  scopedIncidents,
  incidentDetailQuery,
  evidences,
  linkedEvidenceIds,
  hasQueryError,
} = useLinkIncidentEvidence(
  () => props.open,
  () => props.letter,
)

const canSubmit = computed(
  () =>
    canReadIncidents.value &&
    allowedStudentIds.value.length > 0 &&
    !hasQueryError.value &&
    !props.submitting &&
    Boolean(selectedEvidenceId.value) &&
    !linkedEvidenceIds.value.has(selectedEvidenceId.value),
)

function retryQueries() {
  void incidentsQuery.refetch()
  if (selectedIncidentId.value) void incidentDetailQuery.refetch()
}

function submitLink() {
  if (!canSubmit.value) return
  emit('submit', {
    incidentEvidenceId: selectedEvidenceId.value,
    label: label.value.trim() || null,
    includeInPrint: includeInPrint.value,
    sortOrder: props.letter.attachments.length + 1,
  })
}
</script>

<template>
  <Dialog
    :open="open"
    :busy="submitting"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Tautkan Bukti Insiden</DialogTitle>
        <DialogDescription>
          Pilih bukti dari catatan insiden santri untuk dilampirkan pada surat
          ini tanpa mengunggah ulang berkas.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <Alert
          v-if="errorMessage"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ errorMessage }}</AlertDescription>
        </Alert>

        <Alert
          v-if="!canReadIncidents"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Akses insiden diperlukan</AlertTitle>
          <AlertDescription>
            Anda memerlukan izin membaca insiden untuk menautkan bukti insiden.
          </AlertDescription>
        </Alert>

        <Alert
          v-else-if="allowedStudentIds.length === 0"
          role="alert"
        >
          <AlertDescription>
            Surat untuk pihak eksternal tidak dapat menautkan bukti insiden
            santri.
          </AlertDescription>
        </Alert>

        <LinkEvidencePickerBody
          v-else
          v-model:selected-incident-id="selectedIncidentId"
          v-model:selected-evidence-id="selectedEvidenceId"
          v-model:label="label"
          v-model:include-in-print="includeInPrint"
          :incidents="scopedIncidents"
          :evidences="evidences"
          :linked-evidence-ids="linkedEvidenceIds"
          :incidents-loading="incidentsQuery.isPending.value"
          :evidences-loading="incidentDetailQuery.isPending.value"
          :has-query-error="hasQueryError"
          :submitting="submitting"
          @retry="retryQueries"
        />
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="submitting"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          data-testid="confirm-link-evidence"
          :disabled="!canSubmit"
          @click="submitLink"
        >
          {{ submitting ? 'Menautkan...' : 'Tautkan Bukti' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
