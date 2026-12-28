<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { Eye, FileText, Info, TriangleAlert } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import { standardDocumentFileName } from '@/shared/format'
import {
  DOCUMENT_STATUS_LABELS,
  DOCUMENT_STATUS_VARIANTS,
} from '../../shared/constants'
import type { DocumentReviewDto, ReviewDocumentSlotDto } from '../types'

defineProps<{
  review: DocumentReviewDto
  activeSlotId: string | null
  editable: boolean
  acting: boolean
}>()

const emit = defineEmits<{
  select: [slot: ReviewDocumentSlotDto]
  openDetail: [applicationId: string]
  openFile: [slot: ReviewDocumentSlotDto]
  approve: [slot: ReviewDocumentSlotDto]
  reject: [slot: ReviewDocumentSlotDto]
}>()
</script>

<template>
  <Card
    gap="none"
    class="h-full lg:col-span-5"
  >
    <div class="shrink-0 space-y-2 border-b bg-muted/10 p-4">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <h2 class="truncate text-control font-semibold text-foreground">
          {{ review.applicantName }}
        </h2>
        <button
          type="button"
          data-test="open-detail"
          class="shrink-0 text-xs font-medium text-primary underline-offset-4 hover:underline"
          @click="emit('openDetail', review.applicationId)"
        >
          Lihat detail
        </button>
      </div>
      <div
        class="flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs text-muted-foreground"
      >
        <span>{{ review.registrationNumber }}</span>
        <span>·</span>
        <span>{{ review.waveName }}</span>
        <template v-if="review.submittedAt">
          <span>·</span>
          <span>Dikirim {{ formatDate(review.submittedAt, 'long') }}</span>
        </template>
      </div>
    </div>

    <div
      v-if="review.readOnly || review.revisionNote"
      class="shrink-0 space-y-3 border-b bg-muted/5 p-3"
    >
      <Alert v-if="review.readOnly">
        <Info class="size-4 text-muted-foreground" />
        <AlertTitle class="text-xs font-medium">Mode Hanya Baca</AlertTitle>
        <AlertDescription class="text-xs leading-relaxed text-muted-foreground">
          Pendaftaran ini sudah tidak menunggu pemeriksaan, sehingga keputusan
          berkas tidak bisa diubah.
        </AlertDescription>
      </Alert>

      <Alert
        v-if="review.revisionNote"
        variant="destructive"
      >
        <TriangleAlert class="size-4" />
        <AlertTitle class="text-xs font-medium">
          Catatan Revisi Sebelumnya
        </AlertTitle>
        <AlertDescription class="whitespace-pre-line text-xs leading-relaxed">
          {{ review.revisionNote }}
        </AlertDescription>
      </Alert>
    </div>

    <CardContent
      variant="flush"
      class="flex-1 overflow-y-auto"
    >
      <ul class="divide-y">
        <li
          v-for="item in review.slots"
          :key="item.documentTypeId"
          class="cursor-pointer space-y-2 p-3 transition-colors hover:bg-muted/30"
          :class="activeSlotId === item.documentTypeId ? 'bg-primary/5' : ''"
          @click="emit('select', item)"
        >
          <div class="flex items-start gap-3">
            <div
              class="mt-0.5 flex size-9 shrink-0 items-center justify-center rounded-md border"
              :class="
                item.document
                  ? activeSlotId === item.documentTypeId
                    ? 'border-primary/40 bg-primary/10 text-primary'
                    : 'border-border bg-muted/40 text-foreground'
                  : 'border-dashed border-muted-foreground/30 bg-muted/10 text-muted-foreground/40'
              "
            >
              <FileText class="size-4" />
            </div>

            <div class="min-w-0 flex-1">
              <div
                class="flex flex-wrap items-baseline justify-between gap-x-2 gap-y-1"
              >
                <p
                  class="truncate text-control font-medium"
                  :class="
                    activeSlotId === item.documentTypeId
                      ? 'text-primary'
                      : 'text-foreground'
                  "
                >
                  {{ item.name }}
                </p>

                <Badge
                  v-if="item.document && item.document.status !== 'PENDING'"
                  :variant="DOCUMENT_STATUS_VARIANTS[item.document.status]"
                >
                  {{ DOCUMENT_STATUS_LABELS[item.document.status] }}
                </Badge>
                <Badge
                  v-else-if="!item.document"
                  variant="outline"
                >
                  Belum diunggah
                </Badge>
              </div>

              <div class="mt-1 flex items-center justify-between gap-2">
                <p
                  v-if="item.document"
                  class="truncate text-xs text-muted-foreground"
                >
                  {{
                    standardDocumentFileName(
                      item.name,
                      review.applicantName,
                      item.document.file.originalName,
                    )
                  }}
                </p>
                <p
                  v-else
                  class="text-xs italic text-muted-foreground"
                >
                  Belum ada berkas
                </p>

                <button
                  v-if="item.document"
                  type="button"
                  data-test="open-file"
                  class="ml-auto inline-flex shrink-0 items-center gap-1 rounded px-1.5 py-0.5 text-xs font-medium text-primary hover:bg-primary/10 lg:hidden"
                  @click.stop="emit('openFile', item)"
                >
                  <Eye class="size-3.5" />
                  Lihat berkas
                </button>
              </div>
            </div>
          </div>

          <div
            v-if="item.document?.note"
            class="ml-12 rounded-md border border-destructive/20 bg-destructive-soft px-2.5 py-1.5 text-xs text-destructive"
          >
            Catatan: {{ item.document.note }}
          </div>

          <div
            v-if="editable && item.document"
            class="flex flex-wrap gap-2 pt-1 lg:hidden"
            @click.stop
          >
            <Button
              v-if="item.document.status !== 'REJECTED'"
              variant="destructive"
              size="sm"
              class="flex-1 sm:flex-none"
              data-test="reject"
              :disabled="acting"
              @click="emit('reject', item)"
            >
              Tolak
            </Button>
            <Button
              v-if="item.document.status !== 'APPROVED'"
              size="sm"
              class="flex-1 sm:flex-none"
              data-test="approve"
              :disabled="acting"
              @click="emit('approve', item)"
            >
              Setujui
            </Button>
          </div>
        </li>
      </ul>
    </CardContent>
  </Card>
</template>
