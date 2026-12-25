<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Pencil, ShieldCheck } from '@lucide/vue'
import { useAuthSession, useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ActionCell } from '@mts241alikhlash/ui'
import type { RoleSummary, UserAccount } from '../types'
import ManageUserRoleDialog from './ManageUserRoleDialog.vue'

const props = defineProps<{
  user: UserAccount
  roles: RoleSummary[]
}>()

const router = useRouter()
const { user: currentUser } = useAuthSession()
const { can } = useRoleGuard()

const dialogOpen = ref(false)

const canManageRoles = computed(() => can('roles.read') && can('roles.assign'))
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
  </template>
  <span
    v-else
    class="text-muted-foreground"
    >-</span
  >
</template>
