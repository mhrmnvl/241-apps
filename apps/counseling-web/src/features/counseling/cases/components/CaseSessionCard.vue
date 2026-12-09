<script setup lang="ts">
import { ref } from 'vue'
import { Pencil, Trash2 } from '@lucide/vue'
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { formatCounselingDate, formatTimeHm } from '@/shared/format'
import { SESSION_METHOD_LABELS } from '@/shared/labels'
import type { CounselingSession } from '../types'

const props = defineProps<{
  session: CounselingSession
  canManage: boolean
  deleting?: boolean
}>()

const emit = defineEmits<{
  edit: [session: CounselingSession]
  delete: [sessionId: string]
}>()

const confirmOpen = ref(false)

function confirmDelete() {
  confirmOpen.value = false
  emit('delete', props.session.id)
}
</script>

<template>
  <div class="space-y-3 rounded-md border p-4">
    <div class="flex flex-wrap items-start justify-between gap-2">
      <div class="space-y-1">
        <div class="flex flex-wrap items-center gap-2">
          <span class="text-sm font-semibold tabular-nums">
            {{ formatCounselingDate(session.sessionDate) }}
            {{
              session.sessionTime
                ? `· ${formatTimeHm(session.sessionTime)} WIB`
                : ''
            }}
          </span>
          <Badge variant="secondary">
            {{ SESSION_METHOD_LABELS[session.method] }}
          </Badge>
        </div>
        <p class="text-xs text-muted-foreground">
          Konselor: {{ session.counselorName ?? '-' }}
          {{ session.location ? `· Lokasi: ${session.location}` : '' }}
          {{
            session.attendeesSummary
              ? `· Peserta: ${session.attendeesSummary}`
              : ''
          }}
        </p>
      </div>

      <div
        v-if="canManage"
        class="flex items-center gap-1"
      >
        <Button
          type="button"
          variant="outline"
          size="sm"
          @click="emit('edit', session)"
        >
          <Pencil aria-hidden="true" />
          Ubah
        </Button>
        <Button
          type="button"
          variant="ghost"
          size="sm"
          class="text-destructive hover:bg-destructive/10 hover:text-destructive"
          :disabled="deleting"
          @click="confirmOpen = true"
        >
          <Trash2 aria-hidden="true" />
          Hapus
        </Button>
      </div>
    </div>

    <div class="space-y-2 text-sm">
      <div>
        <p class="text-xs font-medium text-muted-foreground">Catatan Rahasia</p>
        <p class="whitespace-pre-line">{{ session.confidentialNotes }}</p>
      </div>
      <div v-if="session.assessment">
        <p class="text-xs font-medium text-muted-foreground">Asesmen</p>
        <p class="whitespace-pre-line">{{ session.assessment }}</p>
      </div>
      <div v-if="session.actionPlan">
        <p class="text-xs font-medium text-muted-foreground">
          Rencana Tindak Lanjut
        </p>
        <p class="whitespace-pre-line">{{ session.actionPlan }}</p>
      </div>
      <p
        v-if="session.nextFollowUpDate"
        class="text-xs text-muted-foreground tabular-nums"
      >
        Jadwal tindak lanjut:
        {{ formatCounselingDate(session.nextFollowUpDate) }}
      </p>
    </div>

    <AlertDialog v-model:open="confirmOpen">
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Hapus catatan sesi BK?</AlertDialogTitle>
          <AlertDialogDescription>
            Catatan sesi tanggal
            {{ formatCounselingDate(session.sessionDate) }} akan dihapus
            permanen dari kasus ini.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <Button
            type="button"
            variant="outline"
            @click="confirmOpen = false"
          >
            Batal
          </Button>
          <Button
            type="button"
            variant="destructive"
            @click="confirmDelete"
          >
            Hapus
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  </div>
</template>
