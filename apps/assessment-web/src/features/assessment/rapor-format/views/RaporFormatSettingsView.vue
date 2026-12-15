<script setup lang="ts">
import { DatePicker } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import ConductScaleEditor from '../components/ConductScaleEditor.vue'
import {
  useRaporFormatSettings,
  type SettingsTextField,
} from '../composables/useRaporFormatSettings'

const state = useRaporFormatSettings()

const IDENTITY_FIELDS: {
  key: SettingsTextField
  label: string
  type: 'text' | 'date'
  maxlength: number
}[] = [
  { key: 'printPlace', label: 'Tempat cetak', type: 'text', maxlength: 100 },
  { key: 'printDate', label: 'Tanggal cetak', type: 'date', maxlength: 10 },
]

const printedValue = (key: SettingsTextField) => {
  const value = state.settings.value?.[key]
  if (!value) return '-'
  return key === 'printDate'
    ? new Intl.DateTimeFormat('id-ID', {
        day: 'numeric',
        month: 'long',
        year: 'numeric',
        timeZone: 'UTC',
      }).format(new Date(value))
    : value
}
</script>

<template>
  <Card
    gap="none"
    class="shrink-0"
  >
    <CardHeader standard>
      <CardTitle
        size="lg"
        class="truncate"
      >
        Pengaturan Rapor
      </CardTitle>
    </CardHeader>

    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <Alert
        v-if="state.error.value"
        variant="destructive"
      >
        <AlertDescription>{{ state.error.value }}</AlertDescription>
      </Alert>
      <p
        v-if="state.saved.value"
        role="status"
        class="text-control text-success"
      >
        Pengaturan tersimpan.
      </p>

      <Card gap="none">
        <CardHeader standard>
          <CardTitle size="md">Cetak rapor</CardTitle>
          <div
            v-if="state.editing.value === 'identity'"
            class="flex items-center gap-2"
          >
            <Button
              variant="outline"
              :disabled="state.saving.value"
              @click="state.cancelEdit"
            >
              Batal
            </Button>
            <Button
              :disabled="state.saving.value"
              @click="state.save"
            >
              {{ state.saving.value ? 'Menyimpan...' : 'Simpan' }}
            </Button>
          </div>
          <Button
            v-else-if="state.settings.value"
            variant="outline"
            @click="state.startEdit('identity')"
          >
            Ubah
          </Button>
        </CardHeader>

        <CardContent
          variant="standard"
          class="space-y-4"
        >
          <div
            v-if="state.settings.value && state.editing.value !== 'identity'"
            class="grid gap-4 md:grid-cols-2"
          >
            <div
              v-for="field in IDENTITY_FIELDS"
              :key="field.key"
              class="space-y-1"
            >
              <p class="text-control text-muted-foreground">
                {{ field.label }}
              </p>
              <p class="text-control">{{ printedValue(field.key) }}</p>
            </div>
          </div>

          <div
            v-else-if="state.settings.value"
            class="grid gap-4 md:grid-cols-2"
          >
            <FloatingLabelField
              v-for="field in IDENTITY_FIELDS"
              :key="field.key"
              :label="field.label"
              floating
            >
              <DatePicker
                v-if="field.type === 'date'"
                :model-value="state.settings.value[field.key] ?? ''"
                placeholder="Pilih tanggal"
                allow-future-dates
                @update:model-value="
                  (value) => state.updateField(field.key, value)
                "
              />
              <Input
                v-else
                :model-value="state.settings.value[field.key] ?? ''"
                :maxlength="field.maxlength"
                @update:model-value="
                  (value) => state.updateField(field.key, value)
                "
              />
            </FloatingLabelField>
          </div>
        </CardContent>
      </Card>

      <ConductScaleEditor
        v-if="state.settings.value"
        title="Predikat sikap dan ekstrakurikuler"
        :bands="state.settings.value.conductScale"
        :editing="state.editing.value === 'conductScale'"
        :saving="state.saving.value"
        @start-edit="state.startEdit('conductScale')"
        @cancel-edit="state.cancelEdit"
        @save="state.save"
        @add-band="state.addBand"
        @remove-band="state.removeBand"
      />
    </CardContent>
  </Card>
</template>
