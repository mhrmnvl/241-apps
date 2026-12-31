<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import LandingCta from '../components/LandingCta.vue'
import LandingDownloads from '../components/LandingDownloads.vue'
import LandingFaq from '../components/LandingFaq.vue'
import LandingFooter from '../components/LandingFooter.vue'
import LandingHero from '../components/LandingHero.vue'
import LandingHowItWorks from '../components/LandingHowItWorks.vue'
import LandingInfo from '../components/LandingInfo.vue'
import LandingLife from '../components/LandingLife.vue'
import LandingNavbar from '../components/LandingNavbar.vue'
import LandingPpdbShowcase from '../components/LandingPpdbShowcase.vue'
import LandingRequirements from '../components/LandingRequirements.vue'
import LandingStories from '../components/LandingStories.vue'
import LandingWaveSection from '../components/LandingWaveSection.vue'
import { useCommunityStories } from '../composables/useCommunityStories'
import { useLandingContent } from '../composables/useLandingContent'
import { usePublicAdmission } from '../composables/usePublicAdmission'

const props = withDefaults(defineProps<{ mode?: 'published' | 'draft' }>(), {
  mode: 'published',
})

const route = useRoute()
const router = useRouter()

const landing = useLandingContent(props.mode)
const content = landing.content
const admission = usePublicAdmission()
const showInfo = computed(() => !!content.value?.info.posters.length)
const stories = useCommunityStories()
const showStories = computed(() => stories.value.length > 0)
const primaryWave = computed(() => admission.waves.value[0] ?? null)

onMounted(() => {
  if (route.query.signup === '1') {
    void router.replace({ name: 'login', query: route.query })
  }
})
</script>

<template>
  <div class="admission-landing min-h-screen bg-[#f5f2e9] text-foreground">
    <div
      v-if="mode === 'draft'"
      data-test="draft-banner"
      class="fixed inset-x-0 bottom-0 z-40 flex flex-wrap items-center justify-between gap-2 border-t border-warning/30 bg-warning-soft px-4 py-2 text-sm font-semibold text-warning shadow-lg"
      role="status"
    >
      <span>Pratinjau draf — belum terbit</span>
      <slot name="banner-action" />
    </div>

    <a
      href="#landing-main"
      class="sr-only focus:not-sr-only"
    >
      Langsung ke isi halaman
    </a>

    <LandingNavbar
      :ready="landing.ready.value"
      :show-info="showInfo"
      :show-downloads="admission.downloads.value.length > 0"
      :show-stories="showStories"
    />

    <main
      id="landing-main"
      tabindex="-1"
    >
      <p
        v-if="landing.error.value && mode === 'draft'"
        data-test="draft-error"
        role="alert"
        class="mx-auto max-w-xl p-8 text-center text-sm text-destructive"
      >
        Pratinjau draf gagal dimuat. Kembali ke pengaturan, lalu coba lagi.
      </p>
      <div
        v-else-if="landing.error.value"
        data-test="landing-error"
        role="alert"
        class="border-y border-warning/30 bg-warning-soft p-4 text-center text-sm text-warning"
      >
        Halaman ini belum dapat dimuat. Silakan coba kembali.
        <button
          type="button"
          class="ml-3 inline-flex min-h-11 items-center font-semibold underline underline-offset-4"
          @click="landing.refetch()"
        >
          Coba lagi
        </button>
      </div>

      <template v-else-if="content">
        <LandingHero
          :content="content.hero"
          :error="admission.hasError.value"
          :wave="primaryWave"
          :loading="admission.isLoading.value"
        />
        <LandingLife :content="content.life" />

        <div
          v-if="admission.hasError.value"
          id="gelombang"
          role="alert"
          class="scroll-mt-14 border-b border-warning/30 bg-warning-soft p-4 text-center text-sm text-warning"
        >
          Informasi pendaftaran belum dapat dimuat. Silakan coba kembali.
          <button
            type="button"
            class="ml-3 inline-flex min-h-11 items-center font-semibold underline underline-offset-4"
            @click="admission.refetchWaves()"
          >
            Coba lagi
          </button>
        </div>

        <LandingWaveSection
          v-else
          id="gelombang"
          :waves="admission.waves.value"
          :loading="admission.isLoading.value"
        />
        <LandingPpdbShowcase />
        <LandingInfo :content="content.info" />
        <LandingHowItWorks
          id="alur"
          :content="content.steps"
        />
        <LandingRequirements
          id="persyaratan"
          :document-types="admission.documentTypes.value"
          :loading="admission.isLoading.value"
        />
        <div
          v-if="admission.hasDownloadsError.value"
          data-test="downloads-error"
          role="alert"
          class="border-y border-warning/30 bg-warning-soft p-4 text-center text-sm text-warning"
        >
          Berkas unduhan belum dapat dimuat.
          <button
            type="button"
            class="ml-3 inline-flex min-h-11 items-center font-semibold underline underline-offset-4"
            @click="admission.refetchDownloads()"
          >
            Coba lagi
          </button>
        </div>
        <LandingDownloads
          v-else
          :downloads="admission.downloads.value"
        />
        <LandingStories
          v-if="showStories"
          :content="content.stories"
          :stories="stories"
        />
        <LandingFaq
          id="faq"
          :content="content.faq"
        />
        <LandingCta :content="content.closing" />
      </template>
    </main>

    <LandingFooter
      :show-info="showInfo"
      :show-downloads="admission.downloads.value.length > 0"
      :show-stories="showStories"
    />
  </div>
</template>
