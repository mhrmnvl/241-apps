<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Pencil, Settings2, ShieldCheck } from '@lucide/vue'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@mts241alikhlash/ui/dropdown-menu'
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import { useAuthSession, useRoleGuard } from '@mts241alikhlash/platform/auth'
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

const isSelf = computed(() => currentUser.value?.id === props.user.id)
const canEditAccount = computed(() => can('users.update'))
const canManageRoles = computed(() => can('roles.read') && can('roles.assign'))
const hasAnyAction = computed(
  () => canEditAccount.value || canManageRoles.value,
)

function openEditAccount() {
  if (isSelf.value) return
  void router.push({ name: 'UserRoleEdit', params: { id: props.user.id } })
}

function openManageRoles() {
  if (isSelf.value) return
  dialogOpen.value = true
}
</script>

<template>
  <div
    v-if="hasAnyAction"
    class="flex items-center gap-2"
  >
    <Tooltip :delay-duration="300">
      <TooltipTrigger as-child>
        <DropdownMenu :modal="false">
          <DropdownMenuTrigger
            class="size-8 p-0 flex items-center justify-center data-[state=open]:bg-muted border-none text-muted-foreground hover:bg-muted focus:ring-0 shadow-none rounded-md outline-none focus-visible:ring-1 focus-visible:ring-ring transition-colors"
            :data-testid="`user-actions-${user.id}`"
          >
            <span class="sr-only">Opsi</span>
            <Settings2 class="size-4" />
          </DropdownMenuTrigger>
          <DropdownMenuContent
            align="end"
            class="w-48"
          >
            <DropdownMenuItem
              v-if="canEditAccount"
              :disabled="isSelf"
              data-testid="edit-account-item"
              @click="openEditAccount"
            >
              <Pencil class="size-4 text-muted-foreground" />
              <span>Ubah Akun</span>
            </DropdownMenuItem>
            <DropdownMenuItem
              v-if="canManageRoles"
              :disabled="isSelf"
              data-testid="manage-role-item"
              @click="openManageRoles"
            >
              <ShieldCheck class="size-4 text-muted-foreground" />
              <span>Kelola Role</span>
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </TooltipTrigger>
      <TooltipContent side="left">
        <p>Pilihan Aksi</p>
      </TooltipContent>
    </Tooltip>

    <ManageUserRoleDialog
      v-if="canManageRoles"
      v-model:open="dialogOpen"
      :user="user"
      :roles="roles"
    />
  </div>
  <span
    v-else
    class="text-xs text-muted-foreground"
    >-</span
  >
</template>
