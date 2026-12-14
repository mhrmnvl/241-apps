<script setup lang="ts">
import { useId } from 'vue'
import { Printer } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  type AcceptableValue,
} from '@mts241alikhlash/ui/select'
import type { ReportSubmission } from '../composables/useReportSubmission'
import type { ReportEventOption } from '../composables/useRoomReportList'
import type {
  PrintableReportDoc,
  ReportPrintScope,
} from '../composables/useRoomReportPrint'
import type { RoomReportSummary } from '../types'
import ReportFileDialog from './ReportFileDialog.vue'
import ReportSubmitDialogs from './ReportSubmitDialogs.vue'
import RoomReportDocument from './RoomReportDocument.vue'
import RoomReportListPrintDialog from './RoomReportListPrintDialog.vue'

interface Choice {
  id: string
  label: string
}

defineProps<{
  filterOpen: boolean
  events: ReportEventOption[]
  eventId: string
  previewOpen: boolean
  previewLoading: boolean
  previewDoc: Omit<PrintableReportDoc, 'key'> | null
  printOpen: boolean
  printScope: ReportPrintScope
  printDayId: string
  printSubjectId: string
  printRoomId: string
  dayChoices: Choice[]
  subjectChoices: Choice[]
  roomChoices: Choice[]
  canPrint: boolean
  printLoading: boolean
  printError: string | null
  printDocs: PrintableReportDoc[]
  submission: ReportSubmission
  replaceTarget: RoomReportSummary | null
  replaceBusy: boolean
  replaceError: string | null
}>()

const emit = defineEmits<{
  'update:filterOpen': [value: boolean]
  'update:previewOpen': [value: boolean]
  'update:printOpen': [value: boolean]
  'update:printScope': [value: ReportPrintScope]
  'update:printDayId': [value: string]
  'update:printSubjectId': [value: string]
  'update:printRoomId': [value: string]
  'update:replaceTarget': [value: RoomReportSummary | null]
  changeEvent: [value: AcceptableValue]
  printPreview: []
  confirmPrint: []
  replaceFile: [file: File]
}>()

const mobileEventFieldId = useId()
</script>

<template>
  <Dialog
    :open="filterOpen"
    @update:open="emit('update:filterOpen', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter Berita Acara</DialogTitle>
        <DialogDescription>
          Pilih periode ujian yang berita acaranya ingin dilihat.
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        <FloatingLabelField
          label="Periode Ujian"
          :for="mobileEventFieldId"
          floating
        >
          <Select
            :model-value="eventId"
            @update:model-value="
              (value) => {
                emit('update:filterOpen', false)
                emit('changeEvent', value)
              }
            "
          >
            <SelectTrigger
              :id="mobileEventFieldId"
              class="w-full"
            >
              <SelectValue placeholder="Pilih periode" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="event in events"
                :key="event.id"
                :value="event.id"
              >
                {{ event.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </DialogBody>
    </DialogContent>
  </Dialog>

  <Dialog
    :open="previewOpen"
    @update:open="emit('update:previewOpen', $event)"
  >
    <DialogContent
      size="xl"
      class="sm:max-w-[min(calc(100%-2rem),210mm)]"
    >
      <DialogHeader standard>
        <DialogTitle>Pratinjau Berita Acara</DialogTitle>
        <DialogDescription>
          Berita acara satu ruangan sebelum dicetak.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4 overflow-x-hidden">
        <p
          v-if="previewLoading"
          class="text-control text-muted-foreground"
        >
          Menyiapkan dokumen...
        </p>
        <div
          v-else-if="previewDoc"
          class="mx-auto w-full max-w-[190mm] rounded-md border p-2"
        >
          <RoomReportDocument
            :report="previewDoc.report"
            :room="previewDoc.room"
          />
        </div>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          :disabled="previewLoading || previewDoc === null"
          @click="emit('printPreview')"
        >
          <Printer class="size-4" />
          Cetak
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>

  <RoomReportListPrintDialog
    :open="printOpen"
    :scope="printScope"
    :day-id="printDayId"
    :subject-id="printSubjectId"
    :room-id="printRoomId"
    :day-choices="dayChoices"
    :subject-choices="subjectChoices"
    :room-choices="roomChoices"
    :can-print="canPrint"
    :loading="printLoading"
    :error="printError"
    @update:open="emit('update:printOpen', $event)"
    @update:scope="emit('update:printScope', $event)"
    @update:day-id="emit('update:printDayId', $event)"
    @update:subject-id="emit('update:printSubjectId', $event)"
    @update:room-id="emit('update:printRoomId', $event)"
    @confirm="emit('confirmPrint')"
  />

  <ReportSubmitDialogs :submission="submission" />

  <ReportFileDialog
    :open="replaceTarget !== null"
    title="Ganti Berkas Berita Acara"
    :description="`Unggah berkas pengganti untuk ${replaceTarget?.roomName ?? ''}. Berkas lama dihapus.`"
    confirm-label="Ganti"
    :busy="replaceBusy"
    :error="replaceError"
    @update:open="(open) => !open && emit('update:replaceTarget', null)"
    @confirm="emit('replaceFile', $event)"
  />

  <Teleport to="body">
    <div
      v-if="printDocs.length > 0"
      class="print-only report-print-root"
    >
      <RoomReportDocument
        v-for="doc in printDocs"
        :key="doc.key"
        :report="doc.report"
        :room="doc.room"
      />
    </div>
  </Teleport>
</template>
