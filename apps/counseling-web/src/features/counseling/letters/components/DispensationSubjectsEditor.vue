<script setup lang="ts">
import { ref } from 'vue'
import { Plus, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { toast } from 'vue-sonner'
import StudentPickerField from '@/features/counseling/references/components/StudentPickerField.vue'
import type { StudentSearchItem } from '@/features/counseling/references/types'
import type { DispensationSubjectDraft, LetterSubjectKind } from '../types'

const props = defineProps<{
  subjectKind: LetterSubjectKind
  subjects: readonly DispensationSubjectDraft[]
  errorMessage?: string
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:subjectKind': [value: LetterSubjectKind]
  'update:subjects': [value: DispensationSubjectDraft[]]
}>()

const pendingStudentId = ref('')

function changeKind(
  next: string | number | bigint | Record<string, unknown> | null,
) {
  if (next !== 'STUDENT' && next !== 'EXTERNAL_PERSON') return
  if (next === props.subjectKind) return
  emit('update:subjectKind', next)
  emit(
    'update:subjects',
    next === 'EXTERNAL_PERSON'
      ? [{ studentId: '', name: '', classOrRole: '', institution: '' }]
      : [],
  )
}

function addStudentSubject(student: StudentSearchItem | null) {
  pendingStudentId.value = ''
  if (!student) return
  if (props.subjects.some((item) => item.studentId === student.id)) {
    toast.info('Santri tersebut sudah ada dalam daftar subjek.')
    return
  }
  emit('update:subjects', [
    ...props.subjects,
    {
      studentId: student.id,
      name: student.fullName ?? student.nis,
      classOrRole: student.classroomName ?? '',
      institution: '',
    },
  ])
}

function addExternalRow() {
  emit('update:subjects', [
    ...props.subjects,
    { studentId: '', name: '', classOrRole: '', institution: '' },
  ])
}

function updateRow(
  index: number,
  field: keyof DispensationSubjectDraft,
  value: string,
) {
  emit(
    'update:subjects',
    props.subjects.map((row, idx) =>
      idx === index ? { ...row, [field]: value } : row,
    ),
  )
}

function removeRow(index: number) {
  emit(
    'update:subjects',
    props.subjects.filter((_, idx) => idx !== index),
  )
}
</script>

<template>
  <div class="space-y-4 rounded-md border bg-muted/20 p-4">
    <div class="grid items-end gap-4 sm:grid-cols-2">
      <FloatingLabelField
        label="Jenis Subjek Dispensasi"
        floating
      >
        <Select
          :model-value="subjectKind"
          :disabled="disabled"
          @update:model-value="changeKind"
        >
          <SelectTrigger class="w-full">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="STUDENT">Santri Madrasah</SelectItem>
            <SelectItem value="EXTERNAL_PERSON">Pihak Eksternal</SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>

      <StudentPickerField
        v-if="subjectKind === 'STUDENT'"
        name="_dispensationStudentAdd"
        label="Tambah Santri ke Daftar"
        :model-value="pendingStudentId"
        :disabled="disabled"
        placeholder="Pilih santri untuk ditambahkan"
        @select="addStudentSubject"
      />

      <div
        v-else
        class="flex sm:justify-end"
      >
        <Button
          type="button"
          variant="outline"
          size="sm"
          data-testid="add-external-subject-button"
          :disabled="disabled"
          @click="addExternalRow"
        >
          <Plus aria-hidden="true" />
          Tambah Peserta Eksternal
        </Button>
      </div>
    </div>

    <p
      v-if="errorMessage"
      class="text-xs text-destructive"
      role="alert"
    >
      {{ errorMessage }}
    </p>

    <p
      v-if="subjects.length === 0"
      class="text-xs text-muted-foreground"
    >
      Belum ada subjek dipilih. Tambahkan minimal 1 subjek dispensasi.
    </p>

    <div
      v-else
      class="space-y-2"
    >
      <div
        v-for="(row, idx) in subjects"
        :key="`${subjectKind}-${idx}-${row.studentId}`"
        class="grid items-center gap-2 rounded border bg-card p-3 sm:grid-cols-12"
      >
        <div class="text-xs font-medium text-muted-foreground sm:col-span-1">
          #{{ idx + 1 }}
        </div>

        <div class="sm:col-span-4">
          <p
            v-if="subjectKind === 'STUDENT'"
            class="text-sm font-medium"
          >
            {{ row.name || row.studentId }}
          </p>
          <Input
            v-else
            :model-value="row.name"
            maxlength="150"
            placeholder="Nama lengkap (wajib)"
            :aria-label="`Nama peserta ${idx + 1}`"
            :disabled="disabled"
            @update:model-value="updateRow(idx, 'name', String($event))"
          />
        </div>

        <div class="sm:col-span-3">
          <Input
            :model-value="row.classOrRole"
            maxlength="100"
            placeholder="Kelas / Jabatan"
            :aria-label="`Kelas atau jabatan peserta ${idx + 1}`"
            :disabled="disabled"
            @update:model-value="updateRow(idx, 'classOrRole', String($event))"
          />
        </div>

        <div class="sm:col-span-3">
          <Input
            :model-value="row.institution"
            maxlength="200"
            placeholder="Asal Instansi"
            :aria-label="`Instansi peserta ${idx + 1}`"
            :disabled="disabled"
            @update:model-value="updateRow(idx, 'institution', String($event))"
          />
        </div>

        <div class="flex justify-end sm:col-span-1">
          <Button
            type="button"
            variant="ghost"
            size="icon"
            class="text-destructive hover:bg-destructive/10 hover:text-destructive"
            :aria-label="`Hapus subjek ${idx + 1}`"
            :disabled="disabled"
            @click="removeRow(idx)"
          >
            <Trash2 aria-hidden="true" />
          </Button>
        </div>
      </div>
    </div>
  </div>
</template>
