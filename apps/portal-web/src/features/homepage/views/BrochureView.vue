<script setup lang="ts">
import { Printer } from '@lucide/vue'
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { computed } from 'vue'
import {
  ADMISSION_URL,
  schoolMetrics,
  usePublicSchoolProfileQuery,
} from '@/features/landing'
import gateUrl from '@/features/landing/assets/gate.svg'
import '@/features/landing/styles/landing-brochure.css'

const { data: profile, isPending, refetch } = usePublicSchoolProfileQuery()

const figures = computed(() =>
  profile.value ? schoolMetrics(profile.value) : [],
)
const programs = computed(() => profile.value?.editorial.highlights ?? [])
const clubs = computed(() =>
  (profile.value?.academic?.extracurriculars ?? []).map(({ name }) => name),
)
const contacts = computed(() => {
  const identity = profile.value?.identity
  return [
    { label: 'Alamat', value: identity?.address },
    { label: 'Telepon', value: identity?.phone },
    { label: 'Email', value: identity?.email },
    {
      label: 'Jam layanan',
      value: profile.value?.editorial.about.serviceHours,
    },
  ].filter(({ value }) => value)
})
const admissionAddress = new URL(ADMISSION_URL).host

function print() {
  window.print()
}
</script>

<template>
  <div class="brochure-page">
    <p
      v-if="isPending"
      role="status"
    >
      Menyiapkan brosur...
    </p>
    <ServiceUnavailable
      v-else-if="!profile"
      subject="Profil madrasah"
      message="Periksa koneksi internet, lalu coba lagi."
      :retry="refetch"
    />
    <template v-else>
      <div class="brochure-bar">
        <p>
          Siap dicetak di kertas A4. Pilih "Simpan sebagai PDF" untuk
          menyimpannya.
        </p>
        <Button
          type="button"
          @click="print"
        >
          <Printer aria-hidden="true" />
          Cetak brosur
        </Button>
      </div>
      <article class="brochure">
        <header class="brochure-cover">
          <div>
            <p class="brochure-name">
              {{ profile.identity?.name ?? 'MTs Persis 241 Al-Ikhlash' }}
            </p>
            <h1 class="brochure-title">
              {{ profile.editorial.hero.headline }}
            </h1>
            <p>{{ profile.editorial.hero.description }}</p>
          </div>
          <img
            :src="gateUrl"
            alt=""
            class="brochure-gate"
          />
        </header>
        <dl
          v-if="figures.length > 0"
          class="brochure-figures"
        >
          <div
            v-for="figure in figures"
            :key="figure.id"
          >
            <dt>{{ figure.label }}</dt>
            <dd>{{ figure.value }}</dd>
          </div>
        </dl>
        <div class="brochure-body">
          <section v-if="profile.editorial.about.vision">
            <h2>Visi</h2>
            <p>{{ profile.editorial.about.vision }}</p>
          </section>
          <section v-if="programs.length > 0">
            <h2>Program unggulan</h2>
            <ul>
              <li
                v-for="program in programs"
                :key="program.title"
              >
                <strong>{{ program.title }}.</strong> {{ program.description }}
              </li>
            </ul>
          </section>
          <section v-if="clubs.length > 0">
            <h2>Ekstrakurikuler</h2>
            <p>{{ clubs.join(', ') }}</p>
          </section>
        </div>
        <footer class="brochure-foot">
          <div>
            <h2>Daftar siswa baru</h2>
            <p class="brochure-address">{{ admissionAddress }}</p>
          </div>
          <dl v-if="contacts.length > 0">
            <div
              v-for="contact in contacts"
              :key="contact.label"
            >
              <dt>{{ contact.label }}</dt>
              <dd>{{ contact.value }}</dd>
            </div>
          </dl>
        </footer>
      </article>
    </template>
  </div>
</template>
