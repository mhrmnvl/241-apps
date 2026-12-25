<script setup lang="ts">
import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { ActionCell, DataTable, FileDropzone } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import { computed, h, ref } from 'vue'
import {
  DOCUMENT_STATUS_LABELS,
  DOCUMENT_STATUS_VARIANTS,
} from '../../shared/constants'
import type { AdmissionDocumentDto, FormDocumentType } from '../types'

const props = defineProps<{
  documentTypes: FormDocumentType[]
  documents: AdmissionDocumentDto[]
  documentFiles: Record<string, File | null>
  uploadingDoc: string | null
  editable: boolean
  onFileChange: (typeCode: string, event: Event) => void
  onClearFile: (typeCode: string) => void
  onUpload: (typeCode: string) => Promise<boolean>
}>()

const activeDocType = ref<FormDocumentType | null>(null)
const selectedFile = computed(() =>
  activeDocType.value
    ? (props.documentFiles[activeDocType.value.code] ?? null)
    : null,
)

const REQUIREMENT_ORDER = { REQUIRED: 0, LATER: 1, OPTIONAL: 2 } as const

const sortedTypes = computed(() =>
  [...props.documentTypes].sort(
    (a, b) =>
      REQUIREMENT_ORDER[a.requirement] - REQUIREMENT_ORDER[b.requirement],
  ),
)

function laterNote(type: FormDocumentType): string | null {
  if (type.requirement !== 'LATER') return null
  return type.dueDate
    ? `Boleh dikirim belakangan. Serahkan ke TU paling lambat ${formatDate(type.dueDate, 'long')}.`
    : 'Boleh dikirim belakangan. Serahkan ke TU sesuai pemberitahuan sekolah.'
}

function uploadLabel(type: FormDocumentType): string {
  return type.requirement === 'LATER'
    ? 'Unggah kalau sudah ada'
    : 'Unggah Berkas'
}

function documentFor(typeId: string): AdmissionDocumentDto | undefined {
  return props.documents.find((d) => d.documentTypeId === typeId)
}

async function confirmUpload(): Promise<void> {
  if (!activeDocType.value) return
  const ok = await props.onUpload(activeDocType.value.code)
  if (ok) activeDocType.value = null
}

const columns = computed<TableColumn<FormDocumentType>[]>(() => [
  {
    accessorKey: 'name',
    header: 'Jenis Dokumen',
    meta: { strong: true },
    cell: ({ row }) => {
      const note = laterNote(row.original)
      return h('div', { class: 'min-w-0 space-y-1' }, [
        h('span', [
          row.original.name,
          row.original.requirement === 'REQUIRED'
            ? h(
                'span',
                { class: 'text-destructive', 'aria-label': 'wajib' },
                ' *',
              )
            : null,
        ]),
        note ? h('p', { class: 'text-xs text-warning' }, note) : null,
      ])
    },
  },
  {
    id: 'file',
    header: 'Berkas',
    meta: { mobileLabel: 'Berkas' },
    cell: ({ row }) =>
      h(
        'span',
        { class: 'break-all' },
        documentFor(row.original.id)?.file?.originalName ?? '-',
      ),
  },
  {
    id: 'status',
    header: 'Status',
    meta: { align: 'center' },
    cell: ({ row }) => {
      const doc = documentFor(row.original.id)
      const variant = doc?.file
        ? DOCUMENT_STATUS_VARIANTS[doc.status]
        : 'outline'
      const label = doc?.file
        ? DOCUMENT_STATUS_LABELS[doc.status]
        : 'Belum diunggah'
      if (!doc?.note) return h(Badge, { variant }, () => label)
      return h(Tooltip, null, () => [
        h(TooltipTrigger, { asChild: true }, () =>
          h(Badge, { variant, tabindex: 0, class: 'cursor-help' }, () => label),
        ),
        h(TooltipContent, null, () => doc.note),
      ])
    },
  },
  ...(props.editable
    ? [
        {
          id: 'actions',
          header: 'Aksi',
          enableSorting: false,
          cell: ({ row }: { row: { original: FormDocumentType } }) =>
            h(ActionCell, {
              hideDelete: true,
              editLabel: documentFor(row.original.id)?.file
                ? 'Ganti Berkas'
                : uploadLabel(row.original),
              onEdit: () => {
                activeDocType.value = row.original
              },
            }),
        },
      ]
    : []),
])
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
      <DataTable
        :columns="columns"
        :data="sortedTypes"
        hide-pagination
        mobile="cards"
        item-label="berkas"
      />
    </CardContent>
  </Card>

  <Dialog
    :open="Boolean(activeDocType)"
    :busy="uploadingDoc !== null"
    @update:open="!$event && (activeDocType = null)"
  >
    <DialogContent
      v-if="activeDocType"
      size="md"
    >
      <DialogHeader standard>
        <DialogTitle>{{ activeDocType.name }}</DialogTitle>
        <DialogDescription>
          Unggah berkas dalam format JPG, PNG, atau PDF, maksimal 10 MB.
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        <FileDropzone
          :file-name="selectedFile?.name"
          clearable
          :disabled="uploadingDoc === activeDocType.code"
          aria-label="Pilih berkas"
          hint="JPG, PNG, atau PDF, maks. 10 MB"
          @change="onFileChange(activeDocType.code, $event)"
          @clear="onClearFile(activeDocType.code)"
        />
      </DialogBody>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="uploadingDoc === activeDocType.code"
          @click="activeDocType = null"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="!selectedFile || uploadingDoc === activeDocType.code"
          @click="confirmUpload"
        >
          {{ uploadingDoc === activeDocType.code ? 'Mengunggah…' : 'Unggah' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
