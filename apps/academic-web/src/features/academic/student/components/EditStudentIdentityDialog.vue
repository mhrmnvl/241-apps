<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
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
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { ScrollArea } from '@mts241alikhlash/ui/scroll-area'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { toast } from 'vue-sonner'
import type { Grade } from '@/features/academic/grade'
import { studentApi } from '../api/studentApi'
import {
  PERSONAL_TEXT_FIELDS,
  FAMILY_STATUS_OPTIONS,
  studentPersonalSchema,
  toStudentPersonalValues,
  toStudentUpdatePayload,
} from '../schemas/studentSchemas'
import type { Student } from '../types'

const props = defineProps<{
  open: boolean
  studentId: string
  grades: Grade[]
}>()

const emit = defineEmits<{ 'update:open': [value: boolean]; reload: [] }>()

const open = computed({
  get: () => props.open,
  set: (value: boolean) => emit('update:open', value),
})

const loaded = ref(false)
const isSaving = ref(false)
const saved = ref<Student>()

const form = useForm({
  validationSchema: toTypedSchema(studentPersonalSchema(() => saved.value)),
  initialValues: toStudentPersonalValues(),
})

watch(
  () => [props.open, props.studentId] as const,
  async ([isOpen, studentId]) => {
    loaded.value = false
    if (!isOpen || !studentId) return
    form.resetForm({ values: toStudentPersonalValues() })
    try {
      const student = await studentApi.getStudent(studentId)
      saved.value = student
      form.resetForm({ values: toStudentPersonalValues(student) })
      loaded.value = true
    } catch (err) {
      toast.error(readServiceError(err, 'Gagal memuat biodata siswa.'))
      open.value = false
    }
  },
  { immediate: true },
)

const onSubmit = form.handleSubmit(async (values) => {
  if (!loaded.value) return
  isSaving.value = true
  try {
    await studentApi.updateStudent(
      props.studentId,
      toStudentUpdatePayload(values),
    )
    toast.success('Biodata siswa berhasil diperbarui.')
    emit('reload')
    open.value = false
  } catch (err) {
    toast.error(readServiceError(err, 'Gagal menyimpan biodata siswa.'))
  } finally {
    isSaving.value = false
  }
})
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="xl">
      <form
        class="flex flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogHeader standard>
          <DialogTitle>Ubah Biodata Siswa</DialogTitle>
          <DialogDescription>
            Perbarui identitas akademik dan riwayat sekolah asal siswa.
          </DialogDescription>
        </DialogHeader>

        <ScrollArea class="max-h-[70vh]">
          <DialogBody>
            <div class="grid gap-4 md:grid-cols-2">
              <FloatingField
                v-for="field in PERSONAL_TEXT_FIELDS"
                :key="field.name"
                v-slot="{ componentField }"
                :name="field.name"
                :label="field.label"
              >
                <FormControl>
                  <Input
                    :maxlength="field.maxlength"
                    :inputmode="field.numeric ? 'numeric' : undefined"
                    v-bind="componentField"
                  />
                </FormControl>
              </FloatingField>

              <FloatingField
                v-slot="{ value, handleChange }"
                name="familyStatus"
                label="Status dalam keluarga"
                always-float
              >
                <Select
                  :model-value="typeof value === 'string' ? value : ''"
                  @update:model-value="handleChange"
                >
                  <FormControl>
                    <SelectTrigger class="w-full">
                      <SelectValue placeholder="Pilih status" />
                    </SelectTrigger>
                  </FormControl>
                  <SelectContent>
                    <SelectItem
                      v-for="option in FAMILY_STATUS_OPTIONS"
                      :key="option.value"
                      :value="option.value"
                    >
                      {{ option.label }}
                    </SelectItem>
                  </SelectContent>
                </Select>
              </FloatingField>

              <FloatingField
                v-slot="{ value, handleChange }"
                name="admittedGradeId"
                label="Diterima di tingkat"
                always-float
              >
                <Select
                  :model-value="typeof value === 'string' ? value : ''"
                  @update:model-value="handleChange"
                >
                  <FormControl>
                    <SelectTrigger class="w-full">
                      <SelectValue placeholder="Pilih tingkat" />
                    </SelectTrigger>
                  </FormControl>
                  <SelectContent>
                    <SelectItem
                      v-for="grade in grades"
                      :key="grade.id"
                      :value="grade.id"
                    >
                      {{ gradeText(grade.name) }}
                    </SelectItem>
                  </SelectContent>
                </Select>
              </FloatingField>

              <FloatingField
                v-slot="{ value, handleChange }"
                name="admittedAt"
                label="Diterima tanggal"
                always-float
              >
                <DatePicker
                  :model-value="typeof value === 'string' ? value : ''"
                  placeholder="Pilih tanggal"
                  allow-future-dates
                  @update:model-value="handleChange"
                />
              </FloatingField>
            </div>
          </DialogBody>
        </ScrollArea>

        <DialogFooter standard>
          <Button
            type="button"
            variant="outline"
            :disabled="isSaving"
            @click="open = false"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="isSaving || !loaded"
          >
            {{ isSaving ? 'Menyimpan...' : 'Simpan Perubahan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
