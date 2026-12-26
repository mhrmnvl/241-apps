<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { userRoleApi } from '../api/userRoleApi'
import type { RoleSummary, UserAccount } from '../types'
import { queryKeys } from '@/shared/queryKeys'

const props = defineProps<{
  open: boolean
  user: UserAccount
  roles: RoleSummary[]
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

const queryClient = useQueryClient()
const selectedRoleId = computed({
  get: () => roleIdModel.value,
  set: (value: string) => {
    roleIdModel.value = value
    errorMessage.value = null
  },
})

const roleIdModel = ref('')
const errorMessage = ref<string | null>(null)

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      roleIdModel.value = ''
      errorMessage.value = null
    }
  },
)

const assignMutation = useMutation({
  mutationFn: (roleId: string) => userRoleApi.assignRole(roleId, props.user.id),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: queryKeys.users })
    toast.success('Role berhasil ditetapkan ke pengguna.')
    errorMessage.value = null
  },
  onError: (error: unknown) => {
    errorMessage.value = readServiceError(error, 'Gagal menetapkan role.')
  },
})

const unassignMutation = useMutation({
  mutationFn: (roleId: string) =>
    userRoleApi.unassignRole(roleId, props.user.id),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: queryKeys.users })
    toast.success('Role berhasil dicabut dari pengguna.')
    errorMessage.value = null
  },
  onError: (error: unknown) => {
    if (error instanceof ServiceRequestError && error.response.status === 404) {
      errorMessage.value = 'Pengguna tidak memiliki role tersebut.'
      return
    }
    errorMessage.value = readServiceError(error, 'Gagal mencabut role.')
  },
})

const heldRoleIds = computed(() => props.user.roles.map(({ id }) => id))
const isHeld = computed(() => heldRoleIds.value.includes(roleIdModel.value))

const isPending = computed(
  () => assignMutation.isPending.value || unassignMutation.isPending.value,
)

function handleAssign() {
  if (!roleIdModel.value) return
  assignMutation.mutate(roleIdModel.value)
}

function handleUnassign() {
  if (!roleIdModel.value) return
  unassignMutation.mutate(roleIdModel.value)
}
</script>

<template>
  <Dialog
    :open="open"
    :busy="isPending"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Kelola Role Pengguna</DialogTitle>
        <DialogDescription>
          Pilih role lalu tetapkan atau cabut untuk akun
          <span class="font-semibold text-foreground">{{
            user.username
          }}</span>.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div
          class="space-y-1.5"
          data-testid="held-roles"
        >
          <p class="text-control text-muted-foreground">Role saat ini</p>
          <div
            v-if="user.roles.length > 0"
            class="flex flex-wrap gap-1.5"
          >
            <Badge
              v-for="role in user.roles"
              :key="role.id"
              variant="secondary"
            >
              {{ role.name }}
            </Badge>
          </div>
          <p v-else>Belum memiliki role.</p>
        </div>

        <Alert
          v-if="errorMessage"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ errorMessage }}</AlertDescription>
        </Alert>

        <Select
          v-model="selectedRoleId"
          :disabled="isPending || roles.length === 0"
        >
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih role" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="role in roles"
              :key="role.id"
              :value="role.id"
            >
              {{ role.name }} ({{ role.code }})
            </SelectItem>
          </SelectContent>
        </Select>

        <p
          v-if="roles.length === 0"
          class="text-center py-4 text-sm text-muted-foreground"
        >
          Tidak ada data role yang tersedia.
        </p>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="isPending"
          @click="emit('update:open', false)"
        >
          Tutup
        </Button>
        <div class="flex items-center gap-2">
          <Button
            type="button"
            variant="destructive"
            data-testid="unassign-role-button"
            :disabled="isPending || !isHeld"
            @click="handleUnassign"
          >
            {{
              unassignMutation.isPending.value ? 'Mencabut...' : 'Cabut Role'
            }}
          </Button>
          <Button
            type="button"
            data-testid="assign-role-button"
            :disabled="isPending || !selectedRoleId || isHeld"
            @click="handleAssign"
          >
            {{
              assignMutation.isPending.value ? 'Menetapkan...' : 'Tetapkan Role'
            }}
          </Button>
        </div>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
