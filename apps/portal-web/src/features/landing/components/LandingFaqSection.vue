<script setup lang="ts">
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from '@mts241alikhlash/ui/accordion'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { usePublicAdmissionQuery } from '../composables/useLanding'
import { sectionHref } from '../data/landingSections'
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

const { data: admission, isPending } = usePublicAdmissionQuery()
const keyword = ref('')
const admissionLink = { label: 'Buka situs PPDB', href: ADMISSION_URL }

const answers = computed<Answer[]>(() => {
  const list: Answer[] = (admission.value?.questions ?? []).map((item) => ({
    ...item,
    link: admissionLink,
  }))
  const hours = props.serviceHours?.trim()
  if (hours) {
    list.push({
      question: 'Jam berapa madrasah bisa dihubungi?',
      answer: hours,
    })
  }
  const curriculum = props.curriculumName?.trim()
  if (curriculum) {
    list.push({
      question: 'Kurikulum apa yang dipakai?',
      answer: curriculum,
      link: {
        label: 'Lihat pelajaran tiap kelas',
        href: sectionHref('kurikulum'),
      },
    })
  }
  return list
})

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
          title="Pertanyaan yang sering diajukan"
        />
        <SearchField
          v-if="answers.length"
          v-model="keyword"
          label="Cari pertanyaan"
          placeholder="Misalnya biaya"
        />
      </div>
      <div
        v-if="answers.length"
        class="faq-answers"
      >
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
          :key="String(isPending)"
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
                as-child
                variant="link"
              >
                <RouterLink
                  v-if="item.link.href.startsWith('/')"
                  :to="item.link.href"
                  >{{ item.link.label }}</RouterLink
                >
                <a
                  v-else
                  :href="item.link.href"
                  >{{ item.link.label }}</a
                >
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
