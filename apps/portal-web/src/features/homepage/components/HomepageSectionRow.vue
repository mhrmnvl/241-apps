<script setup lang="ts">
import { watch } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import {
  homepageSectionSchema,
  type HomepageSectionFormValues,
} from '../schemas/homepageSectionSchema'
import { SECTION_TITLES, type HomepageSectionSetting } from '../types'

const props = defineProps<{
  section: HomepageSectionSetting
  disabled: boolean
}>()

const emit = defineEmits<{
  save: [payload: { key: string; itemCount: number; isEnabled: boolean }]
}>()

const { values, setFieldValue, resetForm, handleSubmit } =
  useForm<HomepageSectionFormValues>({
    validationSchema: toTypedSchema(homepageSectionSchema),
    initialValues: {
      itemCount: String(props.section.itemCount),
      isEnabled: props.section.isEnabled,
    },
  })

watch(
  () => props.section,
  (next) => {
    resetForm({
      values: {
        itemCount: String(next.itemCount),
        isEnabled: next.isEnabled,
      },
    })
  },
)

const onSubmit = handleSubmit((formValues) => {
  emit('save', {
    key: props.section.key,
    itemCount: Number(formValues.itemCount),
    isEnabled: formValues.isEnabled,
  })
})
</script>

<template>
  <form
    class="flex flex-wrap items-end gap-4 rounded-md border p-4"
    @submit="onSubmit"
  >
    <div class="min-w-44 flex-1">
      <p class="font-medium">
        {{ SECTION_TITLES[section.key] ?? section.key }}
      </p>
      <p class="text-xs text-muted-foreground">
        Urutan {{ section.displayOrder }}
      </p>
    </div>

    <div class="w-32">
      <FloatingField
        v-slot="{ componentField }"
        name="itemCount"
        label="Jumlah item"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            type="number"
            min="1"
            max="12"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </div>

    <div class="space-y-1.5">
      <Label :for="`enabled-${section.key}`">Tampilkan</Label>
      <div class="flex h-[var(--control-h-md,2rem)] items-center">
        <Switch
          :id="`enabled-${section.key}`"
          :model-value="values.isEnabled"
          :disabled="disabled"
          @update:model-value="setFieldValue('isEnabled', Boolean($event))"
        />
      </div>
    </div>

    <Button
      type="submit"
      :disabled="disabled"
    >
      Simpan
    </Button>
  </form>
</template>
