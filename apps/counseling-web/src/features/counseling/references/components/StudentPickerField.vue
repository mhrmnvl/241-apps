<script setup lang="ts">
import { ref } from 'vue'
import { FloatingField } from '@mts241alikhlash/ui/form'
import { useStudentSearchQuery } from '../composables/useCounselingReferences'
import type { StudentSearchItem } from '../types'
import StudentPickerSelect from './StudentPickerSelect.vue'

const props = withDefaults(
  defineProps<{
    name?: string
    label?: string
    modelValue?: string | null
    required?: boolean
    disabled?: boolean
    placeholder?: string
    searchPlaceholder?: string
    limit?: number
    debounceMs?: number
  }>(),
  {
    name: 'studentId',
    label: 'Santri',
    modelValue: undefined,
    required: false,
    disabled: false,
    placeholder: 'Pilih santri',
    searchPlaceholder: 'Cari nama atau NIS santri...',
    limit: 20,
    debounceMs: 250,
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: string]
  select: [student: StudentSearchItem | null]
}>()

const searchTerm = ref('')

const {
  data: studentsData,
  isPending,
  isFetching,
  isError,
  refetch,
} = useStudentSearchQuery(searchTerm, {
  limit: props.limit,
  debounceMs: props.debounceMs,
})

function resolveValue(fieldValue: string | number | null | undefined): string {
  if (props.modelValue !== undefined) return props.modelValue ?? ''
  return typeof fieldValue === 'string' ? fieldValue : ''
}

function onSelect(
  payload: { id: string; student: StudentSearchItem | null },
  handleChange: (value: string) => void,
) {
  handleChange(payload.id)
  emit('update:modelValue', payload.id)
  emit('select', payload.student)
}
</script>

<template>
  <FloatingField
    v-slot="{ value, handleChange }"
    :name="name"
    :label="label"
    always-float
    :required="required"
  >
    <StudentPickerSelect
      :student-id="resolveValue(value)"
      :students="studentsData ?? []"
      :search-term="searchTerm"
      :is-pending="isPending"
      :is-fetching="isFetching"
      :is-error="isError"
      :disabled="disabled"
      :placeholder="placeholder"
      :search-placeholder="searchPlaceholder"
      @update:search-term="searchTerm = $event"
      @retry="refetch()"
      @select="onSelect($event, handleChange)"
    />
  </FloatingField>
</template>
