<script setup lang="ts" generic="TData extends object">
import { computed, ref, watch } from 'vue'
import {
  AlertCircle,
  AlertTriangle,
  CheckCircle2,
  ChevronDown,
  Loader2,
} from '@lucide/vue'
import { DataTable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@mts241alikhlash/ui/dropdown-menu'
import { Progress } from '@mts241alikhlash/ui/progress'
import type { DataTableColumnDef } from '@/shared/table'
import { buildImportColumns } from '../logic/buildImportColumns'
import { buildResolveDecisions } from '../logic/buildResolveDecisions'
import type {
  ImportColumnDescriptor,
  ImportPreviewRow,
  ImportResolveDecision,
} from '../types'

const props = defineProps<{
  open: boolean
  rows: ImportPreviewRow<TData>[]
  columns: ImportColumnDescriptor[]
  loading: boolean
  progress: number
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
      if (row.status === 'CONFLICT') initial[row.row] = 'skip'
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

      <DialogFooter
        standard
        class="flex-col justify-between gap-4 sm:flex-row sm:items-center"
      >
        <div
          class="flex flex-wrap items-center justify-center gap-2 text-xs sm:justify-start"
        >
          <div
            class="flex min-h-8 items-center gap-1.5 rounded-md border border-success/30 bg-success/10 px-3 font-medium"
          >
            <CheckCircle2 class="size-4 shrink-0 text-success" />
            <span>{{ summary.willProcess }} akan diproses</span>
          </div>
          <div
            class="flex min-h-8 items-center gap-1.5 rounded-md border border-warning/30 bg-warning/10 px-3 font-medium"
          >
            <AlertTriangle class="size-4 shrink-0 text-warning" />
            <span>{{ summary.skipConflicts }} akan dilewati</span>
          </div>
          <div
            class="flex min-h-8 items-center gap-1.5 rounded-md border border-destructive/30 bg-destructive/10 px-3 font-medium"
          >
            <AlertCircle class="size-4 shrink-0 text-destructive" />
            <span>{{ summary.failedRows }} gagal</span>
          </div>
        </div>

        <div class="flex w-full items-center justify-between gap-2 sm:w-auto">
          <Button
            variant="outline"
            :disabled="loading"
            @click="handleOpenChange(false)"
          >
            Batal
          </Button>
          <div class="flex items-center gap-2">
            <DropdownMenu>
              <DropdownMenuTrigger
                :disabled="loading"
                as-child
              >
                <Button variant="outline">
                  Pilihan Cepat
                  <ChevronDown class="size-4" />
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent
                align="end"
                class="z-[60]"
              >
                <DropdownMenuItem @click="setAll('update')">
                  Perbarui Semua
                </DropdownMenuItem>
                <DropdownMenuItem @click="setAll('skip')">
                  Lewati Semua
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
            <Button
              :disabled="loading"
              @click="handleApply"
            >
              <Loader2
                v-if="loading"
                class="size-4 animate-spin"
              />
              {{ loading ? 'Memproses...' : 'Proses Impor' }}
            </Button>
          </div>
        </div>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
