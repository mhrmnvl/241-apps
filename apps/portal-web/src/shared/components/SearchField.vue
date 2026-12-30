<script setup lang="ts">
import { SearchInput } from '@mts241alikhlash/ui'
import { useId } from 'vue'

defineOptions({ inheritAttrs: false })
defineProps<{ label: string; placeholder: string }>()

const model = defineModel<string>({ required: true })
const id = useId()
</script>

<template>
  <div class="grid w-full gap-1.5">
    <label
      :for="id"
      class="text-control font-semibold"
      >{{ label }}</label
    >
    <SearchInput
      v-bind="$attrs"
      :id="id"
      v-model="model"
      :label="label"
      :placeholder="placeholder"
      class="sm:w-full"
    />
  </div>
</template>
