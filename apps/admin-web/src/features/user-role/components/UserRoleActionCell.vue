<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { LockOpen, MonitorSmartphone, Pencil, ShieldCheck } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { useAuthSession, useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ActionCell } from '@mts241alikhlash/ui'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { userRoleApi } from '../api/userRoleApi'
import type { RoleSummary, UserAccount } from '../types'
import ManageUserRoleDialog from './ManageUserRoleDialog.vue'
import UserSessionsDialog from './UserSessionsDialog.vue'
import { queryKeys } from '@/shared/queryKeys'

const props = defineProps<{
  user: UserAccount
  roles: RoleSummary[]
}>()

const router = useRouter()
const { user: currentUser } = useAuthSession()
const { can } = useRoleGuard()

const queryClient = useQueryClient()

const dialogOpen = ref(false)
const sessionsOpen = ref(false)

const unlockMutation = useMutation({
  mutationFn: () => userRoleApi.unlockUser(props.user.id),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: queryKeys.users })
    toast.success('Kunci akun berhasil dibuka.')
  },
  onError: (error: unknown) => {
    toast.error(readServiceError(error, 'Gagal membuka kunci akun.'))
  },
})

const canManageRoles = computed(() => can('roles.read') && can('roles.assign'))
const canReadSessions = computed(() => can('sessions.read'))
const items = computed(() => {
  const disabled = currentUser.value?.id === props.user.id
  return [
    {
      visible: can('users.update'),
      label: 'Ubah Akun',
      icon: Pencil,
      disabled,
      onClick: () =>
        void router.push({
          name: 'UserRoleEdit',
          params: { id: props.user.id },
        }),
    },
    {
      visible: canManageRoles.value,
      label: 'Kelola Role',
      icon: ShieldCheck,
      disabled,
      onClick: () => {
        dialogOpen.value = true
      },
    },
    {
      visible: can('users.update') && props.user.lockedUntil != null,
      label: 'Buka Kunci Akun',
      icon: LockOpen,
      disabled: disabled || unlockMutation.isPending.value,
      onClick: () => unlockMutation.mutate(),
    },
    {
      visible: canReadSessions.value,
      label: 'Sesi Login',
      icon: MonitorSmartphone,
      disabled,
      onClick: () => {
        sessionsOpen.value = true
      },
    },
  ].filter((item) => item.visible)
})
</script>

<template>
  <template v-if="items.length > 0">
    <ActionCell
      :items="items"
      hide-edit
      hide-delete
    />
    <ManageUserRoleDialog
      v-if="canManageRoles"
      v-model:open="dialogOpen"
      :user="user"
      :roles="roles"
    />
    <UserSessionsDialog
      v-if="canReadSessions"
      v-model:open="sessionsOpen"
      :user="user"
    />
  </template>
  <span
    v-else
    class="text-muted-foreground"
    >-</span
  >
</template>
