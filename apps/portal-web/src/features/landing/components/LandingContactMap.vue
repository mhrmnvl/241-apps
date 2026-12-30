<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'

const props = withDefaults(
  defineProps<{
    latitude?: number | null
    longitude?: number | null
  }>(),
  {
    latitude: null,
    longitude: null,
  },
)

const mapLoaded = ref(false)

const hasCoordinates = computed(
  () =>
    typeof props.latitude === 'number' && typeof props.longitude === 'number',
)

const osmEmbedUrl = computed(() => {
  if (
    typeof props.latitude !== 'number' ||
    typeof props.longitude !== 'number'
  ) {
    return null
  }
  const lat = props.latitude
  const lng = props.longitude
  const left = (lng - 0.006).toFixed(6)
  const bottom = (lat - 0.004).toFixed(6)
  const right = (lng + 0.006).toFixed(6)
  const top = (lat + 0.004).toFixed(6)
  return `https://www.openstreetmap.org/export/embed.html?bbox=${left}%2C${bottom}%2C${right}%2C${top}&layer=mapnik&marker=${lat}%2C${lng}`
})
</script>

<template>
  <div class="contact-map-card">
    <div
      v-if="!mapLoaded"
      class="map-placeholder"
    >
      <p class="map-placeholder-title">Peta Interaktif Madrasah</p>
      <p class="map-placeholder-desc">
        <template v-if="hasCoordinates">
          Muat peta OpenStreetMap hanya saat diperlukan agar halaman awal tetap
          ringan dan cepat dibuka.
        </template>
        <template v-else>
          Koordinat peta belum diisi di profil satuan pendidikan. Gunakan tombol
          Buka Google Maps di samping.
        </template>
      </p>
      <Button
        v-if="hasCoordinates"
        type="button"
        @click="mapLoaded = true"
      >
        Muat peta interaktif
      </Button>
    </div>

    <iframe
      v-else-if="osmEmbedUrl"
      title="Peta lokasi MTs Persis 241 Al-Ikhlash"
      :src="osmEmbedUrl"
      width="640"
      height="360"
      loading="lazy"
      referrerpolicy="no-referrer-when-downgrade"
      class="map-iframe"
    />
  </div>
</template>
