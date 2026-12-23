<script setup lang="ts">
import { useId } from 'vue'
import { AlertCircle, Loader2, Save } from '@lucide/vue'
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
import { usePersisReportSetting } from '../composables/usePersisReportSetting'

const BAND_LABELS = ['0–59', '60–69', '70–79', '80–90', '91–100']

const id = useId()
const state = usePersisReportSetting()
</script>

<template>
  <form
    class="flex min-h-0 flex-1 flex-col"
    @submit.prevent="state.save"
  >
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Pengaturan Rapor Digital</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-6 overflow-auto"
      >
        <Alert
          v-if="state.error.value"
          variant="destructive"
        >
          <AlertCircle />
          <AlertDescription>{{ state.error.value }}</AlertDescription>
        </Alert>
        <Skeleton
          v-if="state.loading.value"
          class="h-56 w-full rounded-lg"
        />

        <template v-if="state.draft.value">
          <section class="space-y-4">
            <h2 class="text-base font-medium">Mapel</h2>
            <p class="text-control text-muted-foreground">
              Isi nama mapel aplikasi yang nilainya dipakai untuk setiap mapel
              PERSIS. Kosongkan bila mapel tidak dipakai.
            </p>
            <div
              v-for="{ mapping, bands } in state.subjects.value"
              :key="mapping.persisName"
              class="space-y-2"
            >
              <FloatingLabelField
                :label="mapping.persisName"
                :for="`${id}-${mapping.persisName}`"
                :floating="Boolean(mapping.appSubject)"
              >
                <Input
                  :id="`${id}-${mapping.persisName}`"
                  :name="`mapping-${mapping.persisName}`"
                  :model-value="mapping.appSubject ?? ''"
                  maxlength="120"
                  @update:model-value="
                    mapping.appSubject = String($event) || null
                  "
                />
              </FloatingLabelField>
              <details
                v-if="bands"
                class="text-control"
              >
                <summary class="cursor-pointer text-muted-foreground">
                  Kalimat per rentang nilai
                </summary>
                <div class="mt-3 space-y-3">
                  <FloatingLabelField
                    v-for="(label, index) in BAND_LABELS"
                    :key="label"
                    :label="label"
                    :for="`${id}-${mapping.persisName}-${index}`"
                    :floating="Boolean(bands.descriptions[index])"
                  >
                    <Input
                      :id="`${id}-${mapping.persisName}-${index}`"
                      v-model="bands.descriptions[index]"
                      maxlength="500"
                    />
                  </FloatingLabelField>
                </div>
              </details>
            </div>
          </section>

          <section class="space-y-4">
            <h2 class="text-base font-medium">Daurah Santri</h2>
            <p class="text-control text-muted-foreground">
              Kategori diambil dari nilai Tahsin dan Tahfiz. Nilai di bawah
              kedua batas menjadi BS.
            </p>
            <div class="flex flex-wrap gap-4">
              <FloatingLabelField
                label="Melebihi Target (MT) mulai"
                :for="`${id}-above`"
                floating
                class="w-56"
              >
                <Input
                  :id="`${id}-above`"
                  v-model.number="state.draft.value.aboveTargetMin"
                  name="above-target"
                  type="number"
                  min="1"
                  max="100"
                  required
                />
              </FloatingLabelField>
              <FloatingLabelField
                label="Sesuai Target (ST) mulai"
                :for="`${id}-on`"
                floating
                class="w-56"
              >
                <Input
                  :id="`${id}-on`"
                  v-model.number="state.draft.value.onTargetMin"
                  name="on-target"
                  type="number"
                  min="0"
                  max="99"
                  required
                />
              </FloatingLabelField>
            </div>
          </section>
        </template>
      </CardContent>

      <CardFooter class="justify-end">
        <Button
          type="submit"
          :disabled="!state.draft.value || state.saving.value"
        >
          <Loader2
            v-if="state.saving.value"
            class="animate-spin"
          />
          <Save v-else />
          Simpan
        </Button>
      </CardFooter>
    </Card>
  </form>
</template>
