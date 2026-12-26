<script setup lang="ts">
import { computed } from 'vue'
import {
  buildGravityPills,
  DEFAULT_MEDIA_BASE,
  LandingContactSection,
  LandingCtaSection,
  LandingCurriculumSection,
  LandingGravityStage,
  LandingHeroSection,
  LandingMetricsBand,
  LandingPortalFeedSection,
  LandingProfileSection,
  usePublicSchoolProfileQuery,
  type PublicSchoolProfile,
} from '@/features/landing'
import '@/features/landing/styles/landing.css'
import { usePublicHomepageQuery } from '../composables/useHomepage'

const props = withDefaults(
  defineProps<{
    draftOverride?: PublicSchoolProfile | null
    mediaUrlBase?: string
    mediaUrls?: Record<string, string>
    mode?: 'published' | 'draft'
  }>(),
  {
    draftOverride: null,
    mediaUrlBase: DEFAULT_MEDIA_BASE,
    mode: 'published',
  },
)

const shouldFetchPublicProfile = computed(
  () => props.mode !== 'draft' && !props.draftOverride,
)

const profileQuery = usePublicSchoolProfileQuery(shouldFetchPublicProfile)
const homepageQuery = usePublicHomepageQuery()

const activeProfile = computed<PublicSchoolProfile | null>(
  () =>
    props.draftOverride ??
    (props.mode === 'draft' ? null : (profileQuery.data.value ?? null)),
)

const gravityPills = computed(() =>
  activeProfile.value ? buildGravityPills(activeProfile.value) : [],
)

const isProfileLoading = computed(
  () =>
    shouldFetchPublicProfile.value &&
    profileQuery.isPending.value &&
    !profileQuery.data.value,
)

const isProfileError = computed(
  () =>
    shouldFetchPublicProfile.value &&
    profileQuery.isError.value &&
    !profileQuery.data.value,
)

const homepageSections = computed(
  () => homepageQuery.data.value?.sections ?? [],
)

function retryProfile() {
  void profileQuery.refetch()
}

function retryHomepage() {
  void homepageQuery.refetch()
}
</script>

<template>
  <div class="landing-home-canvas">
    <div
      v-if="isProfileLoading"
      role="status"
      class="landing-state-shell"
    >
      <div class="landing-state-card">
        <p class="landing-state-title">
          Memuat profil MTs Persis 241 Al-Ikhlash...
        </p>
        <div class="landing-skeleton-line" />
        <div class="landing-skeleton-line" />
      </div>
    </div>

    <div
      v-else-if="isProfileError"
      role="alert"
      class="landing-state-shell"
    >
      <div class="landing-state-card">
        <p class="landing-state-title">
          Profil madrasah sedang tidak dapat dimuat.
        </p>
        <p class="landing-state-text">
          Periksa koneksi Anda lalu muat ulang halaman untuk melihat profil
          terbaru.
        </p>
        <button
          type="button"
          class="landing-state-retry"
          @click="retryProfile"
        >
          Muat ulang
        </button>
      </div>
    </div>

    <template v-else-if="activeProfile">
      <LandingHeroSection
        :editorial="activeProfile.editorial"
        :identity="activeProfile.identity ?? null"
        :academic="activeProfile.academic ?? null"
        :media-url-base="mediaUrlBase"
        :media-urls="mediaUrls"
      />

      <LandingGravityStage :pills="gravityPills" />

      <LandingMetricsBand
        :student="activeProfile.student ?? null"
        :employee="activeProfile.employee ?? null"
        :academic="activeProfile.academic ?? null"
      />

      <LandingProfileSection
        :editorial="activeProfile.editorial"
        :identity="activeProfile.identity ?? null"
        :academic="activeProfile.academic ?? null"
        :employee="activeProfile.employee ?? null"
        :media-url-base="mediaUrlBase"
        :media-urls="mediaUrls"
      />

      <LandingCurriculumSection
        :academic="activeProfile.academic ?? null"
        :loading="false"
        :error="false"
        @retry="retryProfile"
      />

      <LandingPortalFeedSection
        :sections="homepageSections"
        :loading="homepageQuery.isPending.value"
        :unavailable="homepageQuery.isError.value"
        @retry="retryHomepage"
      />

      <LandingContactSection
        :identity="activeProfile.identity ?? null"
        :service-hours="activeProfile.editorial.about.serviceHours ?? null"
      />

      <LandingCtaSection
        :cta-label="activeProfile.editorial.hero.primaryCtaLabel"
        :cta-url="activeProfile.editorial.hero.primaryCtaUrl"
      />
    </template>
  </div>
</template>
