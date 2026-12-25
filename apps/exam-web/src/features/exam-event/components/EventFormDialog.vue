<script setup lang="ts">
import { computed } from 'vue'
import { DatePicker, FormDialog } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { examTypeLabel, typesFor } from '@/features/exam-shared/examType'
import { useEventForm } from '../composables/useEventForm'
import { EVENT_STATUSES, eventStatusLabel } from '../types'
import type { ExamEvent } from '../types'

const EVENT_EXAM_TYPES = typesFor('EXAM', true, true)

const props = defineProps<{
  open: boolean
  semesterId: string
  event?: ExamEvent | null
}>()

const emit = defineEmits<{ 'update:open': [value: boolean]; saved: [] }>()

const isEdit = computed(() => Boolean(props.event))

const { onSubmit, isSubmitting, saveError, resetForm } = useEventForm(
  props.event
    ? { mode: 'edit', event: props.event }
    : { mode: 'create', semesterId: props.semesterId },
)

async function save() {
  const saved = await onSubmit()
  if (saved === true) {
    emit('saved')
    emit('update:open', false)
  }
}

function close() {
  resetForm()
  emit('update:open', false)
}
</script>

<template>
  <FormDialog
    :open="open"
    :title="isEdit ? 'Ubah Periode Ujian' : 'Tambah Periode Ujian'"
    description="Atur nama, jenis, dan rentang tanggal periode ujian."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="isSubmitting"
    size="xl"
    two-columns
    :error-message="saveError"
    @update:open="close"
    @open-auto-focus.prevent
    @submit="save"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama kegiatan"
      class="sm:col-span-2"
      required
    >
      <div class="content-start">
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="150"
          />
        </FormControl>
      </div>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="type"
      label="Jenis ujian"
      required
    >
      <div class="content-start">
        <Select
          :model-value="value"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="option in EVENT_EXAM_TYPES"
              :key="option"
              :value="option"
            >
              {{ examTypeLabel(option) }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="startDate"
      label="Tanggal mulai"
      required
    >
      <div class="content-start">
        <FormControl>
          <DatePicker
            :model-value="typeof value === 'string' ? value : ''"
            allow-future-dates
            @update:model-value="handleChange"
          />
        </FormControl>
      </div>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="endDate"
      label="Tanggal selesai"
      required
    >
      <div class="content-start">
        <FormControl>
          <DatePicker
            :model-value="typeof value === 'string' ? value : ''"
            allow-future-dates
            @update:model-value="handleChange"
          />
        </FormControl>
      </div>
    </FloatingField>

    <FloatingField
      v-if="isEdit"
      v-slot="{ value, handleChange }"
      name="status"
      label="Status"
      required
    >
      <div class="content-start">
        <Select
          :model-value="value"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="option in EVENT_STATUSES"
              :key="option"
              :value="option"
            >
              {{ eventStatusLabel(option) }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </FloatingField>
  </FormDialog>
</template>
