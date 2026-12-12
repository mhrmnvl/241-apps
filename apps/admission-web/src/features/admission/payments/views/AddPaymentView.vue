<script setup lang="ts">
import { BackButton } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
  <div class="space-y-4 p-4 sm:p-6">
    <div class="flex items-center gap-3">
      <BackButton
        label="Kembali"
        to="/admin/payments"
      />
      <div>
        <h1 class="text-xl font-semibold">Catat Pembayaran</h1>
        <p class="text-sm text-muted-foreground">
          Input pembayaran pendaftar langsung oleh panitia PSB.
        </p>
      </div>
    </div>

    <Card
      gap="none"
      class="max-w-2xl"
    >
      <CardHeader standard>
        <CardTitle size="md">Formulir Bukti Pembayaran</CardTitle>
      </CardHeader>
      <CardContent class="p-4">
        <AddPaymentForm
          :active="true"
          :initial-application-id="initialApplicationId"
          @saved="void router.push('/admin/payments?status=VERIFIED')"
          @cancel="void router.push('/admin/payments')"
        />
      </CardContent>
    </Card>
  </div>
</template>
