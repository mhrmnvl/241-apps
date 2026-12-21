<script setup lang="ts">
import { computed, useId } from 'vue'
import { AppCombobox } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'

const props = defineProps<{
  subjects: { subjectId: string; name: string }[]
  disabled?: boolean
  fullWidth?: boolean
}>()

const subjectId = defineModel<string>({ required: true })
const id = useId()

const options = computed(() =>
  props.subjects.map((s) => ({ value: s.subjectId, label: s.name })),
)

function select(value: string | null) {
  if (value) subjectId.value = value
}
</script>

<template>
  <FloatingLabelField
    label="Mata Pelajaran"
    :for="`${id}-subject`"
    :class="fullWidth ? 'w-full' : 'w-fit min-w-44 max-w-64'"
    floating
  >
    <AppCombobox
      :clearable="false"
      :model-value="subjectId"
      :options="options"
      :disabled="disabled"
      placeholder="Pilih mapel"
      search-placeholder="Cari mapel..."
      empty-text="Mapel tidak ditemukan."
      @update:model-value="select"
    />
  </FloatingLabelField>
</template>
