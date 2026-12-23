<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type {
  Incident,
  IncidentEvidence,
} from '@/features/counseling/incidents/types'

defineProps<{
  incidents: readonly Incident[]
  evidences: readonly IncidentEvidence[]
  selectedIncidentId: string
  selectedEvidenceId: string
  linkedEvidenceIds: ReadonlySet<string>
  label: string
  includeInPrint: boolean
  incidentsLoading: boolean
  evidencesLoading: boolean
  hasQueryError: boolean
  submitting?: boolean
}>()

const emit = defineEmits<{
  'update:selectedIncidentId': [value: string]
  'update:selectedEvidenceId': [value: string]
  'update:label': [value: string]
  'update:includeInPrint': [value: boolean]
  retry: []
}>()
</script>

<template>
  <Alert
    v-if="hasQueryError"
    variant="destructive"
    role="alert"
  >
    <AlertTitle>Gagal memuat data bukti insiden</AlertTitle>
    <AlertDescription class="flex items-center justify-between gap-2">
      <span>Daftar insiden atau bukti tidak dapat diambil.</span>
      <Button
        type="button"
        variant="outline"
        size="sm"
        @click="emit('retry')"
      >
        Muat Ulang
      </Button>
    </AlertDescription>
  </Alert>

  <FloatingField
    name="_linkIncidentId"
    label="Pilih Insiden Santri"
    always-float
  >
    <Select
      :model-value="selectedIncidentId"
      :disabled="submitting || incidentsLoading"
      @update:model-value="
        (val) => {
          emit('update:selectedIncidentId', String(val))
          emit('update:selectedEvidenceId', '')
        }
      "
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih catatan insiden" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="inc in incidents"
          :key="inc.id"
          :value="inc.id"
        >
          {{ formatDate(inc.occurredOn) }} · {{ inc.summary }} ({{
            inc.evidenceCount
          }}
          bukti)
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <p
    v-if="!incidentsLoading && !hasQueryError && incidents.length === 0"
    class="text-sm text-muted-foreground"
  >
    Santri belum memiliki catatan insiden untuk ditautkan.
  </p>

  <template v-if="!hasQueryError">
    <div
      v-if="evidencesLoading && selectedIncidentId"
      class="space-y-2"
    >
      <Skeleton class="h-12 w-full" />
      <Skeleton class="h-12 w-full" />
    </div>

    <p
      v-else-if="selectedIncidentId && evidences.length === 0"
      class="text-sm text-muted-foreground"
    >
      Insiden terpilih belum memiliki berkas bukti.
    </p>

    <div
      v-else-if="evidences.length > 0"
      class="max-h-56 space-y-2 overflow-auto pr-1"
    >
      <button
        v-for="ev in evidences"
        :key="ev.id"
        type="button"
        :disabled="linkedEvidenceIds.has(ev.id)"
        :class="[
          'flex w-full items-center justify-between gap-2 rounded-md border p-3 text-left text-sm transition-colors',
          selectedEvidenceId === ev.id
            ? 'border-primary bg-primary/5'
            : 'hover:bg-muted/30',
          linkedEvidenceIds.has(ev.id) && 'cursor-not-allowed opacity-60',
        ]"
        @click="emit('update:selectedEvidenceId', ev.id)"
      >
        <div class="min-w-0">
          <p class="truncate font-medium">
            {{ ev.caption || ev.attachment.originalName }}
          </p>
          <p class="text-xs text-muted-foreground">
            {{ ev.attachment.originalName }}
          </p>
        </div>
        <span
          v-if="linkedEvidenceIds.has(ev.id)"
          class="shrink-0 text-xs text-muted-foreground"
        >
          Sudah ditautkan
        </span>
      </button>
    </div>
  </template>

  <FloatingField
    name="_linkLabel"
    label="Label Lampiran"
    always-float
  >
    <FormControl>
      <Input
        :model-value="label"
        maxlength="200"
        placeholder="Gunakan keterangan bukti jika dikosongkan"
        :disabled="submitting"
        @update:model-value="emit('update:label', String($event))"
      />
    </FormControl>
  </FloatingField>

  <Label class="flex cursor-pointer items-center gap-2 text-sm font-normal">
    <Checkbox
      :model-value="includeInPrint"
      :disabled="submitting"
      @update:model-value="emit('update:includeInPrint', Boolean($event))"
    />
    <span>Sertakan dalam lampiran cetak PDF</span>
  </Label>
</template>
