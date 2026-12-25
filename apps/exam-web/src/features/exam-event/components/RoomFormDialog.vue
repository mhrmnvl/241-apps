<script setup lang="ts">
import { computed } from 'vue'
import { FormattedNumberInput, FormDialog } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useRoomForm } from '../composables/useRoomForm'
import type { ExamRoom } from '../types'

const props = defineProps<{
  open: boolean
  eventId: string
  room?: ExamRoom | null
}>()

const emit = defineEmits<{ 'update:open': [value: boolean]; saved: [] }>()

const NOBODY = '__none__'
const editing = computed(() => props.room !== null && props.room !== undefined)

const { onSubmit, isSubmitting, resetForm, saveError, technicians } =
  useRoomForm(
    () => props.eventId,
    () => props.room,
    () => {
      emit('saved')
      emit('update:open', false)
    },
  )

function close() {
  resetForm()
  saveError.value = null
  emit('update:open', false)
}
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Ruangan' : 'Tambah Ruangan'"
    description="Atur kode, nama, gedung, kapasitas, dan teknisi ruangan."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="isSubmitting"
    size="xl"
    two-columns
    :error-message="saveError"
    @update:open="close"
    @open-auto-focus.prevent
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="building"
      label="Gedung"
    >
      <div class="content-start">
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="100"
          />
        </FormControl>
      </div>
    </FloatingField>
    <FloatingField
      v-slot="{ componentField }"
      name="code"
      label="Kode ruangan"
      required
    >
      <div class="content-start">
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="30"
          />
        </FormControl>
      </div>
    </FloatingField>
    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama ruangan"
      required
    >
      <div class="content-start">
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="100"
          />
        </FormControl>
      </div>
    </FloatingField>
    <FloatingField
      v-slot="{ value, handleChange }"
      name="capacity"
      label="Kapasitas"
      required
    >
      <div class="content-start">
        <FormControl>
          <FormattedNumberInput
            :model-value="value"
            numeric
            suffix=" kursi"
            :max-digits="3"
            @update:model-value="handleChange"
          />
        </FormControl>
      </div>
    </FloatingField>
    <FloatingField
      v-slot="{ value, handleChange }"
      name="technicianUserId"
      label="Teknisi ruangan"
    >
      <div class="content-start">
        <Select
          :model-value="value || undefined"
          @update:model-value="
            (next) => handleChange(next === NOBODY ? '' : next)
          "
        >
          <FormControl>
            <SelectTrigger class="w-full"><SelectValue /></SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem :value="NOBODY">Belum ditugaskan</SelectItem>
            <SelectItem
              v-for="person in technicians"
              :key="person.id"
              :value="person.id"
            >
              {{ person.username }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </FloatingField>
  </FormDialog>
</template>
