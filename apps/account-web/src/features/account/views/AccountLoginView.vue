<script setup lang="ts">
import { useRoute } from 'vue-router'
import { LoginView } from '@mts241alikhlash/platform/auth/login-view'
import { accountLoginService } from '../services/accountLoginService'

const route = useRoute()

async function signIn({
  identifier,
  password,
}: {
  identifier: string
  password: string
}) {
  const result = await accountLoginService.signIn(identifier, password)
  if (result !== 'ok') throw new Error(result)
  await accountLoginService.continueAfterSignIn(route.query.continue)
}
</script>

<template>
  <LoginView
    :google="false"
    :staff-link="false"
    :submit="signIn"
  />
</template>
