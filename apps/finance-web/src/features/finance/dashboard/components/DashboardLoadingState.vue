<script setup lang="ts">
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
</script>

<template>
  <div
    class="shrink-0 space-y-4"
    data-testid="dashboard-loading"
  >
    <Card gap="none">
      <CardContent
        variant="standard"
        class="space-y-2"
      >
        <Skeleton class="h-4 w-36" />
        <Skeleton class="h-8 w-56" />
      </CardContent>
    </Card>
    <div class="grid gap-4 md:grid-cols-3">
      <Card
        v-for="n in 3"
        :key="n"
        gap="none"
      >
        <CardContent
          variant="standard"
          class="space-y-2"
        >
          <Skeleton class="h-4 w-36" />
          <Skeleton class="h-8 w-44" />
        </CardContent>
      </Card>
    </div>
    <div class="grid gap-4 lg:grid-cols-2">
      <Card gap="none">
        <CardContent
          variant="standard"
          class="space-y-2"
        >
          <Skeleton class="h-5 w-40" />
          <Skeleton class="h-12 w-full" />
        </CardContent>
      </Card>
      <Card gap="none">
        <CardContent
          variant="standard"
          class="space-y-2"
        >
          <Skeleton class="h-5 w-40" />
          <Skeleton class="h-12 w-full" />
        </CardContent>
      </Card>
    </div>
  </div>
</template>
