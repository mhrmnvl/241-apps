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
} from '@mts241alikhlash/ui/select'
import type { ReportPrintScope } from '../composables/useRoomReportPrint'

interface Choice {
  id: string
  label: string
}

defineProps<{
  open: boolean
  scope: ReportPrintScope
  dayId: string
  subjectId: string
  roomId: string
  dayChoices: Choice[]
  subjectChoices: Choice[]
  roomChoices: Choice[]
  canPrint: boolean
  loading: boolean
  error: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'update:scope': [value: ReportPrintScope]
  'update:dayId': [value: string]
  'update:subjectId': [value: string]
  'update:roomId': [value: string]
  confirm: []
}>()

const fieldId = useId()
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Cetak Berita Acara</DialogTitle>
        <DialogDescription>Pilih berita acara yang dicetak.</DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <FloatingLabelField
          label="Cakupan"
          :for="`${fieldId}-cakupan`"
          floating
        >
          <Select
            :model-value="scope"
            @update:model-value="
              emit('update:scope', $event as ReportPrintScope)
            "
          >
            <SelectTrigger
              :id="`${fieldId}-cakupan`"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="all">Semua berita acara</SelectItem>
              <SelectItem value="day">Per hari</SelectItem>
              <SelectItem value="subject">Per mapel</SelectItem>
              <SelectItem value="room">Per ruangan</SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
        <FloatingLabelField
          v-if="scope === 'day'"
          label="Hari"
          :for="`${fieldId}-hari`"
          floating
        >
          <Select
            :model-value="dayId"
            @update:model-value="emit('update:dayId', String($event ?? ''))"
          >
            <SelectTrigger
              :id="`${fieldId}-hari`"
              class="w-full"
            >
              <SelectValue placeholder="Pilih hari" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="day in dayChoices"
                :key="day.id"
                :value="day.id"
              >
                {{ day.label }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
        <FloatingLabelField
          v-if="scope === 'subject'"
          label="Mata Pelajaran"
          :for="`${fieldId}-mapel`"
          floating
        >
          <Select
            :model-value="subjectId"
            @update:model-value="emit('update:subjectId', String($event ?? ''))"
          >
            <SelectTrigger
              :id="`${fieldId}-mapel`"
              class="w-full"
            >
              <SelectValue placeholder="Pilih mapel" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="item in subjectChoices"
                :key="item.id"
                :value="item.id"
              >
                {{ item.label }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
        <FloatingLabelField
          v-if="scope === 'room'"
          label="Ruang"
          :for="`${fieldId}-ruang`"
          floating
        >
          <Select
            :model-value="roomId"
            @update:model-value="emit('update:roomId', String($event ?? ''))"
          >
            <SelectTrigger
              :id="`${fieldId}-ruang`"
              class="w-full"
            >
              <SelectValue placeholder="Pilih ruangan" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="room in roomChoices"
                :key="room.id"
                :value="room.id"
              >
                {{ room.label }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
        <p
          v-if="error"
          class="text-control text-destructive"
          role="alert"
        >
          {{ error }}
        </p>
        <p
          v-if="loading"
          class="text-control text-muted-foreground"
        >
          Menyiapkan dokumen...
        </p>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="!canPrint"
          @click="emit('confirm')"
        >
          <Printer class="size-4" />
          Cetak
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
