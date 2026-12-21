<script setup lang="ts">
import { BackButton } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardFooter,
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            label="Kembali"
            to="/admin/payments"
          />
          <CardTitle size="lg">Catat Pembayaran</CardTitle>
        </div>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col overflow-auto"
      >
        <div class="max-w-2xl">
          <AddPaymentForm
            :active="true"
            :initial-application-id="initialApplicationId"
            @saved="void router.push('/admin/payments?status=VERIFIED')"
            @cancel="void router.push('/admin/payments')"
          />
        </div>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
