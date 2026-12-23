<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import AuthenticatedAssetImage from '@/shared/components/AuthenticatedAssetImage.vue'
import type { LetterDetail } from '../types'

const props = defineProps<{
  letter: LetterDetail
}>()

const primarySigner = computed(
  () => props.letter.signers.find((s) => s.position === 'PRIMARY') ?? null,
)

const secondarySigner = computed(
  () => props.letter.signers.find((s) => s.position === 'SECONDARY') ?? null,
)
</script>

<template>
  <footer class="space-y-6 pt-4 text-sm">
    <div
      v-if="letter.includeStudentSignature || letter.includeParentSignature"
      class="grid grid-cols-2 gap-6 text-center"
    >
      <div
        v-if="letter.includeParentSignature"
        data-testid="parent-signature-block"
      >
        <p>Mengetahui,</p>
        <p>Orang Tua / Wali Santri</p>
        <div class="h-16" />
        <p class="font-semibold underline underline-offset-4">
          {{ letter.parentName || '________________________' }}
        </p>
      </div>
      <div v-else />

      <div
        v-if="letter.includeStudentSignature"
        data-testid="student-signature-block"
      >
        <p>{{ letter.city }}, {{ formatDate(letter.letterDate, 'long') }}</p>
        <p>Yang Membuat Pernyataan,</p>
        <div class="h-16" />
        <p class="font-semibold underline underline-offset-4">
          {{ letter.studentName || '________________________' }}
        </p>
      </div>
    </div>

    <div
      v-if="primarySigner || secondarySigner"
      class="grid grid-cols-2 gap-6 text-center"
    >
      <div v-if="secondarySigner">
        <p>Mengetahui,</p>
        <p>{{ secondarySigner.title }}</p>
        <div class="flex h-20 items-center justify-center">
          <AuthenticatedAssetImage
            v-if="
              letter.useDigitalSignature &&
              secondarySigner.signatureAttachmentId
            "
            :attachment-id="secondarySigner.signatureAttachmentId"
            :alt="`Tanda tangan ${secondarySigner.name}`"
            img-class="max-h-16 w-auto object-contain"
          />
        </div>
        <p class="font-semibold underline underline-offset-4">
          {{ secondarySigner.name }}
        </p>
        <p
          v-if="secondarySigner.nip"
          class="text-xs tabular-nums"
        >
          NIP {{ secondarySigner.nip }}
        </p>
      </div>
      <div v-else />

      <div
        v-if="primarySigner"
        class="relative"
      >
        <p>{{ letter.city }}, {{ formatDate(letter.letterDate, 'long') }}</p>
        <p>{{ primarySigner.title }}</p>
        <div class="relative flex h-20 items-center justify-center">
          <AuthenticatedAssetImage
            v-if="letter.useDigitalStamp && letter.letterhead.stampAttachmentId"
            :attachment-id="letter.letterhead.stampAttachmentId"
            alt="Stempel Madrasah"
            img-class="pointer-events-none absolute left-4 max-h-20 w-auto object-contain opacity-85"
          />
          <AuthenticatedAssetImage
            v-if="
              letter.useDigitalSignature && primarySigner.signatureAttachmentId
            "
            :attachment-id="primarySigner.signatureAttachmentId"
            :alt="`Tanda tangan ${primarySigner.name}`"
            img-class="relative max-h-16 w-auto object-contain"
          />
        </div>
        <p class="font-semibold underline underline-offset-4">
          {{ primarySigner.name }}
        </p>
        <p
          v-if="primarySigner.nip"
          class="text-xs tabular-nums"
        >
          NIP {{ primarySigner.nip }}
        </p>
      </div>
    </div>
  </footer>
</template>
