<script setup lang="ts">
import { computed } from 'vue'
import { AppCombobox } from '@mts241alikhlash/ui'
import type { ComboboxOption } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  useProvinces,
  useRegionChildren,
} from '../composables/useRegionOptions'
import type { RegionCodes, RegionNodeDto } from '../types'

const props = withDefaults(
  defineProps<{
    disabled?: boolean
    invalid?: boolean
    required?: boolean
  }>(),
  { disabled: false, invalid: false, required: true },
)

const model = defineModel<RegionCodes>({ required: true })

const provincesQuery = useProvinces()
const regenciesQuery = useRegionChildren(() => model.value.provinceCode)
const districtsQuery = useRegionChildren(() => model.value.regencyCode)
const villagesQuery = useRegionChildren(() => model.value.districtCode)

function toOptions(nodes: RegionNodeDto[] | undefined): ComboboxOption[] {
  return (nodes ?? []).map((node) => ({ value: node.code, label: node.name }))
}

const levels = computed(() => [
  {
    key: 'provinceCode' as const,
    label: 'Provinsi',
    options: toOptions(provincesQuery.data.value),
    disabled: props.disabled || provincesQuery.isLoading.value,
    value: model.value.provinceCode,
  },
  {
    key: 'regencyCode' as const,
    label: 'Kabupaten/Kota',
    options: toOptions(regenciesQuery.data.value),
    disabled:
      props.disabled ||
      !model.value.provinceCode ||
      regenciesQuery.isLoading.value,
    value: model.value.regencyCode,
  },
  {
    key: 'districtCode' as const,
    label: 'Kecamatan',
    options: toOptions(districtsQuery.data.value),
    disabled:
      props.disabled ||
      !model.value.regencyCode ||
      districtsQuery.isLoading.value,
    value: model.value.districtCode,
  },
  {
    key: 'villageCode' as const,
    label: 'Desa/Kelurahan',
    options: toOptions(villagesQuery.data.value),
    disabled:
      props.disabled ||
      !model.value.districtCode ||
      villagesQuery.isLoading.value,
    value: model.value.villageCode,
  },
])

function choose(index: number, raw: string | null): void {
  const code = raw ?? ''
  const next: RegionCodes = { ...model.value }
  if (index === 0) {
    next.provinceCode = code
    next.regencyCode = ''
    next.districtCode = ''
    next.villageCode = ''
  } else if (index === 1) {
    next.regencyCode = code
    next.districtCode = ''
    next.villageCode = ''
  } else if (index === 2) {
    next.districtCode = code
    next.villageCode = ''
  } else {
    next.villageCode = code
  }
  model.value = next
}
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingLabelField
      v-for="(level, index) in levels"
      :key="level.key"
      :label="level.label"
      :required="required"
      :floating="Boolean(level.value)"
      :error="
        invalid && !level.value ? `${level.label} wajib dipilih` : undefined
      "
      class="admission-field"
    >
      <AppCombobox
        :model-value="level.value"
        :options="level.options"
        :disabled="level.disabled"
        :aria-label="level.label"
        :placeholder="`Pilih ${level.label}`"
        :search-placeholder="`Cari ${level.label.toLowerCase()}...`"
        empty-text="Wilayah tidak ditemukan."
        @update:model-value="choose(index, $event)"
      />
    </FloatingLabelField>
  </div>
</template>
