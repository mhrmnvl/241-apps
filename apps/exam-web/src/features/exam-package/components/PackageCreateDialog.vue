<script setup lang="ts">
import { onMounted } from 'vue'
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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Tambah Paket</DialogTitle>
        <DialogDescription>
          Beri judul paket, pilih mapel dan tingkat, lalu susun soalnya.
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        <form
          id="package-create-form"
          class="space-y-4"
          @submit.prevent="save"
        >
          <div
            v-if="form.error.value"
            class="rounded-md border border-destructive/40 bg-destructive/5 p-3 text-control"
            role="alert"
          >
            {{ form.error.value }}
          </div>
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
        </form>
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
          type="submit"
          form="package-create-form"
          :disabled="form.saving.value"
        >
          {{ form.saving.value ? 'Menyimpan…' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
