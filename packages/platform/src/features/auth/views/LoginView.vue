<script setup lang="ts">
import { useRoute } from 'vue-router'
import { signInTarget, ssoService } from '../services/ssoService'
import AuthLogo from '../components/AuthLogo.vue'
import LoginForm from '../components/LoginForm.vue'
import LoginHero from '../components/LoginHero.vue'
import type { LoginSubmit } from '../composables/useLoginForm'

withDefaults(
  defineProps<{
    google?: boolean
    staffLink?: boolean
    submit?: LoginSubmit
  }>(),
  { google: true, staffLink: true, submit: undefined },
)

const route = useRoute()
</script>

<template>
  <div class="grid min-h-svh lg:h-svh lg:grid-cols-2 lg:overflow-hidden">
    <div
      class="flex flex-col gap-4 bg-card [--ff-label-bg:var(--card)] p-6 md:p-8 lg:overflow-y-auto lg:pb-4"
    >
      <div
        class="flex flex-1 flex-col items-center justify-start gap-8 pt-4 lg:justify-center lg:pt-0"
      >
        <header>
          <AuthLogo wordmark />
        </header>
        <LoginForm
          class="w-full max-w-sm"
          :google="google"
          :submit="submit"
        />
      </div>
      <footer
        v-if="staffLink"
        class="flex justify-center"
      >
        <button
          type="button"
          class="cursor-pointer text-sm font-medium text-muted-foreground underline-offset-4 hover:text-foreground hover:underline"
          @click="ssoService.startSignIn(signInTarget(route.query))"
        >
          Masuk sebagai staf
        </button>
      </footer>
    </div>
    <LoginHero />
  </div>
</template>
