<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { BORROWER_TYPE_LABELS } from '@/shared/labels'
import PolicyFormDialog from '../components/PolicyFormDialog.vue'
import { usePolicies } from '../composables/usePolicies'
import type { BorrowerType, LibraryPolicy, UpdatePolicyInput } from '../types'

const { can } = useRoleGuard()
const canManage = computed(() => can('library-policies.manage'))
const { policies, isPending, isError, refetch, updateMutation } = usePolicies()

const dialogOpen = ref(false)
const editingPolicy = ref<LibraryPolicy | null>(null)
const formError = ref<string | null>(null)

function openEdit(policy: LibraryPolicy) {
  editingPolicy.value = policy
  formError.value = null
  dialogOpen.value = true
}

async function handleSave(payload: {
  borrowerType: BorrowerType
  data: UpdatePolicyInput
}) {
  formError.value = null
  try {
    await updateMutation.mutateAsync({
      borrowerType: payload.borrowerType,
      payload: payload.data,
    })
    dialogOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal memperbarui kebijakan.')
  }
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Kebijakan Perpustakaan</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat kebijakan peminjaman</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil aturan sirkulasi.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <div
          v-else-if="isPending"
          class="grid gap-4 md:grid-cols-2"
        >
          <Skeleton
            v-for="idx in 2"
            :key="idx"
            class="h-48 w-full rounded-lg"
          />
        </div>

        <div
          v-else
          class="grid gap-4 md:grid-cols-2"
        >
          <Card
            v-for="policy in policies"
            :key="policy.borrowerType"
            gap="none"
            class="shadow-none"
          >
            <CardHeader standard>
              <CardTitle size="md">
                Kebijakan {{ BORROWER_TYPE_LABELS[policy.borrowerType] }}
              </CardTitle>
              <Button
                v-if="canManage"
                type="button"
                variant="outline"
                @click="openEdit(policy)"
              >
                Ubah
              </Button>
            </CardHeader>

            <CardContent
              variant="standard"
              class="space-y-3"
            >
              <dl
                class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
              >
                <div class="flex flex-col gap-0.5">
                  <dt class="text-xs text-muted-foreground">
                    Maksimal Pinjaman
                  </dt>
                  <dd class="text-sm font-medium tabular-nums">
                    {{ policy.maxActiveLoans }} buku
                  </dd>
                </div>
                <div class="flex flex-col gap-0.5">
                  <dt class="text-xs text-muted-foreground">Durasi Pinjam</dt>
                  <dd class="text-sm font-medium tabular-nums">
                    {{ policy.loanDurationDays }} hari
                  </dd>
                </div>
                <div class="flex flex-col gap-0.5">
                  <dt class="text-xs text-muted-foreground">Perpanjangan</dt>
                  <dd class="text-sm font-medium tabular-nums">
                    {{ policy.maxRenewals }}x ({{ policy.renewalDurationDays }}
                    hari)
                  </dd>
                </div>
                <div class="flex flex-col gap-0.5">
                  <dt class="text-xs text-muted-foreground">Denda / Hari</dt>
                  <dd class="text-sm font-medium tabular-nums">
                    {{ formatRupiah(policy.dailyFineRupiah) }}
                  </dd>
                </div>
              </dl>

              <div class="flex flex-wrap gap-4 text-sm">
                <div class="flex items-center gap-2">
                  <span class="text-muted-foreground">
                    Blokir saat terlambat:
                  </span>
                  <Badge
                    :variant="
                      policy.blockBorrowOnOverdue ? 'warning' : 'secondary'
                    "
                  >
                    {{ policy.blockBorrowOnOverdue ? 'Aktif' : 'Nonaktif' }}
                  </Badge>
                </div>
                <div class="flex items-center gap-2">
                  <span class="text-muted-foreground">
                    Blokir saat ada denda:
                  </span>
                  <Badge
                    :variant="
                      policy.blockBorrowOnUnpaidFine ? 'warning' : 'secondary'
                    "
                  >
                    {{ policy.blockBorrowOnUnpaidFine ? 'Aktif' : 'Nonaktif' }}
                  </Badge>
                </div>
              </div>
            </CardContent>
          </Card>
        </div>
      </CardContent>
      <CardFooter plain />
    </Card>

    <PolicyFormDialog
      v-model:open="dialogOpen"
      :policy="editingPolicy"
      :submitting="updateMutation.isPending.value"
      :error-message="formError"
      @submit="handleSave"
    />
  </div>
</template>
