import type { ProxyOptions, UserConfig, UserConfigFnObject } from 'vite'
import type { APP_SERVICES, SERVICE_ROUTES } from './service-routes.js'

export type ServiceName = keyof typeof SERVICE_ROUTES
export type AppName = keyof typeof APP_SERVICES

export function buildServiceProxy(
  services: readonly ServiceName[],
  routes?: Record<string, { port: number; prefixes: readonly string[] }>,
): Record<string, ProxyOptions>

export function defineAppConfig(options: {
  root: string
  app: AppName
  extra?: UserConfig
}): UserConfigFnObject
