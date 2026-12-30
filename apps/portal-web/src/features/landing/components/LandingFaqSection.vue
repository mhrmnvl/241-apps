<script setup lang="ts">
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from '@mts241alikhlash/ui/accordion'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import { PENDING_ANSWER, PENDING_QUESTIONS } from '../data/sampleAdmission'
import type { SchoolIdentitySnapshot } from '../types'
import { ADMISSION_URL } from '../utils/publicLinks'
import SearchField from '@/shared/components/SearchField.vue'
import AccordionToggleIcon from './AccordionToggleIcon.vue'
import LandingAskForm from './LandingAskForm.vue'
import LandingSectionHead from './LandingSectionHead.vue'

interface Answer {
  question: string
  answer: string
  link?: { label: string; href: string }
}

const props = defineProps<{
  identity: SchoolIdentitySnapshot | null
  serviceHours: string | null
  curriculumName: string | null
}>()

const keyword = ref('')
const admissionLink = { label: 'Buka situs PPDB', href: ADMISSION_URL }

const answers = computed<Answer[]>(() => [
  {
    question: 'Bagaimana cara mendaftar siswa baru?',
    answer: 'Lewat situs PPDB: buat akun, isi formulir, lalu unggah berkas.',
    link: admissionLink,
  },
  {
    question: 'Kapan pendaftaran dibuka?',
    answer: 'Jadwal setiap gelombang ditampilkan di situs PPDB.',
    link: admissionLink,
  },
  {
    question: 'Berapa biaya pendidikannya?',
    answer: 'Rincian biaya ditampilkan di situs PPDB.',
    link: admissionLink,
  },
  {
    question: 'Jam berapa madrasah bisa dihubungi?',
    answer: props.serviceHours?.trim() || PENDING_ANSWER,
  },
  {
    question: 'Kurikulum apa yang dipakai?',
    answer: props.curriculumName?.trim() || PENDING_ANSWER,
    link: { label: 'Lihat pelajaran tiap kelas', href: '/students#kurikulum' },
  },
  ...PENDING_QUESTIONS.map((question) => ({
    question,
    answer: PENDING_ANSWER,
  })),
])

const visibleAnswers = computed(() => {
  const needle = keyword.value.trim().toLowerCase()
  return answers.value.filter(({ question, answer }) =>
    `${question} ${answer}`.toLowerCase().includes(needle),
  )
})
</script>

<template>
  <section
    id="tanya-jawab"
    class="faq-section"
    aria-labelledby="faq-heading"
  >
    <div class="faq-layout">
      <div class="faq-main">
        <LandingSectionHead
          id="faq-heading"
          title="Yang sering ditanyakan"
        />
        <SearchField
          v-model="keyword"
          label="Cari pertanyaan"
          placeholder="Misalnya biaya"
        />
      </div>
      <div class="faq-answers">
        <p
          v-if="visibleAnswers.length === 0"
          role="status"
          class="faq-empty"
        >
          Belum ada jawaban untuk "{{ keyword.trim() }}". Tanyakan langsung
          lewat formulir ini.
        </p>
        <Accordion
          v-else
          type="multiple"
          :default-value="
            visibleAnswers.slice(0, 1).map(({ question }) => question)
          "
        >
          <AccordionItem
            v-for="item in visibleAnswers"
            :key="item.question"
            :value="item.question"
          >
            <AccordionTrigger>
              {{ item.question }}
              <template #icon><AccordionToggleIcon /></template>
            </AccordionTrigger>
            <AccordionContent>
              <p>{{ item.answer }}</p>
              <Button
                v-if="item.link"
                as="a"
                variant="link"
                :href="item.link.href"
              >
                {{ item.link.label }}
              </Button>
            </AccordionContent>
          </AccordionItem>
        </Accordion>
      </div>
      <LandingAskForm
        class="faq-contact"
        :phone="identity?.phone ?? null"
        :email="identity?.email ?? null"
      />
    </div>
  </section>
</template>
