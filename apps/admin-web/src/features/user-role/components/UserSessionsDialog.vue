<script setup lang="ts">
import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { formatDateTime } from '@mts241alikhlash/web-shared/utils/format'
import { userRoleApi } from '../api/userRoleApi'
import type { UserAccount } from '../types'
import { queryKeys } from '@/shared/queryKeys'

const props = defineProps<{ user: UserAccount }>()

const open = defineModel<boolean>('open', { required: true })

const { can } = useRoleGuard()
const queryClient = useQueryClient()

const sessionsKey = computed(() => queryKeys.usersSessions(props.user.id))
const sessionsQuery = useQuery({
  queryKey: sessionsKey,
  queryFn: () => userRoleApi.listSessions(props.user.id),
  enabled: open,
})
const sessions = computed(() => sessionsQuery.data.value ?? [])

const revokeMutation = useMutation({
  mutationFn: () => userRoleApi.revokeSessions(props.user.id),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: sessionsKey.value })
    toast.success('Pengguna dikeluarkan dari semua perangkat.')
  },
  onError: (error: unknown) => {
    toast.error(readServiceError(error, 'Gagal mengeluarkan pengguna.'))
  },
})
</script>

<template>
  <Dialog
    v-model:open="open"
    :busy="revokeMutation.isPending.value"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Sesi Login</DialogTitle>
        <DialogDescription>
          Perangkat yang sedang memakai akun
          <span class="font-semibold text-foreground">{{
            user.username
          }}</span>.
        </DialogDescription>
      </DialogHeader>

      <DialogBody>
        <Skeleton
          v-if="sessionsQuery.isPending.value"
          class="h-24 w-full"
        />
        <ServiceUnavailable
          v-else-if="sessionsQuery.isError.value"
          subject="Sesi login"
          :message="
            readServiceError(
              sessionsQuery.error.value,
              'Terjadi kesalahan saat mengambil sesi login.',
            )
          "
          :retry="() => void sessionsQuery.refetch()"
          :is-retrying="sessionsQuery.isFetching.value"
        />
        <p
          v-else-if="sessions.length === 0"
          class="py-4 text-center text-sm text-muted-foreground"
        >
          Tidak ada sesi yang aktif.
        </p>
        <ul
          v-else
          class="divide-y rounded-md border"
        >
          <li
            v-for="session in sessions"
            :key="session.id"
            class="space-y-0.5 px-4 py-2"
          >
            <p class="font-medium wrap-break-word">
              {{ session.userAgent ?? 'Perangkat tidak dikenal' }}
            </p>
            <p class="text-control text-muted-foreground tabular-nums">
              {{ session.ipAddress ?? '-' }} · terakhir dipakai
              {{ formatDateTime(session.lastUsedAt, { zone: true }) }}
            </p>
          </li>
        </ul>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="revokeMutation.isPending.value"
          @click="open = false"
        >
          Tutup
        </Button>
        <Button
          v-if="can('sessions.create') && sessions.length > 0"
          type="button"
          variant="destructive"
          data-testid="revoke-sessions-button"
          :disabled="revokeMutation.isPending.value"
          @click="revokeMutation.mutate()"
        >
          {{
            revokeMutation.isPending.value
              ? 'Mengeluarkan...'
              : 'Keluarkan dari Semua Perangkat'
          }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
