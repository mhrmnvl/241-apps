<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'
import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { ref } from 'vue'
import { Pencil, Trash2 } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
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
            {{ formatDate(session.sessionDate) }}
            {{
              session.sessionTime
                ? `· ${formatTime(session.sessionTime)} WIB`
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
          class="text-destructive hover:bg-destructive-soft hover:text-destructive"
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
        {{ formatDate(session.nextFollowUpDate) }}
      </p>
    </div>

    <ConfirmDialog
      v-model:open="confirmOpen"
      title="Hapus catatan sesi BK?"
      :description="`Catatan sesi tanggal ${formatDate(session.sessionDate)} akan dihapus permanen dari kasus ini.`"
      confirm-label="Hapus"
      destructive
      @confirm="confirmDelete"
    />
  </div>
</template>
