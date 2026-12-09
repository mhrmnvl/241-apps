<script setup lang="ts">
import { computed, ref } from 'vue'
import { FolderOpen, Upload } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { ACTIVITY_DOC_TYPE_LABELS } from '@/shared/labels'
import type {
  ActivityDocType,
  ActivityDocument,
  UploadActivityDocumentInput,
} from '../types'
import ActivityDocumentCard from './ActivityDocumentCard.vue'
import ActivityDocumentUploadDialog from './ActivityDocumentUploadDialog.vue'

const DOC_TYPE_ORDER: readonly ActivityDocType[] = [
  'PROPOSAL',
  'RUNDOWN',
  'ATTENDANCE_LIST',
  'MATERIAL',
  'RAB',
  'LPJ',
  'PHOTO',
  'LETTER',
  'OTHER',
]

const props = defineProps<{
  documents: readonly ActivityDocument[]
  canManage: boolean
  uploading?: boolean
  deleting?: boolean
  uploadDocument: (
    input: UploadActivityDocumentInput,
  ) => Promise<ActivityDocument>
}>()

const emit = defineEmits<{
  delete: [docId: string]
}>()

const uploadOpen = ref(false)

const groupedDocuments = computed(() =>
  DOC_TYPE_ORDER.map((docType) => ({
    docType,
    items: props.documents.filter((doc) => doc.docType === docType),
  })).filter((group) => group.items.length > 0),
)
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md"> Dokumen Arsip ({{ documents.length }}) </CardTitle>
      <Button
        v-if="canManage"
        type="button"
        variant="outline"
        size="sm"
        data-testid="upload-activity-document-button"
        @click="uploadOpen = true"
      >
        <Upload aria-hidden="true" />
        Unggah Dokumen
      </Button>
    </CardHeader>

    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <Empty v-if="documents.length === 0">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <FolderOpen aria-hidden="true" />
          </EmptyMedia>
          <EmptyTitle>Belum ada dokumen diarsipkan</EmptyTitle>
          <EmptyDescription>
            Proposal, rundown, daftar hadir, RAB, LPJ, dan dokumentasi foto
            kegiatan akan tampil di sini.
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <div
        v-else
        class="space-y-6"
      >
        <section
          v-for="group in groupedDocuments"
          :key="group.docType"
          class="space-y-3"
        >
          <div class="flex items-center gap-2">
            <h3 class="text-sm font-semibold">
              {{ ACTIVITY_DOC_TYPE_LABELS[group.docType] }}
            </h3>
            <Badge variant="outline">{{ group.items.length }}</Badge>
          </div>
          <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            <ActivityDocumentCard
              v-for="doc in group.items"
              :key="doc.id"
              :document="doc"
              :can-manage="canManage"
              :deleting="deleting"
              @delete="emit('delete', $event)"
            />
          </div>
        </section>
      </div>
    </CardContent>

    <ActivityDocumentUploadDialog
      v-if="canManage"
      v-model:open="uploadOpen"
      :uploading="uploading"
      :next-sort-order="documents.length + 1"
      :upload-document="uploadDocument"
    />
  </Card>
</template>
