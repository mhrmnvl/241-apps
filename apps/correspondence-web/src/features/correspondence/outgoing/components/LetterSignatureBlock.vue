<script setup lang="ts">
import { computed } from 'vue'
import type { LetterLayoutType } from '@/features/correspondence/templates/types'
import type { LetterPrintAssetUrls, LetterPrintSigner } from '../types'

const props = defineProps<{
  layoutType: LetterLayoutType
  city: string
  formattedGregorianDate: string
  showHijriDate: boolean
  resolvedHijriDate: string
  signer?: LetterPrintSigner | null
  useDigitalSignature: boolean
  useDigitalStamp: boolean
  assetUrls?: LetterPrintAssetUrls
}>()

const showSignatureImage = computed(
  () =>
    Boolean(props.useDigitalSignature) &&
    Boolean(props.assetUrls?.signatureUrl),
)
const showStampImage = computed(
  () => Boolean(props.useDigitalStamp) && Boolean(props.assetUrls?.stampUrl),
)
</script>

<template>
  <div class="letter-signature-wrap">
    <div class="letter-signature-block">
      <template v-if="layoutType === 'DECREE'">
        <p class="letter-decree-place">Ditetapkan di {{ city }}</p>
        <p class="letter-decree-date">
          Pada tanggal {{ formattedGregorianDate }}
        </p>
        <p
          v-if="showHijriDate && resolvedHijriDate"
          class="letter-hijri-date"
        >
          {{ resolvedHijriDate }}
        </p>
      </template>
      <p class="letter-signer-title">
        {{ signer?.title || 'Kepala Madrasah' }}
      </p>

      <div class="letter-sign-box">
        <img
          v-if="showStampImage"
          :src="assetUrls?.stampUrl ?? undefined"
          alt="Stempel madrasah"
          data-testid="digital-stamp-image"
          class="letter-stamp-img"
        />
        <img
          v-if="showSignatureImage"
          :src="assetUrls?.signatureUrl ?? undefined"
          alt="Tanda tangan digital"
          data-testid="digital-signature-image"
          class="letter-signature-img"
        />
      </div>

      <p class="letter-signer-name">
        {{ signer?.name || '________________________' }}
      </p>
      <p
        v-if="signer?.nip"
        class="letter-signer-nip tabular-nums"
      >
        NIP/NIY. {{ signer.nip }}
      </p>
    </div>
  </div>
</template>
