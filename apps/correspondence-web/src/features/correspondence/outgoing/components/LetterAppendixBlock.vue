<script setup lang="ts">
import { computed } from 'vue'
import { sanitizeLetterHtml } from '../utils/sanitizeLetterHtml'

const props = defineProps<{
  letterNumber?: string | null
  formattedGregorianDate: string
  appendixTitle?: string | null
  appendixHtml?: string | null
}>()

const sanitizedAppendixHtml = computed(() =>
  sanitizeLetterHtml(props.appendixHtml),
)
</script>

<template>
  <section
    data-testid="letter-appendix"
    class="letter-appendix"
  >
    <div class="letter-appendix-header">
      <p class="letter-appendix-label">LAMPIRAN</p>
      <p
        v-if="letterNumber"
        class="letter-appendix-meta tabular-nums"
      >
        Nomor: {{ letterNumber }}
      </p>
      <p class="letter-appendix-meta">Tanggal: {{ formattedGregorianDate }}</p>
      <p
        v-if="appendixTitle"
        class="letter-appendix-title"
      >
        {{ appendixTitle }}
      </p>
    </div>

    <div class="letter-body">
      <!-- eslint-disable vue/no-v-html -- sanitized correspondence HTML -->
      <div v-html="sanitizedAppendixHtml" />
      <!-- eslint-enable vue/no-v-html -->
    </div>
  </section>
</template>
