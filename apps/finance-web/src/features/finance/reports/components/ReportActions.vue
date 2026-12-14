<script setup lang="ts">
import { FileSpreadsheet, Printer } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'

withDefaults(
  defineProps<{
    canExport: boolean
    disabled?: boolean
    exporting?: boolean
    printTestId?: string
    exportTestId?: string
  }>(),
  {
    disabled: false,
    exporting: false,
    printTestId: 'print-report-button',
    exportTestId: 'export-report-button',
  },
)

const emit = defineEmits<{
  print: []
  export: []
}>()
</script>

<template>
  <div class="no-print flex flex-wrap items-center gap-2">
    <Button
      type="button"
      variant="outline"
      :disabled="disabled"
      :data-testid="printTestId"
      @click="emit('print')"
    >
      <Printer aria-hidden="true" />
      Cetak
    </Button>
    <Button
      v-if="canExport"
      type="button"
      :disabled="disabled || exporting"
      :data-testid="exportTestId"
      @click="emit('export')"
    >
      <FileSpreadsheet aria-hidden="true" />
      {{ exporting ? 'Mengekspor...' : 'Ekspor Excel' }}
    </Button>
  </div>
</template>
