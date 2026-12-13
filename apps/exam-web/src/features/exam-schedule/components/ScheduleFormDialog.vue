<script setup lang="ts">
import { AppCombobox } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  examTypeLabel,
  type ExamCategory,
  type ExamType,
} from '@/features/exam-shared/examType'
import { useScheduleForm } from '../composables/useScheduleForm'
import type { ExamSchedule } from '../types'
import ScheduleTargetFields from './ScheduleTargetFields.vue'
import ScheduleWindowFields from './ScheduleWindowFields.vue'

const props = defineProps<{
  open: boolean
  schedule?: ExamSchedule | null
  category?: ExamCategory
  eventId?: string
  date?: string
  packageId?: string
  packageGradeId?: string
  packageTitle?: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  saved: [type: ExamType]
}>()

const {
  isEdit,
  allowedTypes,
  typeLocked,
  isSubmitting,
  values,
  classrooms,
  classroomsLoaded,
  saveError,
  isExamType,
  periodOptions,
  packageOptions,
  packageName,
  onSubmit,
  close,
} = useScheduleForm(props, emit)
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>{{
          isEdit ? 'Ubah Jadwal' : 'Tambah Jadwal'
        }}</DialogTitle>
        <DialogDescription>
          Atur periode, paket, kelas, waktu, dan durasi ujian.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <Alert
          v-if="saveError"
          variant="destructive"
        >
          <AlertDescription>{{ saveError }}</AlertDescription>
        </Alert>

        <form
          id="schedule-form"
          class="grid gap-4 sm:grid-cols-2"
          @submit.prevent="onSubmit"
        >
          <FloatingField
            v-if="isExamType"
            v-slot="{ value, handleChange }"
            name="eventId"
            label="Periode ujian"
            required
          >
            <div class="content-start">
              <FormControl>
                <AppCombobox
                  :model-value="typeof value === 'string' ? value : ''"
                  :options="periodOptions"
                  :disabled="!isEdit && Boolean(props.eventId)"
                  placeholder="Pilih periode ujian"
                  @update:model-value="handleChange"
                />
              </FormControl>
            </div>
          </FloatingField>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="type"
            label="Jenis"
            required
            :class="isExamType ? '' : 'sm:col-span-2'"
          >
            <div class="content-start">
              <Select
                :model-value="
                  typeof value === 'string' && value !== '' ? value : undefined
                "
                :disabled="typeLocked || (!isEdit && Boolean(props.eventId))"
                @update:model-value="handleChange"
              >
                <FormControl>
                  <SelectTrigger class="w-full">
                    <SelectValue placeholder="Pilih jenis" />
                  </SelectTrigger>
                </FormControl>
                <SelectContent>
                  <SelectItem
                    v-for="option in allowedTypes"
                    :key="option"
                    :value="option"
                  >
                    {{ examTypeLabel(option) }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </div>
          </FloatingField>

          <ScheduleTargetFields
            v-if="!isEdit"
            :fixed-package-id="props.packageId"
            :package-name="packageName"
            :package-options="packageOptions"
            :selected-package-id="values.packageId ?? ''"
            :classrooms="classrooms"
            :classrooms-loaded="classroomsLoaded"
          />

          <ScheduleWindowFields
            :lock-start-date="!isEdit && Boolean(props.date)"
          />
        </form>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          @click="close"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="schedule-form"
          :disabled="isSubmitting"
        >
          {{ isSubmitting ? 'Menyimpan…' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
