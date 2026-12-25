<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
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
  <PageCard title="Preset Kebijakan Ujian">
    <p class="text-control text-muted-foreground">
      Berlaku untuk kegiatan baru. Kegiatan yang sudah berjalan tetap memakai
      salinan kebijakannya sendiri.
    </p>

    <ServiceUnavailable
      v-if="error !== null"
      :message="error"
      :retry="load"
    />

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
  </PageCard>
</template>
