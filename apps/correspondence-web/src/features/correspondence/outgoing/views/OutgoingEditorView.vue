<script setup lang="ts">
import { AlertTriangle, RefreshCw } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardContent, CardFooter } from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import OutgoingContentSection from '../components/OutgoingContentSection.vue'
import OutgoingEditorHeader from '../components/OutgoingEditorHeader.vue'
import OutgoingMetadataFields from '../components/OutgoingMetadataFields.vue'
import OutgoingPreviewPane from '../components/OutgoingPreviewPane.vue'
import OutgoingSignerSection from '../components/OutgoingSignerSection.vue'
import { useOutgoingEditorState } from '../composables/useOutgoingEditorState'
import type { MetadataTextField, MetadataToggleField } from '../types'

const editor = useOutgoingEditorState()

function updateTextField(field: MetadataTextField, value: string): void {
  editor.form[field] = value
}

function updateToggleField(field: MetadataToggleField, value: boolean): void {
  editor.form[field] = value
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <OutgoingEditorHeader
        :is-new-mode="editor.isNewMode.value"
        :is-editable="editor.isEditable.value"
        :is-frozen="editor.isFrozen.value"
        :can-create="editor.canCreate.value"
        :duplicating="editor.duplicateMutation.isPending.value"
        :letter="editor.letter.value"
        @back="editor.goBack"
        @print="editor.goPrint"
        @duplicate="() => void editor.handleDuplicate()"
        @download-archive="(item) => void editor.downloadArchive(item)"
      />

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <div
          v-if="!editor.isNewMode.value && editor.letterPending.value"
          class="space-y-3"
        >
          <Skeleton class="h-8 w-64" />
          <Skeleton class="h-40 w-full" />
        </div>

        <Alert
          v-else-if="!editor.isNewMode.value && editor.letterError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat surat keluar</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Data surat keluar tidak dapat dimuat.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void editor.refetchLetter()"
            >
              <RefreshCw aria-hidden="true" />
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <template v-else>
          <Alert
            v-if="editor.contextDegraded.value || editor.pickerDegraded.value"
            data-testid="lookup-degraded-alert"
            class="border-warning/30 bg-warning/10 text-warning"
          >
            <AlertTriangle class="size-4" />
            <AlertTitle>Mode konteks terbatas</AlertTitle>
            <AlertDescription>
              Sebagian data tahun ajaran atau SIAKAD sedang terganggu. Anda
              tetap dapat mengisi seluruh kolom surat secara manual.
            </AlertDescription>
          </Alert>

          <Alert
            v-if="editor.formError.value"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ editor.formError.value }}</AlertDescription>
          </Alert>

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
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
