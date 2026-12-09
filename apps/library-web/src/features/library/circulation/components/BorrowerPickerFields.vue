<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { BorrowerSearchItem } from '@/shared/api/referencesApi'
import { BORROWER_TYPE_LABELS } from '@/shared/labels'

defineProps<{
  borrowerSearch: string
  borrowers: readonly BorrowerSearchItem[]
  borrowersPending?: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:borrowerSearch': [value: string]
}>()
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="borrowerType"
      label="Tipe Peminjam"
      required
    >
      <Select
        :model-value="value"
        :disabled="disabled"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="(label, key) in BORROWER_TYPE_LABELS"
            :key="key"
            :value="key"
          >
            {{ label }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      name="borrowerSearch"
      label="Cari Nama / NIS Peminjam"
      always-float
    >
      <FormControl>
        <Input
          :model-value="borrowerSearch"
          :disabled="disabled"
          @update:model-value="emit('update:borrowerSearch', String($event))"
        />
      </FormControl>
    </FloatingField>
  </div>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="borrowerUserId"
    label="Pilih Peminjam"
    always-float
    required
  >
    <Select
      :model-value="value"
      :disabled="disabled || borrowersPending"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih santri atau pegawai" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="item in borrowers"
          :key="item.userId"
          :value="item.userId"
        >
          {{ item.displayName
          }}{{ item.identifier ? ` · ${item.identifier}` : '' }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>
</template>
