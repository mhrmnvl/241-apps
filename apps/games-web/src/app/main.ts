import { createApp } from 'vue'
import type { Component } from 'vue'
import '@/style.css'
import App from '@/app/App.vue'
import { createGamesRouter } from '@/app/router'
import {
  applyMotionAttribute,
  isGameMotionEnabled,
} from '@/shared/motion/useMotionPreference'

applyMotionAttribute(isGameMotionEnabled())

const app = createApp(App as Component)
app.config.errorHandler = (error) => console.error(error)
app.use(createGamesRouter()).mount('#app')
