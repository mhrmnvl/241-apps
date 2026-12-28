<script setup lang="ts">
import { Plus, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { LetterType } from '../types'

const props = defineProps<{
  letterType: LetterType
  commitments: readonly string[]
  commitmentsError?: string
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:commitments': [value: string[]]
}>()

function addCommitment() {
  if (props.commitments.length >= 15) return
  emit('update:commitments', [...props.commitments, ''])
}

function updateCommitment(index: number, value: string) {
  emit(
    'update:commitments',
    props.commitments.map((item, idx) => (idx === index ? value : item)),
  )
}

function removeCommitment(index: number) {
  emit(
    'update:commitments',
    props.commitments.filter((_, idx) => idx !== index),
  )
}
</script>

<template>
  <div class="space-y-4">
    <div class="grid gap-4 sm:grid-cols-2">
      <FloatingField
        v-if="letterType === 'WARNING_LETTER'"
        v-slot="{ value, handleChange }"
        name="warningLevel"
        label="Tingkat Surat Peringatan"
        always-float
        required
      >
        <Select
          :model-value="String(value ?? 1)"
          :disabled="disabled"
          @update:model-value="handleChange(Number($event))"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem value="1">Surat Peringatan I (SP I)</SelectItem>
            <SelectItem value="2">Surat Peringatan II (SP II)</SelectItem>
            <SelectItem value="3">Surat Peringatan III (SP III)</SelectItem>
          </SelectContent>
        </Select>
      </FloatingField>

      <div
        :class="letterType === 'STATEMENT_LETTER' ? 'sm:col-span-2' : undefined"
      >
        <FloatingField
          v-slot="{ componentField }"
          name="ethicsArticle"
          label="Pasal Tata Tertib / Pelanggaran"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              maxlength="120"
              placeholder="Contoh: Pasal 12 Ayat 1"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>
      </div>
    </div>

    <FloatingField
      v-slot="{ componentField }"
      name="ethicsDescription"
      label="Uraian Pelanggaran"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="3"
          maxlength="1000"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-if="letterType === 'WARNING_LETTER'"
      v-slot="{ componentField }"
      name="escalationNote"
      label="Catatan Eskalasi"
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="2"
          maxlength="500"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <template v-else-if="letterType === 'STATEMENT_LETTER'">
      <div class="space-y-3 rounded-md border bg-muted/20 p-4">
        <div class="flex items-center justify-between gap-2">
          <p class="text-sm font-semibold">Butir Pernyataan &amp; Komitmen</p>
          <Button
            type="button"
            variant="outline"
            size="sm"
            :disabled="disabled || commitments.length >= 15"
            @click="addCommitment"
          >
            <Plus aria-hidden="true" />
            Tambah Butir
          </Button>
        </div>

        <p
          v-if="commitmentsError"
          class="text-xs text-destructive"
          role="alert"
        >
          {{ commitmentsError }}
        </p>

        <div
          v-for="(item, idx) in commitments"
          :key="idx"
          class="flex items-center gap-2"
        >
          <span class="w-6 text-xs text-muted-foreground tabular-nums">
            {{ idx + 1 }}.
          </span>
          <Input
            :model-value="item"
            maxlength="300"
            :aria-label="`Butir komitmen ${idx + 1}`"
            :disabled="disabled"
            @update:model-value="updateCommitment(idx, String($event))"
          />
          <Button
            type="button"
            variant="ghost"
            size="icon"
            class="text-destructive hover:bg-destructive-soft hover:text-destructive"
            :disabled="disabled || commitments.length <= 1"
            :aria-label="`Hapus butir ${idx + 1}`"
            @click="removeCommitment(idx)"
          >
            <Trash2 aria-hidden="true" />
          </Button>
        </div>
      </div>

      <FloatingField
        v-slot="{ componentField }"
        name="consequenceNote"
        label="Konsekuensi Pelanggaran Pernyataan"
      >
        <FormControl>
          <Textarea
            v-bind="componentField"
            rows="2"
            maxlength="500"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </template>
  </div>
</template>
