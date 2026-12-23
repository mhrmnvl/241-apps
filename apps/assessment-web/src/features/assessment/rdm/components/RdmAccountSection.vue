<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { formatDateTime } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { CheckCircle2, Pencil, Settings2 } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { rdmApi } from '../api/rdmApi'
import { rdmKeys } from '../queryKeys'
import RdmAccountDialog from './RdmAccountDialog.vue'

const dialogOpen = ref(false)

const accountQuery = useQuery({
  queryKey: rdmKeys.account(),
  queryFn: () => rdmApi.getAccount(),
  retry: false,
})

const account = computed(() => accountQuery.data.value ?? null)
const isServerConfigured = computed(() => account.value?.configured ?? false)
const hasAccount = computed(() => Boolean(account.value?.username))
const isVerified = computed(
  () => hasAccount.value && Boolean(account.value?.verifiedAt),
)
const loadError = computed(() =>
  accountQuery.error.value
    ? readServiceError(accountQuery.error.value, 'Gagal memuat akun RDM.')
    : null,
)
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Akun RDM</CardTitle>
      <Button
        v-if="isServerConfigured"
        :variant="hasAccount ? 'outline' : 'default'"
        @click="dialogOpen = true"
      >
        <Pencil v-if="hasAccount" />
        <Settings2 v-else />
        {{ hasAccount ? 'Ubah' : 'Atur Akun' }}
      </Button>
    </CardHeader>

    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <div
        v-if="loadError"
        role="alert"
        class="space-y-3 rounded-md border p-4"
      >
        <p class="text-control text-destructive">{{ loadError }}</p>
        <Button
          type="button"
          variant="outline"
          @click="accountQuery.refetch()"
        >
          Coba Lagi
        </Button>
      </div>

      <div
        v-else-if="accountQuery.isPending.value"
        class="grid gap-4 sm:grid-cols-3"
      >
        <Skeleton
          v-for="n in 3"
          :key="n"
          class="h-12 w-full rounded-md"
        />
      </div>

      <dl
        v-else
        class="grid gap-4 sm:grid-cols-3"
      >
        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Status Akun RDM
          </dt>
          <dd class="mt-1">
            <Badge
              v-if="!isServerConfigured"
              variant="outline"
            >
              Integrasi belum aktif
            </Badge>
            <Badge
              v-else-if="isVerified"
              variant="success"
            >
              <CheckCircle2 class="size-3" />
              Terverifikasi
            </Badge>
            <Badge
              v-else-if="hasAccount"
              variant="warning"
            >
              Belum terverifikasi
            </Badge>
            <Badge
              v-else
              variant="outline"
            >
              Belum diatur
            </Badge>
          </dd>
        </div>

        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Username RDM
          </dt>
          <dd class="mt-1">
            {{ account?.username || '-' }}
          </dd>
        </div>

        <div>
          <dt class="text-[var(--text-label)] text-muted-foreground">
            Terakhir Diverifikasi
          </dt>
          <dd class="mt-1">
            {{ formatDateTime(account?.verifiedAt) }}
          </dd>
        </div>
      </dl>
    </CardContent>
  </Card>

  <RdmAccountDialog
    v-model:open="dialogOpen"
    :has-account="hasAccount"
    :initial-username="account?.username"
    :verified="isVerified"
  />
</template>
