<script setup lang="ts">
import { computed } from 'vue'
import { ADMISSION_URL, safeActionUrl } from '../utils/publicLinks'

const props = withDefaults(
  defineProps<{
    ctaLabel?: string
    ctaUrl?: string
  }>(),
  {
    ctaLabel: 'Daftar Santri Baru',
    ctaUrl: ADMISSION_URL,
  },
)

const resolvedUrl = computed(() => safeActionUrl(props.ctaUrl))
const isExternal = computed(() => /^https?:\/\//i.test(resolvedUrl.value))
</script>

<template>
  <section
    class="cta-section"
    aria-labelledby="closing-cta-heading"
  >
    <div class="cta-inner">
      <div class="cta-copy">
        <p class="cta-kicker">Penerimaan Santri Baru</p>
        <h2
          id="closing-cta-heading"
          class="cta-heading"
        >
          Bergabung bersama keluarga besar MTs Persis 241 Al-Ikhlash
        </h2>
        <p class="cta-desc">
          Pendaftaran calon santri baru dilakukan langsung melalui portal resmi
          PPDB 241 Apps dengan alur berkas dan seleksi yang transparan.
        </p>
      </div>

      <div class="cta-actions">
        <a
          :href="resolvedUrl"
          :target="isExternal ? '_blank' : undefined"
          :rel="isExternal ? 'noopener noreferrer' : undefined"
          class="cta-primary-btn"
        >
          {{ ctaLabel }}
        </a>
        <a
          href="#kontak"
          class="cta-secondary-btn"
        >
          Hubungi Madrasah
        </a>
      </div>
    </div>
  </section>
</template>
