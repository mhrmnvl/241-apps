<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import AuthenticatedAssetImage from '@/shared/components/AuthenticatedAssetImage.vue'
import type { LetterDetail } from '../types'
import { splitParagraphs } from '../utils/letterTemplates'

const props = defineProps<{
  letter: LetterDetail
}>()

const addressLines = computed(() =>
  splitParagraphs(props.letter.letterhead.addressLines),
)
</script>

<template>
  <header class="space-y-4">
    <div
      v-if="letter.status === 'VOID'"
      class="rounded border border-destructive px-3 py-1.5 text-center text-xs font-bold uppercase tracking-wider text-destructive"
    >
      SURAT DIBATALKAN (VOID){{
        letter.voidReason ? ` · ${letter.voidReason}` : ''
      }}
    </div>

    <div class="kop-border flex items-center gap-4 pb-3">
      <div
        v-if="letter.letterhead.logoAttachmentId"
        class="flex w-16 shrink-0 items-center justify-center"
      >
        <AuthenticatedAssetImage
          :attachment-id="letter.letterhead.logoAttachmentId"
          :alt="letter.letterhead.institutionTitle"
          img-class="max-h-16 w-auto object-contain"
        />
      </div>
      <div class="min-w-0 flex-1 text-center">
        <p
          dir="rtl"
          class="text-base font-bold leading-snug"
        >
          {{ letter.letterhead.arabicInstitutionName }}
        </p>
        <h1 class="text-base font-bold uppercase tracking-wide">
          {{ letter.letterhead.institutionTitle }}
        </h1>
        <p
          v-for="(line, idx) in addressLines"
          :key="idx"
          class="text-xs leading-tight"
        >
          {{ line }}
        </p>
        <p
          v-if="letter.letterhead.phone || letter.letterhead.email"
          class="text-xs leading-tight"
        >
          {{
            [
              letter.letterhead.phone
                ? `Telp. ${letter.letterhead.phone}`
                : null,
              letter.letterhead.email
                ? `Email: ${letter.letterhead.email}`
                : null,
            ]
              .filter(Boolean)
              .join(' · ')
          }}
        </p>
        <p
          v-if="letter.letterhead.accreditationBar"
          class="mt-1 text-xs font-semibold tracking-wide"
        >
          {{ letter.letterhead.accreditationBar }}
        </p>
      </div>
    </div>

    <div class="flex flex-wrap items-start justify-between gap-4 text-sm">
      <table class="border-collapse text-left">
        <tbody>
          <tr>
            <td class="pr-3 align-top font-medium">Nomor</td>
            <td class="pr-2 align-top">:</td>
            <td class="align-top font-semibold tabular-nums">
              {{ letter.letterNumber ?? 'Draf (Belum Bernomor)' }}
            </td>
          </tr>
          <tr>
            <td class="pr-3 align-top font-medium">Lampiran</td>
            <td class="pr-2 align-top">:</td>
            <td class="align-top">{{ letter.attachmentLabel || '-' }}</td>
          </tr>
          <tr>
            <td class="pr-3 align-top font-medium">Perihal</td>
            <td class="pr-2 align-top">:</td>
            <td class="align-top font-semibold">{{ letter.subject }}</td>
          </tr>
        </tbody>
      </table>

      <p class="text-right">
        {{ letter.city }}, {{ formatDate(letter.letterDate, 'long') }}
      </p>
    </div>

    <div
      v-if="letter.recipientName || letter.recipientAddress"
      class="text-sm leading-snug"
    >
      <p>Kepada Yth.</p>
      <p class="font-semibold">{{ letter.recipientName || '-' }}</p>
      <p v-if="letter.recipientAddress">di {{ letter.recipientAddress }}</p>
    </div>
  </header>
</template>

<style scoped>
.kop-border {
  border-bottom: 3px double currentColor;
}
</style>
