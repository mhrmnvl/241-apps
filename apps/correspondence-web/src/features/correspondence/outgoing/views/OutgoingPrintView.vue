<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Download } from '@lucide/vue'
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import LetterPrintDocument from '../components/LetterPrintDocument.vue'
import OutgoingPrintToolbar from '../components/OutgoingPrintToolbar.vue'
import { useOutgoingPrintData } from '../composables/useOutgoingPrintData'

const route = useRoute()
const router = useRouter()

const letterId = computed(() =>
  typeof route.params.id === 'string' ? route.params.id : '',
)

const {
  letter,
  isPending,
  isError,
  refetch,
  resolvedLetterhead,
  resolvedSigner,
  assetUrls,
  hasFailedParts,
  reloadFailedParts,
  downloadArchive,
} = useOutgoingPrintData(letterId)

useBreadcrumbs(() => {
  if (!letter.value) return null
  const trail = route.meta.breadcrumbs ?? []
  const label = letter.value.letterNumber || letter.value.subject || 'Cetak'
  return [...trail.slice(0, -1), { title: label }]
})

function triggerPrint(): void {
  window.print()
}

function goBack(): void {
  if (letterId.value) {
    void router.push(`/outgoing/${letterId.value}`)
    return
  }
  void router.push('/outgoing')
}
</script>

<template>
  <div class="space-y-4 px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <OutgoingPrintToolbar
      :letter="letter"
      @back="goBack"
      @print="triggerPrint"
      @download-archive="(item) => void downloadArchive(item)"
    />

    <ServiceUnavailable
      v-if="hasFailedParts"
      class="no-print"
      data-testid="letter-parts-failed"
      subject="Kop, cap, atau tanda tangan surat"
      message="Surat di bawah ini belum lengkap. Muat ulang dulu sebelum mencetak."
      :retry="reloadFailedParts"
    />

    <div
      v-if="isPending"
      class="no-print space-y-3"
    >
      <Skeleton class="h-12 w-full" />
      <Skeleton class="h-96 w-full" />
    </div>

    <ServiceUnavailable
      v-else-if="isError || !letter"
      class="no-print"
      subject="Dokumen surat"
      message="Data surat keluar tidak ditemukan atau gagal diambil."
      :retry="() => void refetch()"
    />

    <Alert
      v-else-if="letter.mode === 'EXTERNAL_UPLOAD'"
      class="no-print"
    >
      <AlertTitle>Surat Arsip Eksternal</AlertTitle>
      <AlertDescription
        class="flex flex-wrap items-center justify-between gap-2"
      >
        <span>
          Surat ini dicatat dari dokumen luar aplikasi. Gunakan tombol unduh
          berkas arsip untuk membuka salinan PDF atau gambar aslinya.
        </span>
        <Button
          v-if="letter.archiveFileStorageKey"
          type="button"
          variant="outline"
          @click="() => letter && void downloadArchive(letter)"
        >
          <Download aria-hidden="true" />
          Unduh Berkas Arsip
        </Button>
      </AlertDescription>
    </Alert>

    <Alert
      v-else-if="letter.mode === 'RESERVED_ONLY'"
      data-testid="reserved-only-print-alert"
      class="no-print"
    >
      <AlertTitle>Surat Reservasi Nomor Belum Dilengkapi</AlertTitle>
      <AlertDescription
        class="flex flex-wrap items-center justify-between gap-2"
      >
        <span>
          Nomor surat ini masih berupa reservasi dan belum memiliki isi surat
          atau arsip eksternal. Lengkapi surat terlebih dahulu sebelum mencetak.
        </span>
        <Button
          type="button"
          variant="outline"
          data-testid="open-reserved-editor-button"
          @click="goBack"
        >
          Lengkapi Surat
        </Button>
      </AlertDescription>
    </Alert>

    <LetterPrintDocument
      v-else
      :layout-type="letter.layoutType"
      :status="letter.status"
      :letter-number="letter.letterNumber"
      :letter-date="letter.letterDate"
      :hijri-date-text="letter.hijriDateText"
      :city="letter.city"
      :subject="letter.subject"
      :recipient-summary="letter.recipientSummary"
      :attachment-label="letter.attachmentLabel"
      :show-recipient-block="letter.showRecipientBlock"
      :recipient-html="letter.recipientHtml"
      :show-basmalah="letter.showBasmalah"
      :show-hijri-date="letter.showHijriDate"
      :show-closing-motto="letter.showClosingMotto"
      :body-html="letter.bodyHtml"
      :decree-sections="letter.decreeSections"
      :has-appendix="letter.hasAppendix"
      :appendix-title="letter.appendixTitle"
      :appendix-html="letter.appendixHtml"
      :use-digital-signature="letter.useDigitalSignature"
      :use-digital-stamp="letter.useDigitalStamp"
      :letterhead="resolvedLetterhead"
      :signer="resolvedSigner"
      :asset-urls="assetUrls"
    />
  </div>
</template>
