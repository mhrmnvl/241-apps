<script setup lang="ts">
import { computed } from 'vue'
import { usePublicAdmissionQuery } from '../composables/useLanding'
import { hasAdmissionPart } from '../utils/admissionPart'
import AdmissionDocuments from './AdmissionDocuments.vue'
import AdmissionSteps from './AdmissionSteps.vue'
import AdmissionWaves from './AdmissionWaves.vue'
import LandingSectionHead from './LandingSectionHead.vue'

const { data: admission, isPending } = usePublicAdmissionQuery()
const waves = computed(() => admission.value?.waves ?? null)
</script>

<template>
  <section
    v-if="isPending || hasAdmissionPart(admission)"
    id="ppdb"
    class="admission-section"
    aria-labelledby="admission-heading"
  >
    <LandingSectionHead
      id="admission-heading"
      title="Alur pendaftaran siswa baru"
      :lead="
        admission?.steps.length
          ? 'Semua langkahnya bisa diselesaikan dari rumah.'
          : undefined
      "
    />
    <p
      v-if="!admission"
      role="status"
    >
      Memuat info pendaftaran...
    </p>
    <template v-else>
      <AdmissionSteps
        v-if="admission.steps.length"
        :steps="admission.steps"
      />
      <div
        class="admission-cards"
        :class="{ 'admission-cards--single': !admission.documents.length }"
      >
        <AdmissionWaves :waves="waves" />
        <AdmissionDocuments
          v-if="admission.documents.length"
          :documents="admission.documents"
          :has-seats="
            waves?.some(({ remainingQuota }) => remainingQuota > 0) ?? false
          "
        />
      </div>
    </template>
  </section>
</template>
