<script setup lang="ts">
import { PageCard } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import AddPaymentForm from '../components/AddPaymentForm.vue'

const route = useRoute()
const router = useRouter()
const initialApplicationId = computed(() =>
  typeof route.query.applicationId === 'string'
    ? route.query.applicationId
    : null,
)
</script>

<template>
  <PageCard
    title="Catat Pembayaran"
    back-label="Kembali ke daftar pembayaran"
    @back="void router.push('/admin/payments')"
  >
    <div class="max-w-2xl">
      <AddPaymentForm
        :active="true"
        :initial-application-id="initialApplicationId"
        @saved="void router.push('/admin/payments?status=VERIFIED')"
        @cancel="void router.push('/admin/payments')"
      />
    </div>
  </PageCard>
</template>
