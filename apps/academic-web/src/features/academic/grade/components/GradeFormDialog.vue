<script setup lang="ts">
import { computed, watch } from 'vue'
import { AlertCircle, Loader2 } from '@lucide/vue'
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
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { gradeFormSchema, initialGradeFormValues } from '../schemas/gradeSchema'
import type { GradeFormValues } from '../schemas/gradeSchema'
import type { Grade } from '../types'
import GradeCurriculumAssignments from './GradeCurriculumAssignments.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    editData?: Grade | null
    submitting?: boolean
    errorMessage?: string | null
  }>(),
  { editData: null, submitting: false, errorMessage: null },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [values: GradeFormValues]
}>()

const isEditing = computed(() => Boolean(props.editData))

const { handleSubmit, resetForm } = useForm({
  validationSchema: gradeFormSchema,
  initialValues: initialGradeFormValues(),
})

watch(
  () => [props.open, props.editData] as const,
  ([isOpen, data]) => {
    if (!isOpen) return
    resetForm({ values: initialGradeFormValues(data) })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((submitted) => {
  emit('submit', submitted)
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          {{ isEditing ? 'Edit Tingkat Kelas' : 'Tambah Tingkat Kelas' }}
        </DialogTitle>
        <DialogDescription>
          Kelola data tingkat kelas dan penetapan kurikulumnya.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <FloatingField
            v-slot="{ componentField }"
            name="level"
            label="Tingkat"
            required
          >
            <FormControl>
              <Input
                type="number"
                min="1"
                max="15"
                v-bind="componentField"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="name"
            label="Nama Tingkat"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="submitting"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="isActive"
            label="Status"
            required
          >
            <Select
              :model-value="value ? 'true' : 'false'"
              :disabled="submitting"
              @update:model-value="(val) => handleChange(val === 'true')"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih status" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem value="true">Aktif</SelectItem>
                <SelectItem value="false">Nonaktif</SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertCircle class="size-4" />
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <GradeCurriculumAssignments
            v-if="editData"
            :grade-id="editData.id"
            :open="open"
          />
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="submitting"
          >
            <Loader2
              v-if="submitting"
              class="size-4 animate-spin"
            />
            {{ submitting ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
