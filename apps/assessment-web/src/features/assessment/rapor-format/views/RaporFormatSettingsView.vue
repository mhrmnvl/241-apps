<script setup lang="ts">
import { AlertCircle, Loader2, Pencil, Save } from '@lucide/vue'
import { DatePicker } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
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
  { key: 'printPlace', label: 'Tempat Cetak', type: 'text', maxlength: 100 },
  { key: 'printDate', label: 'Tanggal Cetak', type: 'date', maxlength: 10 },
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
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
        class="flex-1 space-y-4 overflow-auto"
      >
        <Alert
          v-if="state.error.value"
          variant="destructive"
        >
          <AlertCircle />
          <AlertDescription>{{ state.error.value }}</AlertDescription>
        </Alert>

        <template v-if="state.loading.value && !state.settings.value">
          <Skeleton class="h-32 w-full rounded-lg" />
          <Skeleton class="h-56 w-full rounded-lg" />
        </template>

        <template v-else-if="state.settings.value">
          <Card gap="none">
            <CardHeader standard>
              <CardTitle size="md">Cetak Rapor</CardTitle>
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
                  <Loader2
                    v-if="state.saving.value"
                    class="animate-spin"
                  />
                  <Save v-else />
                  {{ state.saving.value ? 'Menyimpan...' : 'Simpan' }}
                </Button>
              </div>
              <Button
                v-else
                variant="outline"
                @click="state.startEdit('identity')"
              >
                <Pencil />
                Ubah
              </Button>
            </CardHeader>

            <CardContent
              variant="standard"
              class="space-y-4"
            >
              <dl
                v-if="state.editing.value !== 'identity'"
                class="grid gap-4 md:grid-cols-2"
              >
                <div
                  v-for="field in IDENTITY_FIELDS"
                  :key="field.key"
                >
                  <dt class="text-[var(--text-label)] text-muted-foreground">
                    {{ field.label }}
                  </dt>
                  <dd class="mt-0.5 font-medium">
                    {{ printedValue(field.key) }}
                  </dd>
                </div>
              </dl>

              <div
                v-else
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
            title="Predikat Sikap dan Ekstrakurikuler"
            :bands="state.settings.value.conductScale"
            :editing="state.editing.value === 'conductScale'"
            :saving="state.saving.value"
            @start-edit="state.startEdit('conductScale')"
            @cancel-edit="state.cancelEdit"
            @save="state.save"
            @add-band="state.addBand"
            @remove-band="state.removeBand"
          />
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
