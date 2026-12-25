<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { onMounted } from 'vue'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { examBankService } from '@/features/exam-bank/services/examBankService'
import { usePackageCreate } from '../composables/usePackageCreate'

const props = defineProps<{ open: boolean; defaultSubjectId?: string }>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  created: [id: string]
}>()

const form = usePackageCreate(props.defaultSubjectId)

onMounted(() => examBankService.loadReferences())

async function save() {
  const id = await form.submit()
  if (id) {
    emit('created', id)
    emit('update:open', false)
  }
}
</script>

<template>
  <FormDialog
    :open="open"
    title="Tambah Paket"
    description="Beri judul paket, pilih mapel dan tingkat, lalu susun soalnya."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="form.saving.value"
    :error-message="form.error.value"
    @update:open="emit('update:open', $event)"
    @submit="save"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="title"
      label="Judul"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="200"
        />
      </FormControl>
    </FloatingField>
    <FloatingField
      v-slot="{ value, handleChange }"
      name="subjectId"
      label="Mata Pelajaran"
      required
    >
      <div>
        <Select
          :model-value="value"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Pilih mapel" />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="option in form.subjectOptions.value"
              :key="option.id"
              :value="option.id"
            >
              {{ option.name }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </FloatingField>
    <FloatingField
      v-slot="{ value, handleChange }"
      name="gradeId"
      label="Tingkat"
      required
    >
      <div>
        <Select
          :model-value="value"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Pilih tingkat" />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="option in form.gradeOptions.value"
              :key="option.id"
              :value="option.id"
            >
              {{ option.name }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </FloatingField>
  </FormDialog>
</template>
