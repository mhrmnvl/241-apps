import { createApp } from 'vue'
import type { Component } from 'vue'
import '@/style.css'
import { AppRoot } from '@mts241alikhlash/ui'
import { createGamesRouter } from '@/app/router'
import {
  applyMotionAttribute,
  isGameMotionEnabled,
} from '@/shared/motion/useMotionPreference'

applyMotionAttribute(isGameMotionEnabled())

const app = createApp(AppRoot as Component)
app.config.errorHandler = (error) => console.error(error)
app.use(createGamesRouter()).mount('#app')
