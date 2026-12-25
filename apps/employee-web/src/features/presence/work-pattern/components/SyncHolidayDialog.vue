<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { CalendarPlus, Check } from '@lucide/vue'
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
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  fetchCalendarEntries,
  useAcademicYearLookup,
  useCalendarTypeLookup,
} from '@/features/lookup/composables/useLookups'
import { notifyEmployeeError } from '@/shared/api/errorMessage'
import { expandCalendarEntriesToDays } from '../schemas/workPatternSchemas'
import type { BulkNonWorkingDayItem } from '../types'

const props = defineProps<{
  open: boolean
  year: number
  isImporting: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  import: [days: BulkNonWorkingDayItem[]]
}>()

const yearsQuery = useAcademicYearLookup()
const typesQuery = useCalendarTypeLookup()

const selectedYearId = ref('')
const selectedTypeId = ref('')
const loadingPreview = ref(false)
const importPreview = ref<BulkNonWorkingDayItem[]>([])

const academicYears = computed(() => yearsQuery.data.value ?? [])
const calendarTypes = computed(() => typesQuery.data.value ?? [])

watch(
  () => [props.open, academicYears.value] as const,
  ([isOpen, list]) => {
    if (!isOpen) {
      importPreview.value = []
      selectedTypeId.value = ''
      return
    }
    if (!selectedYearId.value && list.length > 0) {
      const active = list.find((item) => item.isActive) ?? list[0]
      selectedYearId.value = active?.id ?? ''
    }
  },
  { immediate: true },
)

async function handlePreview() {
  if (!selectedYearId.value || !selectedTypeId.value) return
  loadingPreview.value = true
  try {
    const entries = await fetchCalendarEntries(
      selectedYearId.value,
      selectedTypeId.value,
    )
    importPreview.value = expandCalendarEntriesToDays(entries)
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal mengambil kalender akademik.')
  } finally {
    loadingPreview.value = false
  }
}

function handleConfirmImport() {
  if (importPreview.value.length === 0) return
  emit('import', importPreview.value)
}
</script>

<template>
  <Dialog
    :open="open"
    :busy="isImporting"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle
          >Sinkronisasi Hari Libur dari Kalender Akademik</DialogTitle
        >
        <DialogDescription>
          Pilih tahun ajaran dan jenis agenda libur untuk pratinjau sebelum
          impor.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div class="space-y-1.5">
          <Label>Tahun Ajaran</Label>
          <Select
            v-model="selectedYearId"
            @update:model-value="importPreview = []"
          >
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Pilih tahun ajaran" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="item in academicYears"
                :key="item.id"
                :value="item.id"
              >
                {{ item.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>

        <div class="space-y-1.5">
          <Label>Jenis Kalender</Label>
          <Select
            v-model="selectedTypeId"
            @update:model-value="importPreview = []"
          >
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Pilih jenis kalender" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="item in calendarTypes"
                :key="item.id"
                :value="item.id"
              >
                {{ item.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>

        <div
          v-if="importPreview.length > 0"
          class="space-y-2"
        >
          <p class="text-sm text-muted-foreground">
            <strong class="font-semibold text-foreground">
              {{ importPreview.length }} tanggal
            </strong>
            siap diimpor ke tahun {{ year }}.
          </p>
          <div
            class="max-h-44 divide-y overflow-y-auto rounded-lg border text-sm"
          >
            <p
              v-for="entry in importPreview"
              :key="entry.date + entry.name"
              class="px-3 py-2"
            >
              {{ formatDate(entry.date, 'weekday') }} – {{ entry.name }}
            </p>
          </div>
        </div>
      </DialogBody>

      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="isImporting"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          v-if="importPreview.length === 0"
          type="button"
          :disabled="!selectedYearId || !selectedTypeId || loadingPreview"
          @click="void handlePreview()"
        >
          <CalendarPlus class="h-4 w-4" />
          Lihat Pratinjau
        </Button>
        <Button
          v-else
          type="button"
          :disabled="isImporting"
          @click="handleConfirmImport"
        >
          <Check class="h-4 w-4" />
          Konfirmasi Impor
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
