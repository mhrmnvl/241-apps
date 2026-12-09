<script setup lang="ts">
import type {
  LetterPrintAssetUrls,
  LetterPrintLetterhead,
  LetterPrintSigner,
  OutgoingEditorForm,
  OutgoingLetter,
} from '../types'
import LetterPrintDocument from './LetterPrintDocument.vue'

defineProps<{
  form: OutgoingEditorForm
  isNewMode: boolean
  letter: OutgoingLetter | undefined
  letterhead: LetterPrintLetterhead
  signer: LetterPrintSigner | null
  assetUrls: LetterPrintAssetUrls
}>()
</script>

<template>
  <div class="space-y-2">
    <div class="flex items-center justify-between">
      <p class="text-control font-semibold text-foreground">
        Pratinjau Dokumen A4
      </p>
      <span class="text-control text-muted-foreground tabular-nums">
        {{
          isNewMode
            ? 'Nomor Otomatis Saat Terbit'
            : letter?.letterNumber || 'Nomor Otomatis Saat Terbit'
        }}
      </span>
    </div>
    <div class="overflow-x-auto rounded-md border bg-muted/30 p-3">
      <LetterPrintDocument
        :layout-type="form.layoutType"
        :status="isNewMode ? 'DRAFT' : (letter?.status ?? 'DRAFT')"
        :letter-number="isNewMode ? null : (letter?.letterNumber ?? null)"
        :letter-date="form.letterDate"
        :hijri-date-text="form.hijriDateText"
        :city="form.city"
        :subject="form.subject"
        :recipient-summary="form.recipientSummary"
        :attachment-label="form.attachmentLabel"
        :show-recipient-block="form.showRecipientBlock"
        :recipient-html="form.recipientHtml"
        :show-basmalah="form.showBasmalah"
        :show-hijri-date="form.showHijriDate"
        :show-closing-motto="form.showClosingMotto"
        :body-html="form.bodyHtml"
        :decree-sections="form.decreeSections"
        :has-appendix="form.hasAppendix"
        :appendix-title="form.appendixTitle"
        :appendix-html="form.appendixHtml"
        :use-digital-signature="form.useDigitalSignature"
        :use-digital-stamp="form.useDigitalStamp"
        :letterhead="letterhead"
        :signer="signer"
        :asset-urls="assetUrls"
      />
    </div>
  </div>
</template>
