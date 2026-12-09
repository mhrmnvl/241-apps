<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { AlertTriangle, Check } from '@lucide/vue'
import { SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { useEmployeeLookup } from '../composables/useEmployeeLookup'
import type { EmployeeLookupItem } from '../types'
import DispositionManualFields from './DispositionManualFields.vue'

const props = defineProps<{
  active: boolean
  selectedUserId: string
  selectedName: string
  selectedPosition: string
  assigneeError?: string | null
  disabled?: boolean
}>()

const emit = defineEmits<{
  select: [employee: EmployeeLookupItem]
}>()

const employeeSearch = ref('')
const manualMode = ref(false)

const {
  employees,
  isPending: lookupPending,
  degraded,
} = useEmployeeLookup(
  computed(() => employeeSearch.value),
  computed(() => props.active),
)

watch(
  () => props.active,
  (isActive) => {
    if (!isActive) return
    employeeSearch.value = ''
    manualMode.value = false
  },
  { immediate: true },
)

const showManualFields = computed(() => degraded.value || manualMode.value)
</script>

<template>
  <div class="space-y-2 rounded-md border bg-muted/20 p-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <span class="text-control font-medium text-foreground">
        Penerima Disposisi
      </span>
      <Button
        v-if="!degraded"
        type="button"
        size="xs"
        variant="outline"
        @click="manualMode = !manualMode"
      >
        {{ manualMode ? 'Tutup Input Manual' : 'Input Manual' }}
      </Button>
    </div>

    <Alert
      v-if="degraded"
      data-testid="employee-lookup-degraded-alert"
      class="border-warning/30 bg-warning/10 text-warning"
    >
      <AlertTriangle class="size-4" />
      <AlertTitle>Direktori pegawai terbatas</AlertTitle>
      <AlertDescription>
        Pencarian pegawai sedang terganggu. Isi UUID akun dan nama penerima
        secara manual di bawah ini.
      </AlertDescription>
    </Alert>

    <template v-if="!degraded">
      <SearchInput
        :model-value="employeeSearch"
        class="w-full sm:w-full"
        label="Cari nama atau NIP pegawai"
        @update:model-value="(val) => (employeeSearch = val ?? '')"
      />

      <p
        v-if="lookupPending"
        class="text-control text-muted-foreground"
      >
        Mencari data pegawai...
      </p>

      <p
        v-else-if="employees.length === 0"
        class="text-control text-muted-foreground"
      >
        Tidak ada pegawai yang cocok.
      </p>

      <div
        v-else
        class="max-h-40 space-y-1 overflow-y-auto"
      >
        <div
          v-for="emp in employees"
          :key="emp.id"
          class="flex items-center justify-between gap-2 rounded-md border bg-background px-2 py-1.5"
        >
          <div class="min-w-0">
            <p class="truncate text-control font-medium text-foreground">
              {{ emp.name }}
            </p>
            <p class="truncate text-control text-muted-foreground">
              {{ emp.positions.join(', ') || 'Pegawai' }}
            </p>
          </div>
          <Button
            type="button"
            size="xs"
            :variant="selectedUserId === emp.userId ? 'default' : 'outline'"
            :disabled="disabled"
            :data-testid="`select-assignee-${emp.id}`"
            @click="emit('select', emp)"
          >
            <Check
              v-if="selectedUserId === emp.userId"
              aria-hidden="true"
            />
            {{ selectedUserId === emp.userId ? 'Dipilih' : 'Pilih' }}
          </Button>
        </div>
      </div>
    </template>

    <dl
      v-if="selectedUserId && !showManualFields"
      class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-card px-4 py-2"
    >
      <div class="flex flex-col gap-0.5">
        <dt class="text-control text-muted-foreground">Dipilih</dt>
        <dd class="text-control font-medium text-foreground">
          {{ selectedName || '-' }}
        </dd>
      </div>
      <div
        v-if="selectedPosition"
        class="flex flex-col gap-0.5"
      >
        <dt class="text-control text-muted-foreground">Jabatan</dt>
        <dd class="text-control font-medium text-foreground">
          {{ selectedPosition }}
        </dd>
      </div>
    </dl>

    <p
      v-if="assigneeError && !showManualFields"
      class="text-control text-destructive"
      role="alert"
    >
      {{ assigneeError }}
    </p>
  </div>

  <DispositionManualFields
    v-if="showManualFields"
    :disabled="disabled"
  />
</template>
