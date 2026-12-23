<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { Link2, Paperclip } from '@lucide/vue'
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
import type {
  LetterAttachment,
  LetterDetail,
  LinkEvidenceInput,
  UploadLetterAttachmentInput,
} from '../types'
import LetterAttachmentUploadBox from './LetterAttachmentUploadBox.vue'
import LetterEvidenceCard from './LetterEvidenceCard.vue'
import LinkIncidentEvidenceDialog from './LinkIncidentEvidenceDialog.vue'

const props = defineProps<{
  letter: LetterDetail
  canUpdate: boolean
  uploading?: boolean
  linking?: boolean
  busy?: boolean
  uploadAttachment: (
    input: UploadLetterAttachmentInput,
  ) => Promise<LetterAttachment>
  linkEvidence: (input: LinkEvidenceInput) => Promise<LetterAttachment>
}>()

const emit = defineEmits<{
  togglePrint: [payload: { entryId: string; includeInPrint: boolean }]
  deleteAttachment: [entryId: string]
}>()

const linkDialogOpen = ref(false)
const linkError = ref<string | null>(null)

const canEditAttachments = computed(
  () => props.letter.status === 'DRAFT' && props.canUpdate,
)

async function handleLinkEvidence(payload: LinkEvidenceInput) {
  linkError.value = null
  try {
    await props.linkEvidence(payload)
    linkDialogOpen.value = false
  } catch (err: unknown) {
    linkError.value = readServiceError(err, 'Gagal menautkan bukti insiden.')
  }
}
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md">
        Lampiran &amp; Bukti Pendukung ({{ letter.attachments.length }})
      </CardTitle>
      <Button
        v-if="canEditAttachments && letter.subjectKind === 'STUDENT'"
        type="button"
        variant="outline"
        size="sm"
        data-testid="open-link-evidence-button"
        @click="
          () => {
            linkError = null
            linkDialogOpen = true
          }
        "
      >
        <Link2 aria-hidden="true" />
        Tautkan Bukti Insiden
      </Button>
    </CardHeader>

    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <LetterAttachmentUploadBox
        v-if="canEditAttachments"
        :next-sort-order="letter.attachments.length + 1"
        :uploading="uploading"
        :upload-attachment="uploadAttachment"
      />

      <Empty v-if="letter.attachments.length === 0">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <Paperclip aria-hidden="true" />
          </EmptyMedia>
          <EmptyTitle>Belum ada lampiran bukti</EmptyTitle>
          <EmptyDescription>
            Bukti yang diunggah atau ditautkan dari insiden akan tampil di sini.
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <div
        v-else
        class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3"
      >
        <LetterEvidenceCard
          v-for="item in letter.attachments"
          :key="item.id"
          :item="item"
          :can-edit="canEditAttachments"
          :busy="busy"
          @toggle-print="emit('togglePrint', $event)"
          @delete="emit('deleteAttachment', $event)"
        />
      </div>
    </CardContent>
  </Card>

  <LinkIncidentEvidenceDialog
    v-if="canEditAttachments"
    v-model:open="linkDialogOpen"
    :letter="letter"
    :submitting="linking"
    :error-message="linkError"
    @submit="handleLinkEvidence"
  />
</template>
