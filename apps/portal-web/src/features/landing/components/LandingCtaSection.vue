<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed } from 'vue'
import { ADMISSION_URL, safeActionUrl } from '../utils/publicLinks'
import HiddenLantern from './HiddenLantern.vue'

const props = withDefaults(
  defineProps<{
    ctaLabel?: string
    ctaUrl?: string
  }>(),
  {
    ctaLabel: 'Daftar Siswa Baru',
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
      <h2
        id="closing-cta-heading"
        class="landing-heading"
      >
        Bergabung bersama <span class="cta-highlight">keluarga besar</span> MTs
        Persis 241 Al-Ikhlash
      </h2>
      <p class="cta-desc">
        Isi formulir, unggah berkas, dan pantau hasil seleksi calon siswa baru
        langsung di portal PPDB.
      </p>
      <div class="cta-actions">
        <Button
          as="a"
          :href="resolvedUrl"
          :target="isExternal ? '_blank' : undefined"
          :rel="isExternal ? 'noopener noreferrer' : undefined"
        >
          {{ ctaLabel }}
        </Button>
        <Button
          as="a"
          variant="outline"
          href="#kontak"
        >
          Hubungi madrasah
        </Button>
      </div>
      <p
        class="marker-note cta-note"
        aria-hidden="true"
      >
        calon siswa baru
      </p>
    </div>

    <HiddenLantern id="closing" />
  </section>
</template>
