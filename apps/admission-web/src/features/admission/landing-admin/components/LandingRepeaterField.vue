<script setup lang="ts">
import { ArrowDown, ArrowUp, Plus, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { computed } from 'vue'
import type { LandingField } from '../data/landingFormConfig'
import { cloneLandingRecord, isLandingRecord } from '../domain/landingFormTree'
import type { LandingJson, LandingRecord } from '../types'
import LandingFieldTree from './LandingFieldTree.vue'

const props = defineProps<{
  field: Extract<LandingField, { kind: 'list' }>
  prefix: string
  items: LandingJson
  errors: Record<string, string>
  disabled?: boolean
}>()

const emit = defineEmits<{
  update: [path: string, value: LandingJson]
}>()

const listPath = computed(() =>
  props.prefix ? `${props.prefix}.${props.field.name}` : props.field.name,
)

const rows = computed<LandingRecord[]>(() =>
  Array.isArray(props.items)
    ? props.items.map((item) => (isLandingRecord(item) ? item : {}))
    : [],
)

function addRow(): void {
  if (rows.value.length >= props.field.max) return
  emit('update', listPath.value, [...rows.value, props.field.blank()])
}

function removeRow(index: number): void {
  if (rows.value.length <= props.field.min) return
  emit(
    'update',
    listPath.value,
    rows.value.filter((_, idx) => idx !== index),
  )
}

function moveRow(index: number, delta: -1 | 1): void {
  const target = index + delta
  if (target < 0 || target >= rows.value.length) return
  const next = cloneLandingRecord(rows.value)
  const [moved] = next.splice(index, 1)
  if (moved) next.splice(target, 0, moved)
  emit('update', listPath.value, next)
}

function rowTitle(row: LandingRecord, index: number): string {
  const raw = row[props.field.titleField]
  const text = typeof raw === 'string' ? raw.trim() : ''
  return text || `${props.field.itemLabel} ${index + 1}`
}
</script>

<template>
  <div class="space-y-3 rounded-lg border p-4">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <p class="text-sm font-semibold">{{ field.label }}</p>
        <p class="text-xs text-muted-foreground">
          {{ rows.length }} / {{ field.max }} {{ field.itemNoun }}
        </p>
      </div>
      <Button
        type="button"
        variant="outline"
        size="sm"
        :disabled="disabled || rows.length >= field.max"
        @click="addRow"
      >
        <Plus class="size-3.5" />
        Tambah {{ field.itemNoun }}
      </Button>
    </div>

    <p
      v-if="errors[listPath]"
      class="text-xs text-destructive"
    >
      {{ errors[listPath] }}
    </p>

    <div
      v-if="rows.length === 0"
      class="rounded-md border border-dashed p-4 text-center text-xs text-muted-foreground"
    >
      Belum ada {{ field.itemNoun }}.
    </div>

    <div
      v-for="(row, index) in rows"
      :key="index"
      class="space-y-3 rounded-md border bg-muted/20 p-4"
    >
      <div class="flex items-center justify-between gap-2">
        <p class="truncate text-sm font-medium">{{ rowTitle(row, index) }}</p>
        <div class="flex items-center gap-1">
          <Button
            type="button"
            variant="ghost"
            size="icon"
            :disabled="disabled || index === 0"
            aria-label="Geser ke atas"
            @click="moveRow(index, -1)"
          >
            <ArrowUp class="size-3.5" />
          </Button>
          <Button
            type="button"
            variant="ghost"
            size="icon"
            :disabled="disabled || index === rows.length - 1"
            aria-label="Geser ke bawah"
            @click="moveRow(index, 1)"
          >
            <ArrowDown class="size-3.5" />
          </Button>
          <Button
            type="button"
            variant="ghost"
            size="icon"
            :disabled="disabled || rows.length <= field.min"
            aria-label="Hapus item"
            @click="removeRow(index)"
          >
            <Trash2 class="size-3.5 text-destructive" />
          </Button>
        </div>
      </div>

      <LandingFieldTree
        :fields="field.fields"
        :state="row"
        :prefix="`${listPath}.${index}`"
        :errors="errors"
        :disabled="disabled"
        @update="(path, val) => emit('update', path, val)"
      />
    </div>
  </div>
</template>
