import { portalClient, unwrap } from '@/shared/api/clients'
import type {
  CreateNavItemInput,
  CreatePageInput,
  NavItem,
  PageVersionInput,
  PortalPage,
  PublicNavItem,
  PublicPage,
  UpdateNavItemInput,
  UpdatePageInput,
} from '../types'

export const pageApi = {
  list(): Promise<PortalPage[]> {
    return unwrap(portalClient.GET('/portal/pages'))
  },

  get(id: string): Promise<PortalPage> {
    return unwrap(
      portalClient.GET('/portal/pages/{id}', { params: { path: { id } } }),
    )
  },

  create(body: CreatePageInput): Promise<PortalPage> {
    return unwrap(portalClient.POST('/portal/pages', { body }))
  },

  update(id: string, body: UpdatePageInput): Promise<PortalPage> {
    return unwrap(
      portalClient.PATCH('/portal/pages/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  publish(id: string, body: PageVersionInput): Promise<PortalPage> {
    return unwrap(
      portalClient.POST('/portal/pages/{id}/publish', {
        params: { path: { id } },
        body,
      }),
    )
  },

  unpublish(id: string, body: PageVersionInput): Promise<PortalPage> {
    return unwrap(
      portalClient.POST('/portal/pages/{id}/unpublish', {
        params: { path: { id } },
        body,
      }),
    )
  },

  async remove(id: string): Promise<void> {
    await unwrap(
      portalClient.DELETE('/portal/pages/{id}', { params: { path: { id } } }),
    )
  },

  getPublic(slug: string): Promise<PublicPage> {
    return unwrap(
      portalClient.GET('/portal/public/pages/{slug}', {
        params: { path: { slug } },
      }),
    )
  },

  listNavigation(): Promise<NavItem[]> {
    return unwrap(portalClient.GET('/portal/navigation'))
  },

  listPublicNavigation(): Promise<PublicNavItem[]> {
    return unwrap(portalClient.GET('/portal/public/navigation'))
  },

  createNavItem(body: CreateNavItemInput): Promise<NavItem> {
    return unwrap(portalClient.POST('/portal/navigation', { body }))
  },

  updateNavItem(id: string, body: UpdateNavItemInput): Promise<NavItem> {
    return unwrap(
      portalClient.PATCH('/portal/navigation/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  async reorderNavItems(itemIds: string[]): Promise<void> {
    await unwrap(
      portalClient.PATCH('/portal/navigation/order', { body: { itemIds } }),
    )
  },

  async removeNavItem(id: string): Promise<void> {
    await unwrap(
      portalClient.DELETE('/portal/navigation/{id}', {
        params: { path: { id } },
      }),
    )
  },
}
