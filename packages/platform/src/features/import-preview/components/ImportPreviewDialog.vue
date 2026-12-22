<script setup lang="ts" generic="TData extends object">
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { Loader2 } from '@lucide/vue'
import { DataTable } from '@mts241alikhlash/ui'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { Progress } from '@mts241alikhlash/ui/progress'
import { buildImportColumns } from '../logic/buildImportColumns'
import { buildResolveDecisions } from '../logic/buildResolveDecisions'
import type {
  ImportColumnDescriptor,
  ImportPreviewRow,
  ImportResolveDecision,
} from '../types'

import ImportPreviewFooter from './ImportPreviewFooter.vue'

const props = defineProps<{
  open: boolean
  rows: ImportPreviewRow<TData>[]
  columns: ImportColumnDescriptor[]
  loading: boolean
  progress?: number
  defaultAction?: 'update' | 'skip'
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  resolve: [decisions: ImportResolveDecision<TData>[]]
}>()

const open = computed({
  get: () => props.open,
  set: (val: boolean) => emit('update:open', val),
})

const actions = ref<Record<number, 'update' | 'skip'>>({})

watch(
  () => props.rows,
  (rows) => {
    const initial: Record<number, 'update' | 'skip'> = {}
    for (const row of rows) {
      if (row.status === 'CONFLICT') {
        initial[row.row] = props.defaultAction ?? 'skip'
      }
    }
    actions.value = initial
  },
  { immediate: true },
)

function setAll(action: 'update' | 'skip') {
  const next: Record<number, 'update' | 'skip'> = { ...actions.value }
  for (const row of props.rows) {
    if (row.status === 'CONFLICT') next[row.row] = action
  }
  actions.value = next
}

const estimate = ref(0)
let estimateTimer: ReturnType<typeof setInterval> | undefined

function stopEstimate() {
  clearInterval(estimateTimer)
}

watch(
  () => props.loading,
  (isLoading) => {
    stopEstimate()
    estimate.value = 0
    if (!isLoading || props.progress !== undefined) return
    estimateTimer = setInterval(() => {
      estimate.value += (90 - estimate.value) / 10
    }, 200)
  },
)

onBeforeUnmount(stopEstimate)

const summary = computed(() => {
  let willProcess = 0
  let skipConflicts = 0
  let failedRows = 0
  for (const row of props.rows) {
    if (row.status === 'SUCCESS') {
      willProcess++
    } else if (row.status === 'CONFLICT') {
      if (actions.value[row.row] === 'update') willProcess++
      else skipConflicts++
    } else {
      failedRows++
    }
  }
  return { willProcess, skipConflicts, failedRows }
})

function handleApply() {
  emit('resolve', buildResolveDecisions(props.rows, actions.value))
}

function handleOpenChange(val: boolean) {
  if (props.loading && !val) return
  open.value = val
}

const tableColumns = computed<DataTableColumnDef<ImportPreviewRow<TData>>[]>(
  () =>
    buildImportColumns<TData>({
      descriptors: props.columns,
      actions: actions.value,
      loading: props.loading,
      onActionChange: (row, action) => {
        actions.value = { ...actions.value, [row]: action }
      },
    }),
)
</script>

<template>
  <Dialog
    :open="open"
    @update:open="handleOpenChange"
  >
    <DialogContent
      class="flex max-h-[95vh] w-[98vw] flex-col overflow-hidden p-0 sm:max-w-[98vw]"
    >
      <DialogHeader standard>
        <DialogTitle>Pratinjau Impor</DialogTitle>
        <DialogDescription>
          Belum ada data yang disimpan. Periksa dulu, lalu klik
          <span class="font-medium text-foreground">Proses Impor</span> untuk
          menyimpannya.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <DataTable
          :key="Object.values(actions).join('-')"
          :columns="tableColumns"
          :data="rows"
          :is-loading="loading"
          max-height="400px"
          hide-pagination
          hide-per-page
        />
      </DialogBody>

      <div
        v-if="loading"
        class="shrink-0 space-y-2 px-6 pb-4"
        role="status"
        aria-live="polite"
      >
        <div class="flex items-center justify-between text-xs">
          <span class="flex items-center gap-2 font-medium">
            <Loader2 class="size-4 animate-spin" />
            Menyimpan {{ summary.willProcess }} baris...
          </span>
          <span class="text-muted-foreground">Jangan tutup jendela ini</span>
        </div>
        <Progress :model-value="progress ?? estimate" />
      </div>

      <ImportPreviewFooter
        :will-process="summary.willProcess"
        :skip-conflicts="summary.skipConflicts"
        :failed-rows="summary.failedRows"
        :loading="loading"
        @cancel="handleOpenChange(false)"
        @set-all="setAll"
        @apply="handleApply"
      />
    </DialogContent>
  </Dialog>
</template>
