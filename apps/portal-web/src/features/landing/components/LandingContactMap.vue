<script setup lang="ts">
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

const isReady = ref(false)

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

async function showWhenReachable(url: string) {
  try {
    await fetch(url, { mode: 'no-cors' })
    isReady.value = true
  } catch {
    isReady.value = false
  }
}
</script>

<template>
  <div class="contact-map-card">
    <div class="map-placeholder">
      <p class="map-placeholder-title">Lokasi madrasah</p>
      <p
        v-if="!osmEmbedUrl"
        class="map-placeholder-desc"
      >
        Peta belum tersedia di sini. Gunakan tombol Buka Google Maps.
      </p>
    </div>

    <iframe
      v-if="osmEmbedUrl"
      title="Peta lokasi MTs Persis 241 Al-Ikhlash"
      :src="osmEmbedUrl"
      loading="lazy"
      tabindex="-1"
      referrerpolicy="no-referrer-when-downgrade"
      class="map-iframe"
      :class="{ 'map-iframe--ready': isReady }"
      @load="showWhenReachable(osmEmbedUrl)"
    />
  </div>
</template>
