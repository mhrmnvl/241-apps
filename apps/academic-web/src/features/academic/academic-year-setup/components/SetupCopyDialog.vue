<script setup lang="ts">
import { ServiceUnavailable } from '@mts241alikhlash/ui'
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
import { errorSentence } from '@mts241alikhlash/web-shared/utils/error-sentences'
import type { CopyResult } from '../types'

defineProps<{
  title: string
  source: string
  target: string
  pending: boolean
  saved: boolean
  result?: CopyResult
  error: string
}>()
const emit = defineEmits<{ close: []; preview: []; save: [] }>()

function description(row: CopyResult['refused'][number]) {
  const day = row.day && errorSentence(`day.${row.day}`, {})
  return [row.classroomCode, row.subjectName, row.teacherName, day, row.lesson]
    .filter(Boolean)
    .join(' · ')
}
</script>

<template>
  <Dialog
    open
    :busy="pending"
    @update:open="!$event && emit('close')"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle
          >{{ saved ? 'Hasil salinan' : 'Pratinjau salinan' }}:
          {{ title }}</DialogTitle
        >
        <DialogDescription
          >Dari {{ source }} ke {{ target }}. Data yang sudah ada tetap
          dipakai.</DialogDescription
        >
      </DialogHeader>
      <DialogBody
        class="space-y-3 text-sm"
        aria-live="polite"
      >
        <ServiceUnavailable
          v-if="error"
          subject="Salinan"
          :message="error"
          :retry="() => emit('preview')"
        />
        <p v-else-if="pending">Memproses salinan…</p>
        <template v-else-if="result">
          <p>
            {{ result.created }}
            {{ saved ? 'ditambahkan' : 'akan ditambahkan' }},
            {{ result.skipped }} sudah ada, {{ result.refused.length }} ditolak.
          </p>
          <ul
            v-if="result.refused.length"
            class="max-h-[45dvh] divide-y overflow-y-auto"
            tabindex="0"
            aria-label="Data yang ditolak"
          >
            <li
              v-for="(row, index) in result.refused"
              :key="index"
              class="py-2 wrap-break-word"
            >
              <strong>{{ description(row) }}</strong>
              <p>
                {{
                  errorSentence(row.reason, {}) ?? 'Data tidak dapat disalin.'
                }}
              </p>
            </li>
          </ul>
        </template>
      </DialogBody>
      <DialogFooter>
        <Button
          variant="outline"
          :disabled="pending"
          @click="emit('close')"
          >Tutup</Button
        >
        <Button
          v-if="!saved && result?.created"
          :disabled="pending"
          @click="emit('save')"
          >Simpan salinan</Button
        >
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
