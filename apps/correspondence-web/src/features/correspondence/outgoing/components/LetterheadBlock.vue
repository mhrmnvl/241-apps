<script setup lang="ts">
import { computed } from 'vue'
import type { LetterPrintLetterhead } from '../types'

const props = defineProps<{
  letterhead: LetterPrintLetterhead
  logoUrl: string
}>()

const contactLine = computed(() => {
  const parts: string[] = []
  if (props.letterhead.phone?.trim()) {
    parts.push(`Telp. ${props.letterhead.phone.trim()}`)
  }
  if (props.letterhead.email?.trim()) {
    parts.push(`Email: ${props.letterhead.email.trim()}`)
  }
  return parts.join(' · ')
})
</script>

<template>
  <header
    data-testid="letterhead-block"
    class="letter-kop"
  >
    <div class="letter-kop-row">
      <img
        :src="logoUrl"
        alt="Logo madrasah"
        class="letter-kop-logo"
      />
      <div class="letter-kop-text">
        <p
          v-if="letterhead.arabicInstitutionName"
          dir="rtl"
          lang="ar"
          class="font-arabic letter-kop-arabic"
        >
          {{ letterhead.arabicInstitutionName }}
        </p>
        <h1 class="letter-kop-title">
          {{ letterhead.institutionTitle }}
        </h1>
        <p
          v-if="letterhead.accreditationBar"
          class="letter-kop-accreditation"
        >
          {{ letterhead.accreditationBar }}
        </p>
        <p class="letter-kop-address">
          {{ letterhead.addressLines }}
        </p>
        <p
          v-if="contactLine"
          class="letter-kop-contact"
        >
          {{ contactLine }}
        </p>
      </div>
    </div>
    <div class="letter-double-rule" />
  </header>
</template>
