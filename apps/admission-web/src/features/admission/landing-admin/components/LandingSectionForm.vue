<script setup lang="ts">
import { RotateCcw, Save } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { watch } from 'vue'
import type { LandingContent, LandingSectionKey } from '../../landing/types'
import type { LandingSectionConfig } from '../data/landingFormConfig'
import { useLandingSectionForm } from '../composables/useLandingSectionForm'
import type { LandingJson } from '../types'
import LandingFieldTree from './LandingFieldTree.vue'

const props = defineProps<{
  config: LandingSectionConfig
  initial: LandingContent[LandingSectionKey]
  defaults: LandingContent[LandingSectionKey]
  saving?: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  save: [content: LandingContent[LandingSectionKey]]
  dirty: [isDirty: boolean]
}>()

const form = useLandingSectionForm(props.config, props.initial, props.defaults)

watch(
  () => form.isDirty.value,
  (dirty) => emit('dirty', dirty),
  { immediate: true },
)

watch(
  () => props.initial,
  (next, prev) => {
    if (JSON.stringify(next) === JSON.stringify(prev)) return
    form.resetTo(next)
  },
)

function onFieldUpdate(path: string, value: LandingJson): void {
  form.setValue(path, value)
}

function submitSection(): void {
  if (!form.validateAll()) return
  const payload = JSON.parse(
    JSON.stringify(form.state.value),
  ) as LandingContent[LandingSectionKey]
  emit('save', payload)
}
</script>

<template>
  <Card
    gap="none"
    class="shrink-0"
  >
    <CardHeader standard>
      <div>
        <CardTitle size="md">{{ config.label }}</CardTitle>
        <CardDescription>{{ config.hint }}</CardDescription>
      </div>
    </CardHeader>

    <CardContent variant="standard">
      <LandingFieldTree
        :fields="config.fields"
        :state="form.state.value"
        :errors="form.errors.value"
        :disabled="disabled || saving"
        @update="onFieldUpdate"
      />
    </CardContent>

    <CardFooter
      v-if="!disabled"
      class="flex flex-wrap justify-between gap-2"
    >
      <Button
        type="button"
        variant="outline"
        :disabled="saving"
        @click="form.fillDefaults()"
      >
        <RotateCcw class="size-4" />
        Isi dengan bawaan
      </Button>
      <Button
        type="button"
        :disabled="!form.isDirty.value || saving"
        @click="submitSection"
      >
        <Save class="size-4" />
        {{ saving ? 'Menyimpan...' : 'Simpan draf' }}
      </Button>
    </CardFooter>
  </Card>
</template>
