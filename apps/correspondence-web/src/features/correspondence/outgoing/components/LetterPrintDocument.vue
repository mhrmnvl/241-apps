<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import type { DecreeSections } from '@/features/correspondence/templates/types'
import type {
  LetterPrintAssetUrls,
  LetterPrintLetterhead,
  LetterPrintSigner,
  OutgoingLetterStatus,
} from '../types'
import { letterHijriDate } from '../utils/hijriDate'
import { sanitizeLetterHtml } from '../utils/sanitizeLetterHtml'
import DecreeBodyBlock from './DecreeBodyBlock.vue'
import LetterAppendixBlock from './LetterAppendixBlock.vue'
import LetterheadBlock from './LetterheadBlock.vue'
import LetterSignatureBlock from './LetterSignatureBlock.vue'
import './letter-print.css'

const props = withDefaults(
  defineProps<{
    layoutType: 'FORMAL_LETTER' | 'DECREE'
    status?: OutgoingLetterStatus
    letterNumber?: string | null
    letterDate: string
    hijriDateText?: string | null
    city: string
    subject: string
    recipientSummary?: string | null
    attachmentLabel?: string
    showRecipientBlock?: boolean
    recipientHtml?: string | null
    showBasmalah?: boolean
    showHijriDate?: boolean
    showClosingMotto?: boolean
    bodyHtml?: string | null
    decreeSections?: DecreeSections | null
    hasAppendix?: boolean
    appendixTitle?: string | null
    appendixHtml?: string | null
    useDigitalSignature?: boolean
    useDigitalStamp?: boolean
    letterhead: LetterPrintLetterhead
    signer?: LetterPrintSigner | null
    assetUrls?: LetterPrintAssetUrls
  }>(),
  {
    attachmentLabel: '-',
    showRecipientBlock: false,
    showBasmalah: false,
    showHijriDate: true,
    showClosingMotto: true,
    hasAppendix: false,
    useDigitalSignature: false,
    useDigitalStamp: false,
  },
)

const resolvedLogoUrl = computed(() => props.assetUrls?.logoUrl ?? '/logo.webp')
const formattedGregorianDate = computed(() =>
  formatDate(props.letterDate, 'long'),
)
const resolvedHijriDate = computed(
  () => props.hijriDateText?.trim() || letterHijriDate(props.letterDate),
)
const sanitizedRecipientHtml = computed(() =>
  sanitizeLetterHtml(props.recipientHtml),
)
const sanitizedBodyHtml = computed(() => sanitizeLetterHtml(props.bodyHtml))
</script>

<template>
  <article
    class="letter-document"
    data-testid="letter-print-document"
  >
    <section class="letter-page">
      <img
        v-if="resolvedLogoUrl"
        :src="resolvedLogoUrl"
        alt=""
        aria-hidden="true"
        class="letter-watermark"
      />

      <LetterheadBlock
        :letterhead="letterhead"
        :logo-url="resolvedLogoUrl"
      />

      <div
        v-if="status === 'VOID'"
        class="letter-void-banner"
      >
        SURAT DIBATALKAN (VOID)
      </div>

      <div
        v-if="showBasmalah"
        class="letter-basmalah"
      >
        <img
          v-if="assetUrls?.basmalahUrl"
          :src="assetUrls.basmalahUrl"
          alt="Basmalah"
          class="letter-basmalah-img"
        />
        <p
          v-else
          dir="rtl"
          lang="ar"
          class="font-arabic letter-basmalah-text"
        >
          بِسْمِ اللَّهِ الرَّحْمَٰنِ الرَّحِيمِ
        </p>
      </div>

      <template v-if="layoutType === 'FORMAL_LETTER'">
        <div class="letter-meta-grid">
          <table class="letter-meta-table">
            <tbody>
              <tr>
                <td class="letter-meta-label">Nomor</td>
                <td class="letter-meta-colon">:</td>
                <td class="tabular-nums">
                  {{ letterNumber || '-' }}
                </td>
              </tr>
              <tr>
                <td class="letter-meta-label">Lampiran</td>
                <td class="letter-meta-colon">:</td>
                <td>{{ attachmentLabel || '-' }}</td>
              </tr>
              <tr>
                <td class="letter-meta-label">Perihal</td>
                <td class="letter-meta-colon">:</td>
                <td class="letter-meta-subject">{{ subject || '-' }}</td>
              </tr>
            </tbody>
          </table>

          <div class="letter-date-block">
            <p>{{ city }}, {{ formattedGregorianDate }}</p>
            <p
              v-if="showHijriDate && resolvedHijriDate"
              class="letter-hijri-date"
            >
              {{ resolvedHijriDate }}
            </p>
          </div>
        </div>

        <div
          v-if="showRecipientBlock && sanitizedRecipientHtml"
          class="letter-recipient"
        >
          <!-- eslint-disable vue/no-v-html -- sanitized correspondence HTML -->
          <div v-html="sanitizedRecipientHtml" />
          <!-- eslint-enable vue/no-v-html -->
        </div>

        <div class="letter-body">
          <!-- eslint-disable vue/no-v-html -- sanitized correspondence HTML -->
          <div v-html="sanitizedBodyHtml" />
          <!-- eslint-enable vue/no-v-html -->
        </div>
      </template>

      <DecreeBodyBlock
        v-else
        :letter-number="letterNumber"
        :subject="subject"
        :decree-sections="decreeSections"
      />

      <p
        v-if="showClosingMotto && letterhead.closingMottoArabic"
        dir="rtl"
        lang="ar"
        class="font-arabic letter-closing-motto"
      >
        {{ letterhead.closingMottoArabic }}
      </p>

      <LetterSignatureBlock
        :layout-type="layoutType"
        :city="city"
        :formatted-gregorian-date="formattedGregorianDate"
        :show-hijri-date="showHijriDate"
        :resolved-hijri-date="resolvedHijriDate"
        :signer="signer"
        :use-digital-signature="useDigitalSignature"
        :use-digital-stamp="useDigitalStamp"
        :asset-urls="assetUrls"
      />

      <div
        v-if="layoutType === 'DECREE' && decreeSections?.copies?.length"
        class="letter-copies"
      >
        <p class="letter-copies-title">Tembusan disampaikan kepada Yth.:</p>
        <ol class="letter-copies-list">
          <li
            v-for="(copyItem, index) in decreeSections.copies"
            :key="`copy-${index}`"
          >
            {{ copyItem }}
          </li>
        </ol>
      </div>
    </section>

    <LetterAppendixBlock
      v-if="hasAppendix"
      :letter-number="letterNumber"
      :formatted-gregorian-date="formattedGregorianDate"
      :appendix-title="appendixTitle"
      :appendix-html="appendixHtml"
    />
  </article>
</template>
