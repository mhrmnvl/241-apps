import 'vue-router'
import type { BreadcrumbItemType } from './breadcrumb.types'

declare module 'vue-router' {
  interface RouteMeta {
    isPublic?: boolean
    requiresAuth?: boolean
    guestOnly?: boolean
    requiredPermission?: string
    requiredAnyPermission?: string[]
    title?: string
    breadcrumbs?: BreadcrumbItemType[]
  }
}
