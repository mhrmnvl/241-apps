<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { BookOpen, Clock, Play, Sparkles } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useQuestionBank } from '@/features/question-bank/composables/useQuestionBank'
import { GAME_CATALOG } from '../catalog/game-catalog'

const bank = useQuestionBank()

onMounted(() => {
  void bank.loadPacks().catch(() => undefined)
})

const totalQuestions = computed(() =>
  bank.packs.value.reduce((sum, pack) => sum + pack.questions.length, 0),
)

const readyGameCount = computed(
  () => GAME_CATALOG.filter((g) => g.status === 'READY').length,
)
</script>

<template>
  <div class="space-y-6">
    <section
      class="flex flex-wrap items-center justify-between gap-4 rounded-2xl border border-border bg-card p-6 shadow-xs"
    >
      <div class="space-y-2">
        <Badge variant="secondary">
          <Sparkles class="size-3.5" />
          {{ readyGameCount }} Game Kelas Siap Main
        </Badge>
        <h1 class="font-game text-3xl font-bold tracking-tight">241 Games</h1>
        <p class="max-w-xl text-sm text-muted-foreground">
          Kumpulan game kuis edukasi ramah proyektor dengan satu Bank Soal
          bersama ({{ bank.packs.value.length }} paket, {{ totalQuestions }}
          soal siap dipakai).
        </p>
      </div>

      <Button
        as-child
        variant="outline"
        size="lg"
      >
        <router-link to="/bank-soal">
          <BookOpen class="size-4" />
          Kelola Bank Soal
        </router-link>
      </Button>
    </section>

    <section class="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
      <Card
        v-for="game in GAME_CATALOG"
        :key="game.id"
      >
        <CardHeader>
          <div class="overflow-hidden rounded-xl border border-border">
            <img
              :src="game.image"
              :alt="game.imageAlt"
              class="aspect-video w-full object-cover transition-transform duration-300"
              :class="
                game.status === 'READY'
                  ? 'hover:scale-105'
                  : 'opacity-75 saturate-75'
              "
            />
          </div>
          <div class="mt-2 flex items-center justify-between gap-2">
            <span
              class="flex size-9 items-center justify-center rounded-lg"
              :class="
                game.status === 'READY'
                  ? 'bg-primary/10 text-primary'
                  : 'bg-muted text-muted-foreground'
              "
            >
              <component
                :is="game.icon"
                class="size-5"
              />
            </span>
            <Badge :variant="game.status === 'READY' ? 'success' : 'secondary'">
              {{ game.badgeLabel }}
            </Badge>
          </div>
          <CardTitle>{{ game.title }}</CardTitle>
          <CardDescription>{{ game.description }}</CardDescription>
        </CardHeader>
        <CardContent>
          <ul class="space-y-1 text-sm text-muted-foreground">
            <li
              v-for="item in game.bullets"
              :key="item"
            >
              • {{ item }}
            </li>
          </ul>
        </CardContent>
        <CardFooter class="mt-auto">
          <Button
            v-if="game.status === 'READY' && game.to"
            as-child
            class="w-full"
          >
            <router-link :to="game.to">
              <Play class="size-4" />
              {{ game.ctaLabel }}
            </router-link>
          </Button>
          <Button
            v-else
            type="button"
            variant="secondary"
            class="w-full"
            disabled
          >
            <Clock class="size-4" />
            {{ game.ctaLabel }}
          </Button>
        </CardFooter>
      </Card>
    </section>
  </div>
</template>
