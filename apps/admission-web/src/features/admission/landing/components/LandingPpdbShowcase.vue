<script setup lang="ts">
import { ArrowLeft, ArrowRight, Expand } from '@lucide/vue'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { computed, ref } from 'vue'
import { useInView } from '../composables/useInView'

interface SlideItem {
  id: string
  src: string
  title: string
  alt: string
}

const SLIDES: SlideItem[] = [
  {
    id: 'cover',
    src: '/slide/cover.webp',
    title: 'Informasi Penerimaan Santri Baru',
    alt: 'Brosur utama Penerimaan Santri Baru MTs Persis 241 Al-Ikhlash',
  },
  {
    id: 'slide-1',
    src: '/slide/1.webp',
    title: 'Ketentuan dan Persyaratan',
    alt: 'Poster ketentuan dan persyaratan pendaftaran santri baru',
  },
  {
    id: 'slide-2',
    src: '/slide/2.webp',
    title: 'Jalur dan Kuota Pendaftaran',
    alt: 'Poster jalur pendaftaran dan informasi kuota santri baru',
  },
  {
    id: 'slide-3',
    src: '/slide/3.webp',
    title: 'Alur dan Prosedur Seleksi',
    alt: 'Poster alur dan tahapan seleksi penerimaan santri baru',
  },
  {
    id: 'slide-4',
    src: '/slide/4.webp',
    title: 'Rincian Biaya Pendidikan',
    alt: 'Poster rincian biaya pendaftaran dan pembiayaan santri',
  },
  {
    id: 'slide-5',
    src: '/slide/5.webp',
    title: 'Kontak dan Layanan Informasi',
    alt: 'Poster kontak panitia dan narahubung informasi PPDB',
  },
]

const track = ref<HTMLElement | null>(null)
const currentIndex = ref(0)
const viewerIndex = ref<number | null>(null)
const { target, visible } = useInView()

const open = computed({
  get: () => viewerIndex.value !== null,
  set: (value: boolean) => {
    if (!value) viewerIndex.value = null
  },
})

const activePoster = computed(() =>
  viewerIndex.value === null ? null : SLIDES[viewerIndex.value],
)

function scrollTo(index: number): void {
  const clamped = Math.min(Math.max(index, 0), SLIDES.length - 1)
  currentIndex.value = clamped
  const card =
    track.value?.querySelectorAll<HTMLElement>('.showcase-card')[clamped]
  card?.scrollIntoView({
    behavior: 'smooth',
    block: 'nearest',
    inline: 'center',
  })
}

function moveViewer(step: 1 | -1): void {
  if (viewerIndex.value === null) return
  viewerIndex.value = (viewerIndex.value + step + SLIDES.length) % SLIDES.length
}
</script>

<template>
  <section
    :ref="target"
    class="scroll-mt-14 bg-[#f5f2e9] py-14 sm:py-20"
    aria-labelledby="showcase-title"
  >
    <div class="mx-auto max-w-7xl px-4 sm:px-6 lg:px-8">
      <div class="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h2
            id="showcase-title"
            class="font-[Georgia,serif] text-3xl font-normal text-[#203f73] sm:text-4xl"
          >
            Brosur PPDB
          </h2>
          <p class="mt-2 max-w-xl text-sm leading-6 text-slate-700">
            Geser atau ketuk brosur untuk membaca rincian informasi penerimaan
            santri baru secara lengkap.
          </p>
        </div>

        <div class="flex items-center gap-2">
          <button
            type="button"
            class="inline-flex size-11 items-center justify-center rounded-full border border-[#203f73]/25 bg-white text-[#203f73]"
            aria-label="Slide sebelumnya"
            @click="scrollTo(currentIndex - 1)"
          >
            <ArrowLeft
              class="size-4"
              aria-hidden="true"
            />
          </button>
          <button
            type="button"
            class="inline-flex size-11 items-center justify-center rounded-full border border-[#203f73]/25 bg-white text-[#203f73]"
            aria-label="Slide berikutnya"
            @click="scrollTo(currentIndex + 1)"
          >
            <ArrowRight
              class="size-4"
              aria-hidden="true"
            />
          </button>
        </div>
      </div>

      <div
        ref="track"
        class="mt-8 flex snap-x snap-mandatory gap-4 overflow-x-auto pb-2"
        :class="visible ? 'opacity-100' : 'opacity-0'"
      >
        <button
          v-for="(slide, index) in SLIDES"
          :key="slide.id"
          type="button"
          class="showcase-card group relative w-72 shrink-0 snap-center overflow-hidden rounded-2xl bg-white text-left shadow-sm ring-1 ring-black/5 sm:w-80"
          @click="viewerIndex = index"
        >
          <img
            :src="slide.src"
            :alt="slide.alt"
            loading="lazy"
            class="aspect-[4/5] w-full object-cover transition-transform duration-300 group-hover:scale-105"
          />
          <div class="flex items-center justify-between gap-2 p-4">
            <span class="text-sm font-semibold text-[#203f73]">
              {{ slide.title }}
            </span>
            <Expand
              class="size-4 shrink-0 text-[#836d29]"
              aria-hidden="true"
            />
          </div>
        </button>
      </div>
    </div>

    <Dialog v-model:open="open">
      <DialogContent class="sm:max-w-3xl">
        <DialogHeader>
          <DialogTitle>{{ activePoster?.title }}</DialogTitle>
          <DialogDescription>{{ activePoster?.alt }}</DialogDescription>
        </DialogHeader>
        <div
          v-if="activePoster"
          class="space-y-4"
        >
          <img
            :src="activePoster.src"
            :alt="activePoster.alt"
            class="max-h-[70vh] w-full rounded-lg object-contain"
          />
          <div class="flex items-center justify-between">
            <button
              type="button"
              class="inline-flex min-h-10 items-center gap-2 rounded-lg border px-3 text-sm font-medium"
              @click="moveViewer(-1)"
            >
              <ArrowLeft class="size-4" />
              Sebelumnya
            </button>
            <button
              type="button"
              class="inline-flex min-h-10 items-center gap-2 rounded-lg border px-3 text-sm font-medium"
              @click="moveViewer(1)"
            >
              Berikutnya
              <ArrowRight class="size-4" />
            </button>
          </div>
        </div>
      </DialogContent>
    </Dialog>
  </section>
</template>
