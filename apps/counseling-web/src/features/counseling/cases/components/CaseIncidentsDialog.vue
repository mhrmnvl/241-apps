<script setup lang="ts">
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { incidentsService } from '@/features/counseling/incidents/services/incidentsService'
import {
  ETHICS_SEVERITY_LABELS,
  ETHICS_SEVERITY_VARIANTS,
  INCIDENT_KIND_LABELS,
} from '@/shared/labels'
import type { LinkedCaseIncident } from '../types'
import { queryKeys } from '@/shared/queryKeys'

const props = defineProps<{
  open: boolean
  studentId: string
  linkedIncidents: readonly LinkedCaseIncident[]
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [incidentIds: string[]]
}>()

const selectedIds = ref<string[]>([])

watch(
  () => [props.open, props.linkedIncidents] as const,
  ([isOpen, linked]) => {
    if (!isOpen) return
    selectedIds.value = linked.map((item) => item.id)
  },
  { immediate: true },
)

const incidentsQuery = useQuery({
  queryKey: queryKeys.studentIncidentsForCase(() => props.studentId),
  queryFn: () =>
    fetchAllPages((page, limit) =>
      incidentsService.list({ studentId: props.studentId, page, limit }),
    ),
  enabled: computed(() => props.open && props.studentId.trim().length > 0),
})

const availableIncidents = computed(() => incidentsQuery.data.value ?? [])

function toggleIncident(id: string, checked: boolean) {
  if (checked) {
    if (!selectedIds.value.includes(id)) {
      selectedIds.value = [...selectedIds.value, id]
    }
    return
  }
  selectedIds.value = selectedIds.value.filter((item) => item !== id)
}

function submitSelection() {
  emit('submit', selectedIds.value)
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Kelola Insiden Terkait</DialogTitle>
        <DialogDescription>
          Pilih catatan pelanggaran atau kesiangan siswa yang ditangani dalam
          kasus ini.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <Alert
          v-if="errorMessage"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ errorMessage }}</AlertDescription>
        </Alert>

        <div
          v-if="incidentsQuery.isPending.value"
          class="space-y-2"
        >
          <Skeleton class="h-14 w-full" />
          <Skeleton class="h-14 w-full" />
        </div>

        <Alert
          v-else-if="incidentsQuery.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat daftar insiden siswa</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Daftar insiden tidak dapat diambil saat ini.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void incidentsQuery.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <p
          v-else-if="availableIncidents.length === 0"
          class="text-sm text-muted-foreground"
        >
          Belum ada catatan pelanggaran atau kesiangan untuk siswa ini.
        </p>

        <div
          v-else
          class="max-h-80 space-y-2 overflow-auto pr-1"
        >
          <label
            v-for="item in availableIncidents"
            :key="item.id"
            class="flex cursor-pointer items-start gap-3 rounded-md border p-3 transition-colors hover:bg-muted/30"
          >
            <Checkbox
              :model-value="selectedIds.includes(item.id)"
              :disabled="submitting"
              @update:model-value="toggleIncident(item.id, Boolean($event))"
            />
            <div class="min-w-0 flex-1 space-y-1">
              <div class="flex flex-wrap items-center gap-2">
                <span class="text-sm font-medium">{{ item.summary }}</span>
                <Badge variant="outline">
                  {{ INCIDENT_KIND_LABELS[item.kind] }}
                </Badge>
                <Badge :variant="ETHICS_SEVERITY_VARIANTS[item.severity]">
                  {{ ETHICS_SEVERITY_LABELS[item.severity] }}
                </Badge>
              </div>
              <p class="text-xs text-muted-foreground tabular-nums">
                {{ formatDate(item.occurredOn) }} · {{ item.points }}
                poin
                {{ item.ethicsRuleCode ? `· ${item.ethicsRuleCode}` : '' }}
              </p>
            </div>
          </label>
        </div>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="submitting"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="
            submitting ||
            incidentsQuery.isPending.value ||
            incidentsQuery.isError.value
          "
          @click="submitSelection"
        >
          {{ submitting ? 'Menyimpan...' : 'Simpan Pilihan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
