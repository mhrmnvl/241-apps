<script setup lang="ts">
import type { LetterDetail } from '../types'
import CounselingLetterEvidenceAppendix from './CounselingLetterEvidenceAppendix.vue'
import LetterPrintBody from './LetterPrintBody.vue'
import LetterPrintHeader from './LetterPrintHeader.vue'
import LetterPrintSignatures from './LetterPrintSignatures.vue'

defineProps<{
  letter: LetterDetail
}>()
</script>

<template>
  <div
    data-counseling-letter-print-root
    data-testid="counseling-letter-print-document"
    class="space-y-6 print:space-y-0"
  >
    <article
      class="letter-paper mx-auto w-full max-w-[210mm] space-y-6 rounded-md border border-border bg-card p-6 text-card-foreground shadow-xs print:rounded-none print:border-0 print:p-0 print:shadow-none"
    >
      <LetterPrintHeader :letter="letter" />
      <LetterPrintBody :letter="letter" />
      <LetterPrintSignatures :letter="letter" />
    </article>

    <CounselingLetterEvidenceAppendix :attachments="letter.attachments" />
  </div>
</template>

<style scoped>
@page {
  size: A4 portrait;
  margin: 15mm;
}

@media print {
  .letter-paper {
    max-width: none;
    background: #ffffff;
    color: #000000;
  }
}
</style>
