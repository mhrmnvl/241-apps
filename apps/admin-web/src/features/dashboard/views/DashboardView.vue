<script setup lang="ts">
import { KeyRound, ScrollText, Shield, Users } from '@lucide/vue'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import StatCard from '../components/StatCard.vue'
import { useDashboardStats } from '../composables/useDashboardStats'

const {
  canReadUsers,
  canReadRoles,
  canReadAuditLogs,
  hasAnyStat,
  users,
  roles,
  permissions,
  auditLogs,
} = useDashboardStats()
</script>

<template>
  <div class="space-y-6 p-4 sm:p-6">
    <div>
      <h1 class="text-2xl font-semibold">Dasbor</h1>
      <p class="text-sm text-muted-foreground">Ringkasan platform</p>
    </div>

    <div
      v-if="hasAnyStat"
      class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4"
    >
      <StatCard
        v-if="canReadUsers"
        title="Akun"
        :icon="Users"
        :value="users.data.value"
        :is-pending="users.isPending.value"
        :is-error="users.isError.value"
        :is-fetching="users.isFetching.value"
        :on-retry="() => void users.refetch()"
      />
      <StatCard
        v-if="canReadRoles"
        title="Role"
        :icon="Shield"
        :value="roles.data.value"
        :is-pending="roles.isPending.value"
        :is-error="roles.isError.value"
        :is-fetching="roles.isFetching.value"
        :on-retry="() => void roles.refetch()"
      />
      <StatCard
        v-if="canReadRoles"
        title="Permission"
        :icon="KeyRound"
        :value="permissions.data.value"
        :is-pending="permissions.isPending.value"
        :is-error="permissions.isError.value"
        :is-fetching="permissions.isFetching.value"
        :on-retry="() => void permissions.refetch()"
      />
      <StatCard
        v-if="canReadAuditLogs"
        title="Entri audit (24 jam)"
        :icon="ScrollText"
        :value="auditLogs.data.value"
        :is-pending="auditLogs.isPending.value"
        :is-error="auditLogs.isError.value"
        :is-fetching="auditLogs.isFetching.value"
        :on-retry="() => void auditLogs.refetch()"
      />
    </div>

    <Card
      v-else
      gap="none"
      class="shadow-none"
    >
      <CardContent variant="standard">
        <p class="text-sm text-muted-foreground">
          Gunakan menu navigasi di samping untuk mengakses fitur administrasi
          yang tersedia untuk akun Anda.
        </p>
      </CardContent>
    </Card>
  </div>
</template>
