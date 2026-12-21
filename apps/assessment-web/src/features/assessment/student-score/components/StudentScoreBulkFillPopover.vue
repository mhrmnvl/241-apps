<script setup lang="ts">
import { ref } from 'vue'
import { CheckCheck } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from '@mts241alikhlash/ui/popover'

const props = defineProps<{
  maxScore: number
  disabled?: boolean
}>()

const emit = defineEmits<{
  apply: [score: number, onlyEmpty: boolean]
}>()

const open = ref(false)
const rawValue = ref('')
const onlyEmpty = ref(true)

function handleApply() {
  if (rawValue.value === '') return
  const parsed = Number(rawValue.value)
  if (Number.isNaN(parsed)) return
  const clamped = Math.min(Math.max(parsed, 0), props.maxScore)
  emit('apply', clamped, onlyEmpty.value)
  rawValue.value = ''
  open.value = false
}
</script>

<template>
  <Popover v-model:open="open">
    <PopoverTrigger as-child>
      <Button
        type="button"
        variant="outline"
        :disabled="disabled"
      >
        <CheckCheck />
        Isi Semua
      </Button>
    </PopoverTrigger>
    <PopoverContent
      align="end"
      class="w-60 space-y-3"
    >
      <form
        class="space-y-3"
        @submit.prevent="handleApply"
      >
        <FloatingLabelField
          label="Nilai"
          :floating="rawValue !== ''"
        >
          <Input
            v-model="rawValue"
            type="number"
            min="0"
            :max="maxScore"
            step="any"
            :placeholder="`0 - ${maxScore}`"
          />
        </FloatingLabelField>

        <label class="flex items-center gap-2 text-control">
          <Checkbox
            :model-value="onlyEmpty"
            @update:model-value="(v) => (onlyEmpty = Boolean(v))"
          />
          <span>Hanya yang masih kosong</span>
        </label>

        <Button
          type="submit"
          class="w-full"
          :disabled="rawValue === ''"
        >
          Terapkan
        </Button>
      </form>
    </PopoverContent>
  </Popover>
</template>
