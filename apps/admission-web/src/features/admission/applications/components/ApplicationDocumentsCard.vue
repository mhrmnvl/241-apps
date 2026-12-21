<script setup lang="ts">
import { Check, Eye, X } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { computed } from 'vue'
import { standardDocumentFileName } from '@/shared/format'
import {
  DOCUMENT_STATUS_LABELS,
  DOCUMENT_STATUS_VARIANTS,
} from '../../shared/constants'
import type { PreviewableFile } from '../../shared/types'
import type { ApplicationReviewDto } from '../types'

const props = defineProps<{
  application: ApplicationReviewDto
  canReviewDocs: boolean
  acting: boolean
}>()

const emit = defineEmits<{
  preview: [file: PreviewableFile]
  approveDoc: [docId: string]
  rejectDoc: [docId: string]
}>()

const rows = computed(() =>
  props.application.documentTypes.map((docType) => ({
    docType,
    doc:
      props.application.documents.find(
        (item) => item.documentTypeId === docType.id,
      ) ?? null,
  })),
)
</script>

<template>
  <Card
    gap="none"
    class="overflow-hidden"
  >
    <CardHeader standard>
      <CardTitle size="md">Berkas Pendaftaran</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <ul class="divide-y text-control">
        <li
          v-for="{ docType, doc } in rows"
          :key="docType.id"
          class="flex flex-wrap items-center justify-between gap-3 py-3"
        >
          <div class="min-w-0 space-y-1">
            <p class="font-medium">{{ docType.name }}</p>
            <div class="flex flex-wrap items-center gap-2">
              <Badge
                :variant="
                  doc?.file ? DOCUMENT_STATUS_VARIANTS[doc.status] : 'outline'
                "
              >
                {{
                  doc?.file
                    ? DOCUMENT_STATUS_LABELS[doc.status]
                    : 'Belum diunggah'
                }}
              </Badge>
              <span
                v-if="doc?.note"
                class="text-xs text-destructive"
              >
                {{ doc.note }}
              </span>
            </div>
          </div>

          <div
            v-if="doc?.file"
            class="flex flex-wrap gap-2"
          >
            <Button
              variant="outline"
              size="sm"
              @click="
                emit('preview', {
                  ...doc.file,
                  originalName: standardDocumentFileName(
                    docType.name,
                    application.fullName,
                    doc.file.originalName,
                  ),
                })
              "
            >
              <Eye class="size-3.5" />
              Lihat
            </Button>
            <Button
              v-if="canReviewDocs && doc.status !== 'APPROVED'"
              size="sm"
              :disabled="acting"
              @click="emit('approveDoc', doc.id)"
            >
              <Check class="size-3.5" />
              Setujui
            </Button>
            <Button
              v-if="canReviewDocs && doc.status !== 'REJECTED'"
              variant="destructive"
              size="sm"
              :disabled="acting"
              @click="emit('rejectDoc', doc.id)"
            >
              <X class="size-3.5" />
              Tolak
            </Button>
          </div>
        </li>
      </ul>
    </CardContent>
  </Card>
</template>
