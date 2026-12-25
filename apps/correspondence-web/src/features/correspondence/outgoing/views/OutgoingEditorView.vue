<script setup lang="ts">
import { AlertTriangle } from '@lucide/vue'
import { ActionTrail, PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { computed } from 'vue'
import OutgoingContentSection from '../components/OutgoingContentSection.vue'
import OutgoingEditorActions from '../components/OutgoingEditorActions.vue'
import OutgoingMetadataFields from '../components/OutgoingMetadataFields.vue'
import OutgoingPreviewPane from '../components/OutgoingPreviewPane.vue'
import OutgoingSignerSection from '../components/OutgoingSignerSection.vue'
import { useOutgoingEditorState } from '../composables/useOutgoingEditorState'
import {
  OUTGOING_STATUS_LABELS,
  OUTGOING_STATUS_VARIANTS,
} from '../schemas/outgoingSchemas'
import type { MetadataTextField, MetadataToggleField } from '../types'

const editor = useOutgoingEditorState()
const pageTitle = computed(() => {
  if (editor.isNewMode.value) return 'Buat Surat Keluar'
  return editor.isEditable.value ? 'Ubah Surat Keluar' : 'Detail Surat Keluar'
})

function updateTextField(field: MetadataTextField, value: string): void {
  editor.form[field] = value
}

function updateToggleField(field: MetadataToggleField, value: boolean): void {
  editor.form[field] = value
}
</script>

<template>
  <PageCard
    :title="pageTitle"
    back-label="Kembali ke surat keluar"
    @back="editor.goBack"
  >
    <template #badge>
      <Badge
        v-if="!editor.isNewMode.value && editor.letter.value"
        :variant="OUTGOING_STATUS_VARIANTS[editor.letter.value.status]"
      >
        {{ OUTGOING_STATUS_LABELS[editor.letter.value.status] }}
      </Badge>
    </template>

    <template #actions>
      <OutgoingEditorActions
        :is-new-mode="editor.isNewMode.value"
        :is-frozen="editor.isFrozen.value"
        :can-create="editor.canCreate.value"
        :duplicating="editor.duplicateMutation.isPending.value"
        :letter="editor.letter.value"
        @print="editor.goPrint"
        @duplicate="() => void editor.handleDuplicate()"
        @download-archive="(item) => void editor.downloadArchive(item)"
      />
    </template>

    <div
      v-if="!editor.isNewMode.value && editor.letterPending.value"
      class="space-y-3"
    >
      <Skeleton class="h-8 w-64" />
      <Skeleton class="h-40 w-full" />
    </div>

    <ServiceUnavailable
      v-else-if="!editor.isNewMode.value && editor.letterError.value"
      subject="Surat keluar"
      message="Data surat keluar tidak dapat dimuat."
      :retry="() => void editor.refetchLetter()"
    />

    <template v-else>
      <Alert
        v-if="editor.contextDegraded.value || editor.pickerDegraded.value"
        data-testid="lookup-degraded-alert"
        class="border-warning/30 bg-warning/10 text-warning"
      >
        <AlertTriangle class="size-4" />
        <AlertTitle>Mode konteks terbatas</AlertTitle>
        <AlertDescription>
          Sebagian data tahun ajaran atau SIAKAD sedang terganggu. Anda tetap
          dapat mengisi seluruh kolom surat secara manual.
        </AlertDescription>
      </Alert>

      <Alert
        v-if="editor.formError.value"
        variant="destructive"
        role="alert"
      >
        <AlertDescription>{{ editor.formError.value }}</AlertDescription>
      </Alert>

      <template v-if="editor.letter.value">
        <Alert
          v-if="editor.letter.value.voidReason"
          variant="destructive"
        >
          <AlertDescription>
            Alasan Pembatalan: {{ editor.letter.value.voidReason }}
          </AlertDescription>
        </Alert>
        <ActionTrail
          :actions="[
            [
              'Dibuat',
              editor.letter.value.createdByName,
              editor.letter.value.createdAt,
            ],
            [
              'Diterbitkan',
              editor.letter.value.issuedByName,
              editor.letter.value.issuedAt,
            ],
            [
              'Dibatalkan',
              editor.letter.value.voidedByName,
              editor.letter.value.voidedAt,
            ],
          ]"
        />
      </template>

      <div class="grid gap-4 xl:grid-cols-2">
        <div class="space-y-4">
          <OutgoingMetadataFields
            :form="editor.form"
            :active-categories="editor.activeCategories.value"
            :active-templates="editor.activeTemplates.value"
            :disabled="!editor.isEditable.value || editor.isSaving.value"
            :category-disabled="
              !editor.isEditable.value ||
              editor.isCategoryLocked.value ||
              editor.isSaving.value
            "
            @template-change="editor.handleTemplateChange"
            @category-change="editor.handleCategoryChange"
            @layout-change="editor.handleLayoutChange"
            @letter-date-change="editor.handleLetterDateChange"
            @hijri-date-input="editor.handleHijriDateInput"
            @update-text="updateTextField"
            @update-toggle="updateToggleField"
          />

          <OutgoingContentSection
            v-model:recipient-html="editor.form.recipientHtml"
            v-model:body-html="editor.form.bodyHtml"
            v-model:decree-sections="editor.form.decreeSections"
            v-model:appendix-title="editor.form.appendixTitle"
            v-model:appendix-html="editor.form.appendixHtml"
            :layout-type="editor.form.layoutType"
            :show-recipient-block="editor.form.showRecipientBlock"
            :has-appendix="editor.form.hasAppendix"
            :picker-key="editor.letterId.value ?? 'new'"
            :is-editable="editor.isEditable.value"
            :is-saving="editor.isSaving.value"
            :active-entity-source="editor.activeEntitySource.value"
            :active-placeholders="editor.activePlaceholders.value"
            @apply-student="editor.handleApplyStudent"
            @apply-employee="editor.handleApplyEmployee"
            @apply-employees-table="editor.handleApplyEmployeesTable"
            @picker-degraded="(val) => (editor.pickerDegraded.value = val)"
          />

          <OutgoingSignerSection
            :signer-id="editor.form.signerId"
            :use-digital-signature="editor.form.useDigitalSignature"
            :use-digital-stamp="editor.form.useDigitalStamp"
            :notes="editor.form.notes"
            :active-signers="editor.activeSigners.value"
            :is-new-mode="editor.isNewMode.value"
            :is-editable="editor.isEditable.value"
            :is-saving="editor.isSaving.value"
            :can-create="editor.canCreate.value"
            :can-sign-digital="editor.canSignDigital.value"
            @signer-change="editor.handleSignerChange"
            @update:use-digital-signature="
              (val) => (editor.form.useDigitalSignature = val)
            "
            @update:use-digital-stamp="
              (val) => (editor.form.useDigitalStamp = val)
            "
            @update:notes="(val) => (editor.form.notes = val)"
            @save="(issue) => void editor.handleSave(issue)"
          />
        </div>

        <OutgoingPreviewPane
          :form="editor.form"
          :is-new-mode="editor.isNewMode.value"
          :letter="editor.letter.value"
          :letterhead="editor.previewLetterhead.value"
          :signer="editor.previewSigner.value"
          :asset-urls="editor.assetUrls.value"
        />
      </div>
    </template>
  </PageCard>
</template>
