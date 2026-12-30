<script setup lang="ts">
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { computed } from 'vue'
import {
  DEFAULT_MEDIA_BASE,
  LandingSchoolTypeSection,
  LandingVideoSection,
  LandingClubsSection,
  LandingFacilitiesSection,
  LandingAchievementsSection,
  LandingSafetySection,
  LandingAdmissionSection,
  LandingVisitSection,
  LandingFaqSection,
  LandingCalendarSection,
  LandingContactSection,
  LandingCtaSection,
  LandingDaySection,
  LandingHeroSection,
  LandingMetricsBand,
  LandingPhotosSection,
  LandingPillarsSection,
  LandingPortalFeedSection,
  LandingStoriesSection,
  LandingTodayStrip,
  LandingVisitorGuide,
  usePublicSchoolProfileQuery,
  type PublicSchoolProfile,
} from '@/features/landing'
import { usePublicHomepageQuery } from '../composables/useHomepage'
import '@/features/landing/styles/landing.css'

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
        <Skeleton class="h-4 w-full max-w-xl bg-card" />
        <Skeleton class="h-4 w-full max-w-xl bg-card" />
      </div>
    </div>

    <div
      v-else-if="isProfileError"
      class="landing-state-shell"
    >
      <ServiceUnavailable
        subject="Profil madrasah"
        message="Periksa koneksi internet, lalu coba lagi."
        :retry="retryProfile"
      />
    </div>

    <template v-else-if="activeProfile">
      <LandingHeroSection :hero="activeProfile.editorial.hero" />

      <LandingTodayStrip />

      <LandingVisitorGuide />

      <LandingPillarsSection />

      <LandingPhotosSection
        :slides="activeProfile.editorial.hero.slides"
        :media-url-base="mediaUrlBase"
        :media-urls="mediaUrls"
      />

      <LandingDaySection />

      <LandingMetricsBand
        :student="activeProfile.student ?? null"
        :employee="activeProfile.employee ?? null"
        :academic="activeProfile.academic ?? null"
      />

      <LandingSchoolTypeSection />
      <LandingVideoSection />
      <LandingClubsSection
        :extracurriculars="activeProfile.academic?.extracurriculars ?? []"
      />
      <LandingFacilitiesSection />
      <LandingAchievementsSection />

      <LandingPortalFeedSection
        :sections="homepageSections"
        :loading="homepageQuery.isPending.value"
        :unavailable="homepageQuery.isError.value"
        @retry="retryHomepage"
      />

      <LandingCalendarSection />

      <LandingStoriesSection />

      <LandingSafetySection />
      <LandingAdmissionSection />
      <LandingVisitSection
        :phone="activeProfile.identity?.phone ?? null"
        :email="activeProfile.identity?.email ?? null"
      />
      <LandingFaqSection
        :identity="activeProfile.identity ?? null"
        :service-hours="activeProfile.editorial.about.serviceHours ?? null"
        :curriculum-name="activeProfile.academic?.primaryCurriculumName ?? null"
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

    <p
      v-else
      class="landing-state-shell"
    >
      Profil madrasah belum tersedia.
    </p>
  </div>
</template>
