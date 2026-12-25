<script setup lang="ts">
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

defineProps<{
  confirmSubmit: boolean
  confirmLeave: boolean
  timeUpOpen: boolean
  finished: boolean
  submitting: boolean
  submitStats: { label: string; value: number; tone: string }[]
  unanswered: number
  gateNotice: string | null
  submitError: string | null
  timeUpError: string | null
  timeUpStatus: string
}>()

const emit = defineEmits<{
  'update:confirmSubmit': [value: boolean]
  'update:confirmLeave': [value: boolean]
  submitNow: []
  leaveConfirmed: []
  sendTimeUp: []
}>()
</script>

<template>
  <Dialog
    :open="confirmSubmit"
    :busy="submitting"
    @update:open="emit('update:confirmSubmit', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Kumpulkan ujian?</DialogTitle>
      </DialogHeader>
      <div class="space-y-2 px-4 py-3">
        <DialogDescription>Konfirmasi pengumpulan ujian.</DialogDescription>
        <div class="grid grid-cols-2 gap-2">
          <div
            v-for="stat in submitStats"
            :key="stat.label"
            class="rounded-lg border border-border px-3 py-2"
          >
            <p class="text-xs text-muted-foreground">{{ stat.label }}</p>
            <p
              class="text-lg font-bold"
              :class="stat.tone"
            >
              {{ stat.value }}
            </p>
          </div>
        </div>
        <p
          v-if="unanswered > 0"
          class="text-control font-semibold text-destructive"
        >
          Masih ada {{ unanswered }} soal belum dijawab. Soal kosong bernilai 0.
        </p>
        <p class="text-xs text-muted-foreground">
          Jawaban tidak dapat diubah setelah dikumpulkan.
        </p>
        <p
          v-if="gateNotice"
          class="text-control text-warning"
        >
          {{ gateNotice }}
        </p>
        <p
          v-if="submitError"
          class="text-control text-destructive"
        >
          {{ submitError }}
        </p>
      </div>
      <DialogFooter
        standard
        class="justify-end gap-2"
      >
        <Button
          variant="outline"
          size="sm"
          :disabled="submitting"
          @click="emit('update:confirmSubmit', false)"
        >
          Periksa Lagi
        </Button>
        <Button
          size="sm"
          :disabled="submitting"
          @click="emit('submitNow')"
        >
          {{ submitting ? 'Mengirim…' : 'Kumpulkan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>

  <Dialog
    :open="confirmLeave"
    @update:open="emit('update:confirmLeave', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Keluar dari ujian?</DialogTitle>
      </DialogHeader>
      <div class="px-4 py-3">
        <DialogDescription>
          Konfirmasi keluar dari ujian yang sedang berjalan.
        </DialogDescription>
        <p class="text-control">
          Waktu tetap berjalan dan jawaban yang tersimpan tidak hilang, tetapi
          Anda harus memasukkan token lagi untuk kembali.
        </p>
      </div>
      <DialogFooter
        standard
        class="justify-end gap-2"
      >
        <Button
          variant="outline"
          size="sm"
          @click="emit('update:confirmLeave', false)"
        >
          Tetap di sini
        </Button>
        <Button
          size="sm"
          @click="emit('leaveConfirmed')"
        >
          Keluar
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>

  <Dialog :open="timeUpOpen && !finished">
    <DialogContent
      size="md"
      :show-close-button="false"
      @escape-key-down.prevent
      @pointer-down-outside.prevent
      @interact-outside.prevent
    >
      <DialogHeader standard>
        <DialogTitle>Waktu habis</DialogTitle>
        <DialogDescription>
          Jawaban dikirim otomatis dan tidak dapat diubah lagi.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-2">
        <p
          v-if="timeUpError && !submitting"
          role="alert"
          class="text-control text-destructive"
        >
          {{ timeUpError }}
        </p>
        <p
          class="text-control"
          :class="timeUpError && !submitting ? 'text-muted-foreground' : ''"
          aria-live="polite"
        >
          {{ timeUpStatus }}
        </p>
      </DialogBody>
      <DialogFooter
        v-if="timeUpError && !submitting"
        standard
      >
        <Button
          size="sm"
          @click="emit('sendTimeUp')"
        >
          Kirim ulang
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
