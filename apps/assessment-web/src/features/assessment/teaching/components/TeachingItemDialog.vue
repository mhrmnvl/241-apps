<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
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
  mode: 'summative' | 'sas'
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
  <FormDialog
    v-model:open="open"
    :title="
      isEditing
        ? mode === 'sas'
          ? 'Ubah Penilaian ASAS'
          : 'Ubah Tugas Sumatif'
        : mode === 'sas'
          ? 'Buat Penilaian ASAS'
          : 'Tambah Tugas Sumatif'
    "
    :description="
      mode === 'sas'
        ? 'Atur rincian Asesmen Sumatif Akhir Semester untuk kelas ini.'
        : 'Tambahkan tugas harian, proyek, praktikum, atau ASTS untuk kelas ini.'
    "
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="saving"
    :error-message="formError"
    @open-auto-focus.prevent
    @submit="onSubmit"
  >
    <TeachingItemFields
      :mode="mode"
      :type-options="typeOptions"
    />
  </FormDialog>
</template>
