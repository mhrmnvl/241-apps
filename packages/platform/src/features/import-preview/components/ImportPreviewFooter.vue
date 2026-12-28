<script setup lang="ts">
import {
  AlertCircle,
  AlertTriangle,
  CheckCircle2,
  ChevronDown,
  Loader2,
} from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { DialogFooter } from '@mts241alikhlash/ui/dialog'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@mts241alikhlash/ui/dropdown-menu'

defineProps<{
  willProcess: number
  skipConflicts: number
  failedRows: number
  loading: boolean
}>()

const emit = defineEmits<{
  cancel: []
  setAll: [action: 'update' | 'skip']
  apply: []
}>()
</script>

<template>
  <DialogFooter
    standard
    class="flex-col justify-between gap-4 sm:flex-row sm:items-center"
  >
    <div
      class="flex flex-wrap items-center justify-center gap-2 text-xs sm:justify-start"
    >
      <div
        class="flex min-h-[var(--control-h-md,2rem)] select-none items-center gap-1.5 rounded-md border border-success/30 bg-success-soft px-3 font-medium text-foreground"
      >
        <CheckCircle2 class="h-4 w-4 shrink-0 text-success" />
        <span>{{ willProcess }} akan diproses</span>
      </div>
      <div
        class="flex min-h-[var(--control-h-md,2rem)] select-none items-center gap-1.5 rounded-md border border-warning/30 bg-warning-soft px-3 font-medium text-foreground"
      >
        <AlertTriangle class="h-4 w-4 shrink-0 text-warning" />
        <span>{{ skipConflicts }} akan dilewati</span>
      </div>
      <div
        class="flex min-h-[var(--control-h-md,2rem)] select-none items-center gap-1.5 rounded-md border border-destructive/30 bg-destructive-soft px-3 font-medium text-foreground"
      >
        <AlertCircle class="h-4 w-4 shrink-0 text-destructive" />
        <span>{{ failedRows }} gagal</span>
      </div>
    </div>

    <div
      class="flex w-full items-center justify-between gap-2 sm:w-auto sm:justify-end"
    >
      <Button
        type="button"
        variant="outline"
        :disabled="loading"
        @click="emit('cancel')"
      >
        Batal
      </Button>
      <div class="flex items-center gap-2">
        <DropdownMenu>
          <DropdownMenuTrigger
            :disabled="loading"
            as-child
          >
            <Button
              type="button"
              variant="outline"
              class="gap-1.5"
            >
              Pilihan Cepat
              <ChevronDown class="h-4 w-4" />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent
            align="end"
            class="z-[60]"
          >
            <DropdownMenuItem @click="emit('setAll', 'update')">
              Perbarui Semua
            </DropdownMenuItem>
            <DropdownMenuItem @click="emit('setAll', 'skip')">
              Lewati Semua
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>

        <Button
          type="button"
          :disabled="loading"
          @click="emit('apply')"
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
</template>
