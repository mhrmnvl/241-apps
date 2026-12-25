<script setup lang="ts">
import { refusalSentence } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { formatDateTime } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import type { RdmPushStatusRowDto } from '../types'
import { RDM_PUSH_STEP_LABELS } from '../utils/rdmDownload'
import { RDM_ROW_STATUS_BADGES } from './rdmPushAllColumns'

const props = defineProps<{ row: RdmPushStatusRowDto | null }>()
const open = defineModel<boolean>('open', { required: true })

const status = computed(() =>
  props.row ? RDM_ROW_STATUS_BADGES[props.row.status] : null,
)
const stepLabel = computed(() => {
  const step = props.row?.lastPush?.step
  return step ? (RDM_PUSH_STEP_LABELS[step] ?? step) : '-'
})
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent
      size="md"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>{{ row?.subjectName ?? 'Detail Kirim RDM' }}</DialogTitle>
        <DialogDescription>
          Detail kesiapan dan riwayat pengiriman nilai ke RDM.
        </DialogDescription>
      </DialogHeader>

      <DialogBody v-if="row">
        <dl class="grid grid-cols-2 gap-x-4 gap-y-3">
          <div>
            <dt class="text-control text-muted-foreground">Kelas</dt>
            <dd class="mt-0.5 font-medium">{{ row.className }}</dd>
          </div>
          <div>
            <dt class="text-control text-muted-foreground">Guru Pengampu</dt>
            <dd class="mt-0.5 font-medium">{{ row.teacherName ?? '-' }}</dd>
          </div>
          <div>
            <dt class="text-control text-muted-foreground">Akun RDM</dt>
            <dd class="mt-1">
              <Badge :variant="row.accountVerified ? 'success' : 'secondary'">
                {{ row.accountVerified ? 'Terverifikasi' : 'Belum' }}
              </Badge>
            </dd>
          </div>
          <div>
            <dt class="text-control text-muted-foreground">
              Nilai ke Wali Kelas
            </dt>
            <dd class="mt-1">
              <Badge :variant="row.hasSnapshot ? 'success' : 'secondary'">
                {{ row.hasSnapshot ? 'Terkirim' : 'Belum' }}
              </Badge>
            </dd>
          </div>
          <div>
            <dt class="text-control text-muted-foreground">Status Kirim</dt>
            <dd
              v-if="status"
              class="mt-1"
            >
              <Badge :variant="status.variant">{{ status.label }}</Badge>
            </dd>
          </div>
          <div>
            <dt class="text-control text-muted-foreground">Terakhir Dikirim</dt>
            <dd class="mt-0.5 font-medium normal-nums">
              {{ row.lastPush ? formatDateTime(row.lastPush.createdAt) : '-' }}
            </dd>
          </div>
          <div
            v-if="row.lastPush?.step"
            class="col-span-2"
          >
            <dt class="text-control text-muted-foreground">Tahap</dt>
            <dd class="mt-0.5 font-medium">{{ stepLabel }}</dd>
          </div>
          <div
            v-if="row.lastPush?.refusal"
            class="col-span-2"
          >
            <dt class="text-control text-muted-foreground">Keterangan</dt>
            <dd class="mt-1">
              <Alert
                v-if="row.lastPush.status === 'FAILED'"
                variant="destructive"
              >
                <AlertCircle />
                <AlertDescription class="whitespace-pre-wrap">
                  {{ refusalSentence(row.lastPush.refusal) }}
                </AlertDescription>
              </Alert>
              <p
                v-else
                class="whitespace-pre-wrap text-muted-foreground"
              >
                {{ refusalSentence(row.lastPush.refusal) }}
              </p>
            </dd>
          </div>
        </dl>
      </DialogBody>
    </DialogContent>
  </Dialog>
</template>
