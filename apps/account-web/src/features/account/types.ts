import type { Component } from 'vue'
import type { SsoApp } from '@mts241alikhlash/platform/auth'

export interface UpcomingAgenda {
  id: string
  title: string
  startTime: string
  endTime: string | null
  location: string | null
}

export interface LauncherAppDetail {
  icon: Component
  tile: string
  wash: string
  mark: string
  description: string
}

export interface LauncherGroup {
  title: string
  keys: readonly string[]
}

export interface LauncherTile extends SsoApp {
  group: string
}
