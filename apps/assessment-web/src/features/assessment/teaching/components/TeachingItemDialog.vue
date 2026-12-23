<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { AlertCircle, Loader2, Save } from '@lucide/vue'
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
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { toast } from 'vue-sonner'
import {
  assessmentItemApi,
  type AssessmentItem,
} from '@/features/assessment/assessment-item'
import {
  initialTeachingItemValues,
  teachingItemSchema,
  teachingTypeOptions,
} from '../logic/teachingItemSchema'
import TeachingItemFields from './TeachingItemFields.vue'

const props = defineProps<{
  teachingAssignmentId: string
  mode: 'sumatif' | 'sas'
  editingItem?: AssessmentItem | null
  defaultKktp?: number | null
}>()

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ saved: [item: AssessmentItem] }>()

const saving = ref(false)
const formError = ref<string | null>(null)
const isEditing = computed(() => Boolean(props.editingItem))
const typeOptions = computed(() => teachingTypeOptions(props.mode))

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(teachingItemSchema),
  initialValues: initialTeachingItemValues(
    props.mode,
    props.editingItem,
    props.defaultKktp,
  ),
})

watch(
  [open, () => props.editingItem, () => props.mode],
  ([isOpen]) => {
    if (!isOpen) return
    formError.value = null
    resetForm({
      values: initialTeachingItemValues(
        props.mode,
        props.editingItem,
        props.defaultKktp,
      ),
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit(async (values) => {
  saving.value = true
  formError.value = null
  const payload = {
    type: values.type,
    name: values.name.trim(),
    material: values.material?.trim() || null,
    assessmentDate: values.assessmentDate?.trim() || null,
    maxScore: values.maxScore,
    kktp: values.kktp ?? null,
  }
  try {
    const saved = props.editingItem
      ? await assessmentItemApi.update(props.editingItem.id, payload)
      : await assessmentItemApi.create({
          teachingAssignmentId: props.teachingAssignmentId,
          ...payload,
        })
    toast.success(
      isEditing.value
        ? 'Penilaian berhasil diperbarui.'
        : 'Penilaian berhasil ditambahkan.',
    )
    emit('saved', saved)
    open.value = false
  } catch (err) {
    formError.value = readServiceError(err, 'Gagal menyimpan penilaian.')
  } finally {
    saving.value = false
  }
})
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent
      size="md"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>
          {{
            isEditing
              ? mode === 'sas'
                ? 'Ubah Penilaian ASAS'
                : 'Ubah Tugas Sumatif'
              : mode === 'sas'
                ? 'Buat Penilaian ASAS'
                : 'Tambah Tugas Sumatif'
          }}
        </DialogTitle>
        <DialogDescription>
          {{
            mode === 'sas'
              ? 'Atur rincian Asesmen Sumatif Akhir Semester untuk kelas ini.'
              : 'Tambahkan tugas harian, proyek, praktikum, atau ASTS untuk kelas ini.'
          }}
        </DialogDescription>
      </DialogHeader>

      <DialogBody>
        <form
          id="teaching-item-form"
          class="space-y-4"
          @submit.prevent="onSubmit"
        >
          <TeachingItemFields
            :mode="mode"
            :type-options="typeOptions"
          />

          <Alert
            v-if="formError"
            variant="destructive"
          >
            <AlertCircle class="size-4" />
            <AlertDescription>{{ formError }}</AlertDescription>
          </Alert>
        </form>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="saving"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="teaching-item-form"
          :disabled="saving"
        >
          <Loader2
            v-if="saving"
            class="animate-spin"
          />
          <Save v-else />
          Simpan
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
