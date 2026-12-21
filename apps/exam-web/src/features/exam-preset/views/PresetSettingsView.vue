<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import PresetFormSection from '../components/PresetFormSection.vue'
import { usePresetSettings } from '../composables/usePresetSettings'

const {
  presets,
  loading,
  error,
  savingType,
  load,
  savePreset,
  setPolicyNumber,
  setPolicySwitch,
} = usePresetSettings()
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Preset Kebijakan Ujian</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto"
      >
        <p class="text-control text-muted-foreground">
          Berlaku untuk kegiatan baru. Kegiatan yang sudah berjalan tetap
          memakai salinan kebijakannya sendiri.
        </p>

        <div
          v-if="error !== null"
          role="alert"
          class="space-y-3 rounded-md border p-4"
        >
          <p class="text-control">{{ error }}</p>
          <Button
            variant="outline"
            @click="load"
          >
            Coba lagi
          </Button>
        </div>

        <p
          v-else-if="loading"
          class="text-control text-muted-foreground"
        >
          Memuat preset kebijakan…
        </p>

        <PresetFormSection
          v-else
          :presets="presets"
          :saving-type="savingType"
          @save="savePreset"
          @update-number="setPolicyNumber"
          @update-switch="setPolicySwitch"
        />
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
