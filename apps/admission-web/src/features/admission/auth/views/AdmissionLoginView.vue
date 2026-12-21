<script setup lang="ts">
import { LoginView } from '@mts241alikhlash/platform/auth/login-view'
import { ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import SignUpDialog from '../components/SignUpDialog.vue'

const route = useRoute()
const router = useRouter()
const signUpOpen = ref(false)

watch(
  () => route.query.signup,
  (signup) => {
    if (signup !== '1') return
    signUpOpen.value = true
    const rest = { ...route.query }
    delete rest.signup
    void router.replace({ query: rest })
  },
  { immediate: true },
)
</script>

<template>
  <LoginView />
  <SignUpDialog v-model="signUpOpen" />
</template>
