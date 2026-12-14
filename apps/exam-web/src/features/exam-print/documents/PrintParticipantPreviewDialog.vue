<script setup lang="ts">
import { computed } from 'vue'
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
import ExamCard from '@/features/exam-room/components/ExamCard.vue'
import ExamSeatCard from '@/features/exam-room/components/ExamSeatCard.vue'
import type { PrintParticipantRow } from '../components/printParticipantColumns'

const props = defineProps<{
  open: boolean
  kind: 'card' | 'seat'
  preview: PrintParticipantRow | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  printOne: []
}>()

const cardProps = computed(() =>
  props.preview === null
    ? null
    : {
        name: props.preview.name ?? 'Siswa tidak ditemukan',
        className: props.preview.classroomName,
        nis: props.preview.nis,
        participantNumber: props.preview.participantNumber,
        roomCode: props.preview.roomCode,
        password: props.preview.password,
      },
)

const seatProps = computed(() =>
  props.preview === null
    ? null
    : {
        seatNumber: props.preview.seatNumber,
        participantNumber: props.preview.participantNumber,
        name: props.preview.name ?? 'Siswa tidak ditemukan',
        className: props.preview.classroomName,
        roomCode: props.preview.roomCode,
      },
)
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>
          Pratinjau {{ kind === 'card' ? 'Kartu Peserta' : 'Nomor Meja' }}
        </DialogTitle>
        <DialogDescription>
          Satu {{ kind === 'card' ? 'kartu peserta' : 'nomor meja' }} sebelum
          dicetak.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <div class="print-sheet card-sheet mx-auto max-w-md">
          <ExamCard
            v-if="kind === 'card' && cardProps"
            v-bind="cardProps"
          />
          <ExamSeatCard
            v-else-if="seatProps"
            v-bind="seatProps"
          />
        </div>
      </DialogBody>
      <DialogFooter standard>
        <Button @click="emit('printOne')">
          Cetak {{ kind === 'card' ? 'kartu ini' : 'nomor ini' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
