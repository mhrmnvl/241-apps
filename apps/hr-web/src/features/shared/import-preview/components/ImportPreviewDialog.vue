<script setup lang="ts" generic="TData">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { Loader2 } from '@lucide/vue'
import { DataTable } from '@mts241alikhlash/ui'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { Progress } from '@mts241alikhlash/ui/progress'
import type { ImportColumnDescriptor, ImportPreviewRow } from '../types'
import { buildImportColumns } from '../logic/buildImportColumns'
import { buildResolveDecisions } from '../logic/buildResolveDecisions'
import ImportPreviewFooter from './ImportPreviewFooter.vue'

const props = defineProps<{
  rows: ImportPreviewRow<TData>[]
  columns: ImportColumnDescriptor[]
  loading: boolean
}>()

const emit = defineEmits<{
  resolve: [decisions: ReturnType<typeof buildResolveDecisions<TData>>]
}>()

const open = defineModel<boolean>('open', { default: false })
const actions = ref<Record<number, 'update' | 'skip'>>({})

watch(
  () => props.rows,
  (rows) => {
    actions.value = Object.fromEntries(rows.map((r) => [r.row, 'update']))
  },
  { immediate: true },
)

function setAll(action: 'update' | 'skip') {
  const next = { ...actions.value }
  for (const row of props.rows) next[row.row] = action
  actions.value = next
}

const progress = ref(0)
let progressTimer: ReturnType<typeof setInterval> | undefined

function stopProgressTimer() {
  if (progressTimer) {
    clearInterval(progressTimer)
    progressTimer = undefined
  }
}

watch(
  () => props.loading,
  (isLoading) => {
    stopProgressTimer()
    if (isLoading) {
      progress.value = 0
      progressTimer = setInterval(() => {
        progress.value = Math.min(
          90,
          progress.value + (90 - progress.value) / 10,
        )
      }, 200)
    } else {
      progress.value = 0
    }
  },
)

onBeforeUnmount(stopProgressTimer)

const summary = computed(() => {
  const successRows = props.rows.filter((r) => r.status === 'SUCCESS').length
  const updateConflicts = props.rows.filter(
    (r) => r.status === 'CONFLICT' && actions.value[r.row] === 'update',
  ).length
  const failedRows = props.rows.filter((r) => r.status === 'FAILED').length
  const skipConflicts = props.rows.filter(
    (r) => r.status === 'CONFLICT' && actions.value[r.row] === 'skip',
  ).length
  return {
    willProcess: successRows + updateConflicts,
    skipConflicts,
    failedRows,
  }
})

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
          :page-size="rows.length || 10"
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
        <Progress :model-value="progress" />
      </div>

      <ImportPreviewFooter
        :will-process="summary.willProcess"
        :skip-conflicts="summary.skipConflicts"
        :failed-rows="summary.failedRows"
        :loading="loading"
        @cancel="handleOpenChange(false)"
        @set-all="setAll"
        @apply="emit('resolve', buildResolveDecisions(props.rows, actions))"
      />
    </DialogContent>
  </Dialog>
</template>
