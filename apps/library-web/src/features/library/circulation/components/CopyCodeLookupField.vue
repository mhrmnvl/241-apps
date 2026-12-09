<script setup lang="ts">
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import type { BookCopy } from '@/features/library/catalog/types'
import { COPY_STATUS_LABELS, COPY_STATUS_VARIANTS } from '@/shared/labels'

defineProps<{
  previewCopy: BookCopy | null
  lookupError: string | null
  checking?: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  check: []
}>()
</script>

<template>
  <div class="space-y-3">
    <div class="flex items-start gap-2">
      <div class="flex-1">
        <FloatingField
          v-slot="{ componentField }"
          name="copyCode"
          label="Kode / Barcode Eksemplar"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              :disabled="disabled"
              @blur="emit('check')"
            />
          </FormControl>
        </FloatingField>
      </div>
      <Button
        type="button"
        variant="outline"
        :disabled="checking || disabled"
        @click="emit('check')"
      >
        Cek
      </Button>
    </div>

    <Alert
      v-if="lookupError"
      variant="destructive"
    >
      <AlertDescription>{{ lookupError }}</AlertDescription>
    </Alert>

    <div
      v-else-if="previewCopy"
      class="flex items-center justify-between rounded-md border bg-muted/30 px-4 py-2 text-sm"
    >
      <span class="font-medium tabular-nums">{{ previewCopy.copyCode }}</span>
      <Badge :variant="COPY_STATUS_VARIANTS[previewCopy.status]">
        {{ COPY_STATUS_LABELS[previewCopy.status] }}
      </Badge>
    </div>
  </div>
</template>
