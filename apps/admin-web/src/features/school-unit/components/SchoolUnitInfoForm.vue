<script setup lang="ts">
import { computed, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { schoolUnitTypeApi } from '@/features/school-unit-type/api/schoolUnitTypeApi'
import {
  INFO_BOTTOM_FIELDS,
  INFO_TOP_FIELDS,
  STATUS_OPTIONS,
} from '../constants'
import { schoolUnitInfoSchema } from '../schemas/schoolUnitSchemas'
import type { CreateSchoolUnitPayload, SchoolUnitProfile } from '../types'
import { queryKeys } from '@/shared/queryKeys'

const props = defineProps<{
  schoolUnit: SchoolUnitProfile
  formError: string | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  save: [payload: CreateSchoolUnitPayload]
}>()

const typesQuery = useQuery({
  queryKey: queryKeys.schoolUnitTypes,
  queryFn: schoolUnitTypeApi.list,
})

const typeOptions = computed(() =>
  (typesQuery.data.value ?? []).map((item) => ({
    value: item.id,
    label: `${item.code} — ${item.name}`,
  })),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: schoolUnitInfoSchema(() => props.schoolUnit),
  initialValues: {
    name: '',
    surname: '',
    nsm: '',
    npsn: '',
    status: 'PRIVATE' as const,
    typeId: null as string | null,
    npwp: '',
    phone: '',
    email: '',
    website: '',
  },
})

watch(
  () => props.schoolUnit,
  (unit) => {
    resetForm({
      values: {
        name: unit.name,
        surname: unit.surname,
        nsm: unit.nsm,
        npsn: unit.npsn,
        status: unit.status,
        typeId: unit.typeId,
        npwp: unit.npwp,
        phone: unit.phone,
        email: unit.email,
        website: unit.website,
      },
    })
  },
  { immediate: true, deep: true },
)

const onSave = handleSubmit((values) => {
  emit('save', {
    name: values.name,
    surname: values.surname,
    nsm: values.nsm,
    npsn: values.npsn,
    status: values.status,
    typeId: values.typeId || null,
    npwp: values.npwp,
    phone: values.phone,
    email: values.email,
    website: values.website,
  })
})
</script>

<template>
  <form
    class="space-y-4"
    @submit.prevent="onSave"
  >
    <Alert
      v-if="formError"
      variant="destructive"
      role="alert"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>{{ formError }}</AlertDescription>
    </Alert>

    <div class="grid gap-4 md:grid-cols-2">
      <FloatingField
        v-for="field in INFO_TOP_FIELDS"
        :key="field.name"
        v-slot="{ componentField }"
        :name="field.name"
        :label="field.label"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            :disabled="isSaving"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ value, handleChange }"
        name="status"
        label="Status"
        always-float
        required
      >
        <Select
          :model-value="value"
          :disabled="isSaving"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Pilih status" />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="option in STATUS_OPTIONS"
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
        name="typeId"
        label="Jenjang"
        always-float
      >
        <Select
          :model-value="value ?? ''"
          :disabled="Boolean(schoolUnit.id) || isSaving"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Pilih tipe unit sekolah" />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="option in typeOptions"
              :key="option.value"
              :value="option.value"
            >
              {{ option.label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingField>

      <FloatingField
        v-for="field in INFO_BOTTOM_FIELDS"
        :key="field.name"
        v-slot="{ componentField }"
        :name="field.name"
        :label="field.label"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            :disabled="isSaving"
          />
        </FormControl>
      </FloatingField>
    </div>
  </form>
</template>
