<script setup lang="ts">
import { computed, ref } from 'vue'
import { buildSocialUrl } from '@mts241alikhlash/web-shared/utils/social-url'
import type { SchoolIdentitySnapshot } from '../types'
import { formatIdentityAddress, safeWebsiteUrl } from '../utils/publicLinks'
import LandingContactMap from './LandingContactMap.vue'

const props = withDefaults(
  defineProps<{
    identity?: SchoolIdentitySnapshot | null
    serviceHours?: string | null
  }>(),
  {
    identity: null,
    serviceHours: null,
  },
)

const copyStatus = ref('')
const formattedAddress = computed(() => formatIdentityAddress(props.identity))

const googleMapsUrl = computed(() => {
  if (
    typeof props.identity?.latitude === 'number' &&
    typeof props.identity?.longitude === 'number'
  ) {
    return `https://www.google.com/maps/search/?api=1&query=${props.identity.latitude},${props.identity.longitude}`
  }
  const query = formattedAddress.value || 'MTs Persis 241 Al-Ikhlash'
  return `https://www.google.com/maps/search/?api=1&query=${encodeURIComponent(query)}`
})

const socialLinks = computed(() =>
  (props.identity?.socialMedias ?? [])
    .map((item) => ({
      ...item,
      url: buildSocialUrl(item.baseUrl, item.username),
    }))
    .filter((item): item is typeof item & { url: string } => item.url !== null),
)

const websiteUrl = computed(() => safeWebsiteUrl(props.identity?.website))

async function copyAddress() {
  if (!formattedAddress.value) return
  try {
    if (
      typeof navigator !== 'undefined' &&
      navigator.clipboard &&
      typeof navigator.clipboard.writeText === 'function'
    ) {
      await navigator.clipboard.writeText(formattedAddress.value)
      copyStatus.value = 'Alamat madrasah berhasil disalin.'
      return
    }
    copyStatus.value =
      'Penyalinan otomatis tidak didukung peramban ini. Silakan salin alamat secara manual.'
  } catch {
    copyStatus.value = 'Gagal menyalin alamat. Silakan salin secara manual.'
  }
}
</script>

<template>
  <section
    id="kontak"
    class="contact-section"
    aria-labelledby="contact-heading"
  >
    <div class="contact-inner">
      <div class="contact-info">
        <p class="contact-kicker">Lokasi &amp; Kontak Resmi</p>
        <h2
          id="contact-heading"
          class="contact-heading"
        >
          Kunjungi atau Hubungi Madrasah
        </h2>

        <div class="contact-card">
          <div class="contact-block">
            <p class="contact-label">Alamat</p>
            <p class="contact-value">
              {{ formattedAddress || 'Alamat madrasah belum tersedia.' }}
            </p>
            <div class="contact-actions">
              <button
                v-if="formattedAddress"
                type="button"
                class="contact-btn-secondary"
                @click="copyAddress"
              >
                Salin alamat
              </button>
              <a
                :href="googleMapsUrl"
                target="_blank"
                rel="noopener noreferrer"
                class="contact-btn-primary"
              >
                Buka Google Maps
              </a>
            </div>
            <p
              aria-live="polite"
              class="copy-feedback"
            >
              {{ copyStatus }}
            </p>
          </div>

          <dl class="contact-details">
            <div
              v-if="identity?.phone"
              class="contact-detail-row"
            >
              <dt>Telepon</dt>
              <dd>
                <a
                  :href="`tel:${identity.phone}`"
                  class="contact-inline-link"
                >
                  {{ identity.phone }}
                </a>
              </dd>
            </div>
            <div
              v-if="identity?.email"
              class="contact-detail-row"
            >
              <dt>Surel</dt>
              <dd>
                <a
                  :href="`mailto:${identity.email}`"
                  class="contact-inline-link"
                >
                  {{ identity.email }}
                </a>
              </dd>
            </div>
            <div
              v-if="identity?.website"
              class="contact-detail-row"
            >
              <dt>Situs</dt>
              <dd>
                <a
                  v-if="websiteUrl"
                  :href="websiteUrl"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="contact-inline-link"
                >
                  {{ identity.website }}
                </a>
                <span v-else>{{ identity.website }}</span>
              </dd>
            </div>
            <div
              v-if="serviceHours"
              class="contact-detail-row"
            >
              <dt>Jam Layanan</dt>
              <dd>{{ serviceHours }}</dd>
            </div>
          </dl>

          <div
            v-if="socialLinks.length > 0"
            class="social-row"
          >
            <p class="contact-label">Kanal Resmi</p>
            <div class="social-links">
              <a
                v-for="social in socialLinks"
                :key="`${social.name}-${social.username}`"
                :href="social.url"
                target="_blank"
                rel="noopener noreferrer"
                class="social-link"
              >
                {{ social.name }}: @{{ social.username }}
              </a>
            </div>
          </div>
        </div>
      </div>

      <LandingContactMap
        :latitude="identity?.latitude ?? null"
        :longitude="identity?.longitude ?? null"
      />
    </div>
  </section>
</template>
