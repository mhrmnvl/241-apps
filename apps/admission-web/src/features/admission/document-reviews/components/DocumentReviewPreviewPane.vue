<script setup lang="ts">
import { Check, Download, Expand, X } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { toRef } from 'vue'
import { standardDocumentFileName } from '@/shared/format'
import type { PreviewableFile } from '../../shared/types'
import { useInlineFilePreview } from '../composables/useInlineFilePreview'
import type { ReviewDocumentSlotDto } from '../types'

const props = defineProps<{
  applicantName: string
  activeSlot: ReviewDocumentSlotDto | null
  editable: boolean
  acting: boolean
}>()

const emit = defineEmits<{
  expand: [file: PreviewableFile]
  approve: [slot: ReviewDocumentSlotDto]
  reject: [slot: ReviewDocumentSlotDto]
}>()

const {
  inlineUrl,
  inlineLoading,
  inlineError,
  inlineKind,
  loadInlinePreview,
  downloadActiveFile,
} = useInlineFilePreview(
  toRef(props, 'activeSlot'),
  toRef(props, 'applicantName'),
)
</script>

<template>
  <Card
    gap="none"
    class="hidden h-full lg:col-span-7 lg:flex lg:flex-col"
  >
    <CardHeader standard>
      <div class="min-w-0 flex-1 pr-2">
        <CardTitle
          size="md"
          class="truncate"
        >
          {{ activeSlot?.name ?? 'Pratinjau Dokumen' }}
        </CardTitle>
        <p
          v-if="activeSlot?.document?.file"
          class="mt-0.5 truncate text-xs text-muted-foreground"
        >
          {{
            standardDocumentFileName(
              activeSlot.name,
              applicantName,
              activeSlot.document.file.originalName,
            )
          }}
        </p>
        <p
          v-else
          class="mt-0.5 text-xs text-muted-foreground"
        >
          Belum ada dokumen yang diunggah
        </p>
      </div>

      <div
        v-if="activeSlot?.document?.file"
        class="flex shrink-0 items-center gap-1.5"
      >
        <Button
          variant="outline"
          size="sm"
          title="Unduh berkas"
          @click="downloadActiveFile"
        >
          <Download class="size-3.5" />
          <span class="sr-only sm:not-sr-only sm:ml-1">Unduh</span>
        </Button>
        <Button
          variant="outline"
          size="sm"
          title="Perbesar berkas"
          @click="emit('expand', activeSlot.document.file)"
        >
          <Expand class="size-3.5" />
          <span class="sr-only sm:not-sr-only sm:ml-1">Perbesar</span>
        </Button>

        <template v-if="editable">
          <span
            class="mx-1 h-4 w-px bg-border"
            aria-hidden="true"
          />
          <Button
            v-if="activeSlot.document.status !== 'REJECTED'"
            variant="outline"
            size="sm"
            class="border-destructive/40 text-destructive hover:bg-destructive/10"
            :disabled="acting"
            @click="emit('reject', activeSlot)"
          >
            <X class="size-3.5" />
            Tolak
          </Button>
          <Button
            v-if="activeSlot.document.status !== 'APPROVED'"
            size="sm"
            :disabled="acting"
            @click="emit('approve', activeSlot)"
          >
            <Check class="size-3.5" />
            Setujui
          </Button>
        </template>
      </div>
    </CardHeader>

    <CardContent
      variant="standard"
      class="flex min-h-80 flex-1 flex-col"
    >
      <div
        v-if="activeSlot?.document?.note"
        class="mb-3 shrink-0 rounded-lg border border-destructive/20 bg-destructive/10 p-2.5 text-xs text-destructive"
      >
        Catatan penolakan: {{ activeSlot.document.note }}
      </div>

      <div
        class="flex min-h-72 flex-1 flex-col items-center justify-center overflow-hidden rounded-lg border bg-muted/20"
      >
        <p
          v-if="inlineLoading"
          class="py-16 text-center text-control text-muted-foreground"
        >
          Memuat pratinjau…
        </p>
        <div
          v-else-if="inlineError"
          class="space-y-2 p-6 text-center"
        >
          <p class="text-control text-destructive">{{ inlineError }}</p>
          <Button
            variant="outline"
            size="sm"
            @click="loadInlinePreview"
          >
            Coba lagi
          </Button>
        </div>
        <template v-else-if="activeSlot?.document?.file">
          <img
            v-if="inlineKind === 'image' && inlineUrl"
            :src="inlineUrl"
            :alt="activeSlot.name"
            class="max-h-96 w-full object-contain p-2"
          />
          <iframe
            v-else-if="inlineKind === 'pdf' && inlineUrl"
            :src="inlineUrl"
            :title="activeSlot.name"
            class="h-96 w-full border-0"
          />
          <div
            v-else
            class="space-y-2 p-6 text-center"
          >
            <p class="text-sm text-muted-foreground">
              Pratinjau tidak tersedia untuk jenis berkas ini.
            </p>
            <Button
              variant="outline"
              size="sm"
              @click="downloadActiveFile"
            >
              Unduh berkas
            </Button>
          </div>
        </template>
        <p
          v-else
          class="py-16 text-sm text-muted-foreground"
        >
          Belum ada berkas untuk ditampilkan.
        </p>
      </div>
    </CardContent>
  </Card>
</template>
