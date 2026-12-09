<script setup lang="ts">
import { computed, ref } from 'vue'
import { RouterLink } from 'vue-router'
import {
  Ban,
  CheckCircle2,
  Download,
  Pencil,
  Printer,
  Trash2,
  Upload,
} from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { toast } from 'vue-sonner'
import { counselingClient, unwrapBlob } from '@/shared/api/clients'
import { extractCounselingError } from '@/shared/format'
import type { LetterDetail } from '../types'
import LetterConfirmDialogs from './LetterConfirmDialogs.vue'

const props = defineProps<{
  letter: LetterDetail
  canUpdate: boolean
  canIssue: boolean
  canVoid: boolean
  canDelete: boolean
  issuing?: boolean
  deleting?: boolean
}>()

const emit = defineEmits<{
  issue: []
  delete: []
  openUploadScan: []
  openVoid: []
}>()

const issueConfirmOpen = ref(false)
const deleteConfirmOpen = ref(false)
const downloadingScan = ref(false)

const isDraft = computed(() => props.letter.status === 'DRAFT')
const canArchiveOrVoid = computed(
  () =>
    props.letter.status === 'ISSUED' ||
    props.letter.status === 'SIGNED_ARCHIVED',
)

async function downloadSignedArchive() {
  if (!props.letter.signedArchive || downloadingScan.value) return
  downloadingScan.value = true
  try {
    const blob = await unwrapBlob(
      counselingClient.GET('/counseling-attachments/{id}/content', {
        params: {
          path: { id: props.letter.signedArchive.id },
          query: { download: true },
        },
        parseAs: 'blob',
      }),
    )
    const objectUrl = URL.createObjectURL(blob)
    const link = document.createElement('a')
    link.href = objectUrl
    link.download = props.letter.signedArchive.originalName
    document.body.appendChild(link)
    link.click()
    link.remove()
    URL.revokeObjectURL(objectUrl)
  } catch (err: unknown) {
    toast.error(extractCounselingError(err, 'Gagal mengunduh arsip scan.'))
  } finally {
    downloadingScan.value = false
  }
}

function confirmIssue() {
  issueConfirmOpen.value = false
  emit('issue')
}

function confirmDelete() {
  deleteConfirmOpen.value = false
  emit('delete')
}
</script>

<template>
  <div class="flex flex-wrap items-center gap-2 print:hidden">
    <Button
      as-child
      variant="outline"
      data-testid="print-letter-button"
    >
      <RouterLink :to="`/letters/${letter.id}/print`">
        <Printer aria-hidden="true" />
        Cetak / PDF
      </RouterLink>
    </Button>

    <Button
      v-if="letter.signedArchive"
      type="button"
      variant="outline"
      data-testid="download-signed-archive-button"
      :disabled="downloadingScan"
      @click="() => void downloadSignedArchive()"
    >
      <Download aria-hidden="true" />
      {{ downloadingScan ? 'Mengunduh...' : 'Unduh Scan Arsip' }}
    </Button>

    <Button
      v-if="isDraft && canUpdate"
      as-child
      variant="outline"
      data-testid="edit-letter-button"
    >
      <RouterLink :to="`/letters/${letter.id}/edit`">
        <Pencil aria-hidden="true" />
        Ubah Draf
      </RouterLink>
    </Button>

    <Button
      v-if="isDraft && canIssue"
      type="button"
      data-testid="issue-letter-button"
      :disabled="issuing"
      @click="issueConfirmOpen = true"
    >
      <CheckCircle2 aria-hidden="true" />
      Terbitkan Surat
    </Button>

    <Button
      v-if="isDraft && canDelete"
      type="button"
      variant="destructive"
      data-testid="delete-letter-button"
      :disabled="deleting"
      @click="deleteConfirmOpen = true"
    >
      <Trash2 aria-hidden="true" />
      Hapus
    </Button>

    <Button
      v-if="canArchiveOrVoid && canUpdate"
      type="button"
      data-testid="upload-signed-archive-button"
      @click="emit('openUploadScan')"
    >
      <Upload aria-hidden="true" />
      {{
        letter.status === 'SIGNED_ARCHIVED'
          ? 'Ganti Scan Arsip'
          : 'Unggah Scan Bertanda Tangan'
      }}
    </Button>

    <Button
      v-if="canArchiveOrVoid && canVoid"
      type="button"
      variant="destructive"
      data-testid="void-letter-button"
      @click="emit('openVoid')"
    >
      <Ban aria-hidden="true" />
      Batalkan (Void)
    </Button>

    <LetterConfirmDialogs
      v-model:issue-open="issueConfirmOpen"
      v-model:delete-open="deleteConfirmOpen"
      :subject="letter.subject"
      :issuing="issuing"
      :deleting="deleting"
      @confirm-issue="confirmIssue"
      @confirm-delete="confirmDelete"
    />
  </div>
</template>
