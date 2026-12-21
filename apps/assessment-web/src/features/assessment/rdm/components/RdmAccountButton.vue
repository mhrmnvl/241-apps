<script setup lang="ts">
import { computed, ref } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { KeyRound } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import { rdmApi } from '../api/rdmApi'
import { rdmKeys } from '../queryKeys'
import RdmAccountDialog from './RdmAccountDialog.vue'

const { can } = useRoleGuard()
const canRdm = computed(() => can('assessment-items.rdm'))
const open = ref(false)

const accountQuery = useQuery({
  queryKey: rdmKeys.account(),
  queryFn: () => rdmApi.getAccount(),
  enabled: canRdm,
  retry: false,
})

const account = computed(() => accountQuery.data.value ?? null)
const configured = computed(() => account.value?.configured ?? false)
const hasAccount = computed(() => Boolean(account.value?.username))
const verified = computed(
  () => hasAccount.value && Boolean(account.value?.verifiedAt),
)
</script>

<template>
  <template v-if="canRdm">
    <TooltipProvider :delay-duration="200">
      <Tooltip :disabled="configured">
        <TooltipTrigger as-child>
          <span
            :tabindex="!configured ? 0 : undefined"
            class="inline-flex shrink-0"
            :class="!configured && 'cursor-not-allowed'"
          >
            <Button
              type="button"
              variant="outline"
              :disabled="!configured"
              @click="open = true"
            >
              <KeyRound />
              Akun RDM
            </Button>
          </span>
        </TooltipTrigger>
        <TooltipContent side="top">
          Integrasi RDM belum aktif di server.
        </TooltipContent>
      </Tooltip>
    </TooltipProvider>
    <RdmAccountDialog
      v-if="configured"
      v-model:open="open"
      :has-account="hasAccount"
      :initial-username="account?.username"
      :verified="verified"
    />
  </template>
</template>
