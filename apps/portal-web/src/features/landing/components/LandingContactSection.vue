<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { buildSocialUrl } from '@mts241alikhlash/web-shared/utils/social-url'
import { computed, ref } from 'vue'
import { copyText } from '@/shared/utils/copyText'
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

const websiteText = computed(() =>
  (props.identity?.website ?? '').replace(/^https?:\/\/|\/$/g, ''),
)
const emailParts = computed(() => (props.identity?.email ?? '').split('@'))

const websiteUrl = computed(() => safeWebsiteUrl(props.identity?.website))

async function copyAddress() {
  if (!formattedAddress.value) return
  copyStatus.value = (await copyText(formattedAddress.value))
    ? 'Alamat madrasah berhasil disalin.'
    : 'Alamat belum bisa disalin dari peramban ini. Silakan salin secara manual.'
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
        <h2
          id="contact-heading"
          class="landing-heading"
        >
          Kunjungi atau hubungi madrasah
        </h2>

        <div class="contact-card">
          <dl class="contact-details">
            <div class="contact-detail-row">
              <dt>Alamat</dt>
              <dd>
                {{ formattedAddress || 'Alamat madrasah belum tersedia.' }}
              </dd>
            </div>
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
                  <span
                    >{{ emailParts[0] }}<wbr />@{{
                      emailParts.slice(1).join('@')
                    }}</span
                  >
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
                  {{ websiteText }}
                </a>
                <span v-else>{{ websiteText }}</span>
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

          <div class="contact-actions">
            <Button
              v-if="formattedAddress"
              variant="outline"
              type="button"
              @click="copyAddress"
            >
              Salin alamat
            </Button>
            <Button
              as="a"
              :href="googleMapsUrl"
              target="_blank"
              rel="noopener noreferrer"
            >
              Buka Google Maps
            </Button>
          </div>
          <p
            aria-live="polite"
            class="copy-feedback"
          >
            {{ copyStatus }}
          </p>

          <div
            v-if="socialLinks.length > 0"
            class="social-row"
          >
            <p class="contact-label">Kanal Resmi</p>
            <div class="social-links">
              <Button
                v-for="social in socialLinks"
                :key="`${social.name}-${social.username}`"
                as="a"
                variant="outline"
                :href="social.url"
                target="_blank"
                rel="noopener noreferrer"
              >
                {{ social.name }}: @{{ social.username }}
              </Button>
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
