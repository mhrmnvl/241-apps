<script setup lang="ts">
import { formatBytes } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import AuthenticatedAssetImage from '@/shared/components/AuthenticatedAssetImage.vue'
import type { LetterAttachment } from '../types'

const props = defineProps<{
  attachments: readonly LetterAttachment[]
}>()

const printable = computed(() =>
  props.attachments
    .filter((item) => item.includeInPrint)
    .slice()
    .sort((a, b) => a.sortOrder - b.sortOrder),
)

const imageAttachments = computed(() =>
  printable.value.filter((item) =>
    item.attachment.mimeType.startsWith('image/'),
  ),
)

const fileAttachments = computed(() =>
  printable.value.filter(
    (item) => !item.attachment.mimeType.startsWith('image/'),
  ),
)
</script>

<template>
  <section
    v-if="printable.length > 0"
    data-testid="letter-evidence-appendix"
    class="letter-appendix-page letter-paper mx-auto mt-6 w-full max-w-[210mm] rounded-md border border-border bg-card p-6 text-card-foreground shadow-xs print:mt-0 print:rounded-none print:border-0 print:p-0 print:shadow-none"
  >
    <header class="border-b border-border pb-2">
      <h2 class="text-sm font-bold uppercase tracking-wider">
        Lampiran Bukti Pendukung
      </h2>
      <p class="text-xs text-muted-foreground">
        Dokumentasi dan berkas pendukung resmi yang disertakan pada cetakan
        surat.
      </p>
    </header>

    <div
      v-if="imageAttachments.length > 0"
      class="mt-4 grid gap-4 sm:grid-cols-2"
    >
      <figure
        v-for="(item, idx) in imageAttachments"
        :key="item.id"
        class="break-inside-avoid rounded border border-border p-3"
      >
        <div class="flex h-52 items-center justify-center overflow-hidden">
          <AuthenticatedAssetImage
            :attachment-id="item.attachment.id"
            :alt="item.label"
            img-class="max-h-52 w-auto object-contain"
            fallback-text="Gambar tidak tersedia"
          />
        </div>
        <figcaption class="mt-2 text-center text-xs font-medium">
          Lampiran {{ idx + 1 }}: {{ item.label }}
        </figcaption>
      </figure>
    </div>

    <div
      v-if="fileAttachments.length > 0"
      class="mt-4 space-y-2"
    >
      <h3 class="text-xs font-semibold uppercase tracking-wide">
        Daftar Dokumen Non-Gambar
      </h3>
      <table
        class="w-full border-collapse border border-border text-left text-xs"
      >
        <thead>
          <tr>
            <th class="w-10 border border-border px-2 py-1 text-center">No</th>
            <th class="border border-border px-2 py-1">Keterangan</th>
            <th class="border border-border px-2 py-1">Nama Berkas</th>
            <th class="border border-border px-2 py-1">Ukuran</th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="(item, idx) in fileAttachments"
            :key="item.id"
          >
            <td class="border border-border px-2 py-1 text-center tabular-nums">
              {{ idx + 1 }}
            </td>
            <td class="border border-border px-2 py-1 font-medium">
              {{ item.label }}
            </td>
            <td class="border border-border px-2 py-1">
              {{ item.attachment.originalName }}
            </td>
            <td class="border border-border px-2 py-1 tabular-nums">
              {{ formatBytes(item.attachment.sizeBytes) }}
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>
</template>

<style scoped>
@media print {
  .letter-appendix-page {
    page-break-before: always;
    break-before: page;
    background: #ffffff;
    color: #000000;
  }
}
</style>
