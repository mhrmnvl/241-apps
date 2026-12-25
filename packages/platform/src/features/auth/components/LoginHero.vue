<script setup lang="ts">
import { ref } from 'vue'
import { ArrowLeft, ArrowRight } from '@lucide/vue'
import baiatImg from '../../../assets/hero/baiat.webp'
import inhouseTrainingImg from '../../../assets/hero/inhouse-training.webp'
import mabitRgImg from '../../../assets/hero/mabit-rg.webp'
import mabitUgImg from '../../../assets/hero/mabit-ug.webp'
import rapatEvaluasiImg from '../../../assets/hero/rapat-evaluasi.webp'
import rapatOrangtuaImg from '../../../assets/hero/rapat-orangtua.webp'
import tahfidzImg from '../../../assets/hero/tahfidz.webp'

const slides = [
  {
    src: baiatImg,
    title: "Bai'at Santri",
    caption:
      'Upacara rutin tempat santri berikrar dan menumbuhkan kedisiplinan.',
  },
  {
    src: tahfidzImg,
    title: "Tahfidz Al-Qur'an",
    caption:
      "Program unggulan madrasah untuk mencetak generasi penghafal Al-Qur'an.",
  },
  {
    src: mabitRgImg,
    title: 'Mabit Rijaalul Ghad',
    caption:
      'Program pembentukan iman, takwa, dan karakter santri melalui bina malam.',
  },
  {
    src: mabitUgImg,
    title: 'Mabit Ummahatul Ghad',
    caption:
      'Program pembentukan iman, takwa, dan karakter santri melalui bina malam.',
  },
  {
    src: rapatOrangtuaImg,
    title: 'Rapat Orang Tua',
    caption: 'Madrasah dan orang tua berjalan bersama.',
  },
  {
    src: inhouseTrainingImg,
    title: 'In-House Training Guru',
    caption: 'Guru terus belajar demi mutu pendidikan yang lebih baik.',
  },
  {
    src: rapatEvaluasiImg,
    title: 'Rapat Evaluasi',
    caption: 'Evaluasi bersama agar pembelajaran terus membaik.',
  },
]

const current = ref(0)
const opened = ref(new Set([0]))

function go(step: number) {
  current.value = (current.value + step + slides.length) % slides.length
  opened.value.add(current.value)
}
</script>

<template>
  <div class="hero relative hidden p-4 lg:block">
    <div class="relative h-full overflow-hidden rounded-4xl">
      <img
        v-for="(slide, index) in slides"
        :key="slide.src"
        loading="lazy"
        :src="opened.has(index) ? slide.src : undefined"
        alt=""
        class="absolute inset-0 h-full w-full object-cover transition-opacity duration-700"
        :class="index === current ? 'opacity-100' : 'opacity-0'"
      />
      <div
        class="absolute inset-0 bg-linear-to-t from-black/40 via-transparent to-transparent"
      />

      <div
        class="absolute bottom-4 left-4 w-max max-w-[calc(100%-6rem)] rounded-2xl border border-white/15 bg-black/40 p-3 text-white backdrop-blur-md"
        aria-live="polite"
      >
        <p class="text-sm font-medium text-white">
          {{ slides[current].title }}
        </p>
        <p class="mt-0.5 text-xs text-white/85">
          {{ slides[current].caption }}
        </p>
      </div>
    </div>

    <div class="hero-notch hero-notch-top">
      <button
        type="button"
        aria-label="Foto sebelumnya"
        class="relative z-10 flex size-10 items-center justify-center rounded-full bg-muted text-foreground transition-colors hover:bg-border focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
        @click="go(-1)"
      >
        <ArrowLeft class="size-4" />
      </button>
    </div>

    <div class="hero-notch hero-notch-bottom">
      <button
        type="button"
        aria-label="Foto berikutnya"
        class="relative z-10 flex size-10 items-center justify-center rounded-full bg-muted text-foreground transition-colors hover:bg-border focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
        @click="go(1)"
      >
        <ArrowRight class="size-4" />
      </button>
    </div>
  </div>
</template>

<style scoped>
.hero {
  --hero-bg: var(--card);
  background: var(--hero-bg);
}

.hero-notch {
  position: absolute;
  box-sizing: border-box;
  width: 56px;
  height: 56px;
  padding: 8px;
  border-radius: 50%;
  background: var(--hero-bg);
}

.hero-notch::before,
.hero-notch::after {
  content: '';
  position: absolute;
}

.hero-notch::before {
  width: 48px;
  height: 20px;
}

.hero-notch::after {
  width: 20px;
  height: 48px;
}

.hero-notch-top {
  top: calc(1rem - 8px);
  left: calc(1rem - 8px);
}

.hero-notch-top::before {
  top: 8px;
  left: 28px;
  background: radial-gradient(
    circle 20px at 100% 20px,
    transparent 19.5px,
    var(--hero-bg) 20px
  );
}

.hero-notch-top::after {
  top: 28px;
  left: 8px;
  background: radial-gradient(
    circle 20px at 20px 100%,
    transparent 19.5px,
    var(--hero-bg) 20px
  );
}

.hero-notch-bottom {
  right: calc(1rem - 8px);
  bottom: calc(1rem - 8px);
}

.hero-notch-bottom::before {
  right: 28px;
  bottom: 8px;
  background: radial-gradient(
    circle 20px at 0 calc(100% - 20px),
    transparent 19.5px,
    var(--hero-bg) 20px
  );
}

.hero-notch-bottom::after {
  right: 8px;
  bottom: 28px;
  background: radial-gradient(
    circle 20px at calc(100% - 20px) 0,
    transparent 19.5px,
    var(--hero-bg) 20px
  );
}
</style>
