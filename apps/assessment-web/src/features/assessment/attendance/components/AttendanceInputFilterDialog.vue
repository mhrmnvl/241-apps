<script setup lang="ts">
import { ChevronLeft, ChevronRight } from '@lucide/vue'
import { DatePicker } from '@mts241alikhlash/ui'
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
import { AcademicPeriodFilter, type Semester } from '@/features/lookup/semester'

defineProps<{
  level: 'grade' | 'classroom' | 'student'
  semesters: Semester[]
}>()

const emit = defineEmits<{ shiftDate: [days: number] }>()
const open = defineModel<boolean>('open', { required: true })
const semesterId = defineModel<string>('semesterId', { required: true })
const selectedDate = defineModel<string>('selectedDate', { required: true })
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          {{ level === 'grade' ? 'Filter Kehadiran' : 'Pilih Tanggal' }}
        </DialogTitle>
        <DialogDescription>
          {{
            level === 'grade'
              ? 'Pilih tahun ajaran dan semester untuk menampilkan tingkat.'
              : 'Pilih tanggal kehadiran yang akan diisi.'
          }}
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <AcademicPeriodFilter
          v-if="level === 'grade'"
          v-model:semester-id="semesterId"
          :semesters="semesters"
          full-width
        />
        <template v-else>
          <FloatingLabelField
            label="Tanggal"
            floating
          >
            <DatePicker v-model="selectedDate" />
          </FloatingLabelField>
          <div class="flex items-center gap-2">
            <Button
              variant="outline"
              @click="emit('shiftDate', -1)"
            >
              <ChevronLeft class="size-4" />
              Hari sebelumnya
            </Button>
            <Button
              variant="outline"
              @click="emit('shiftDate', 1)"
            >
              Hari berikutnya
              <ChevronRight class="size-4" />
            </Button>
          </div>
        </template>
      </DialogBody>
      <DialogFooter standard>
        <Button @click="open = false">Tutup</Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
