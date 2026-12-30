<script setup lang="ts" generic="T extends string | number">
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { useId } from 'vue'

defineOptions({ inheritAttrs: false })

defineProps<{ label: string }>()

const model = defineModel<T>({ required: true })
const id = useId()
</script>

<template>
  <FloatingLabelField
    :label="label"
    :for="id"
    :floating="model !== ''"
    class="w-full"
  >
    <Input
      v-bind="$attrs"
      :id="id"
      v-model="model"
    />
  </FloatingLabelField>
</template>
