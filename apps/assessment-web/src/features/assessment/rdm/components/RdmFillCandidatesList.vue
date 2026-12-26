<script setup lang="ts">
import { AlertCircle, AlertTriangle, Loader2 } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { ASSESSMENT_TYPE_LABELS } from '@/features/assessment/assessment-item'
import { RDM_MAX_SUMMATIVE_ITEMS } from '../schemas/rdmFillSchema'
import type { RdmCandidateItemDto, RdmKind } from '../types'

defineProps<{
  loading: boolean
  templateKind: RdmKind
  summativeCandidates: RdmCandidateItemDto[]
  sasCandidates: RdmCandidateItemDto[]
  selectedIds: string[]
  selectionError: string | null
}>()

const emit = defineEmits<{
  toggle: [id: string]
  clear: []
}>()
</script>

<template>
  <div
    v-if="loading"
    class="flex items-center gap-2 text-control text-muted-foreground"
  >
    <Loader2 class="size-4 animate-spin" />
    Memuat daftar penilaian...
  </div>

  <div
    v-else
    class="space-y-2"
  >
    <template v-if="templateKind === 'summative'">
      <div class="flex items-center justify-between gap-2">
        <span class="text-control font-medium">Pilih Penilaian Sumatif</span>
        <div class="flex items-center gap-2">
          <span class="text-control text-muted-foreground">
            Dipilih: {{ selectedIds.length }}/{{ RDM_MAX_SUMMATIVE_ITEMS }}
          </span>
          <Button
            v-if="selectedIds.length > 0"
            type="button"
            variant="ghost"
            size="sm"
            @click="emit('clear')"
          >
            Kosongkan
          </Button>
        </div>
      </div>

      <div
        v-if="summativeCandidates.length === 0"
        class="rounded-md border bg-muted/30 p-3 text-control text-muted-foreground"
      >
        Belum ada penilaian sumatif untuk jadwal mengajar ini.
      </div>

      <div
        v-else
        class="max-h-56 space-y-1.5 overflow-y-auto rounded-md border p-2"
      >
        <label
          v-for="item in summativeCandidates"
          :key="item.id"
          class="flex cursor-pointer items-center gap-3 rounded-md px-2 py-1.5 text-control hover:bg-muted/30"
        >
          <Checkbox
            :model-value="selectedIds.includes(item.id)"
            @update:model-value="emit('toggle', item.id)"
          />
          <span class="min-w-0 flex-1 truncate font-medium">
            {{ item.name }}
          </span>
          <span class="shrink-0 text-muted-foreground">
            {{ ASSESSMENT_TYPE_LABELS[item.type] }}
          </span>
        </label>
      </div>
    </template>

    <template v-else>
      <div
        v-if="sasCandidates.length === 1"
        class="rounded-md border bg-muted/30 px-3 py-2 text-control"
      >
        Penilaian SAS:
        <span class="font-medium">{{ sasCandidates[0]?.name }}</span>
      </div>
      <Alert
        v-else
        class="border-warning/30 bg-warning/10 text-warning"
      >
        <AlertTriangle class="size-4" />
        <AlertDescription class="text-warning">
          <template v-if="sasCandidates.length === 0">
            Nilai ASAS kelas ini belum ada. Nilai ujian masuk ke rapor otomatis
            setelah dirilis di Istiqra.
          </template>
          <template v-else>
            Kelas ini punya {{ sasCandidates.length }} kolom ASAS di rapor,
            padahal template hanya menerima satu. Minta admin merapikan kolom
            ASAS kelas ini.
          </template>
        </AlertDescription>
      </Alert>
    </template>

    <Alert
      v-if="selectionError"
      variant="destructive"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>{{ selectionError }}</AlertDescription>
    </Alert>
  </div>
</template>
