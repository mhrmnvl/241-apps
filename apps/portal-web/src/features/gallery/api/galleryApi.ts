import { portalClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  AddAlbumPhotoInput,
  AlbumListQuery,
  AlbumSummary,
  AlbumVersionInput,
  CreateAlbumInput,
  GalleryAlbum,
  GalleryAlbumDetail,
  GalleryAlbumListItem,
  GalleryPhotoAdmin,
  PublicAlbumDetail,
  PublicAlbumListQuery,
  PublishAlbumInput,
  UpdateAlbumInput,
  UpdateAlbumPhotoInput,
} from '../types'

export const galleryApi = {
  list(query: AlbumListQuery) {
    return unwrapPage<GalleryAlbumListItem>(
      portalClient.GET('/portal/albums', {
        params: {
          query: {
            page: query.page,
            limit: query.limit,
            search: query.search || undefined,
          },
        },
      }),
    )
  },

  get(id: string): Promise<GalleryAlbumDetail> {
    return unwrap(
      portalClient.GET('/portal/albums/{id}', { params: { path: { id } } }),
    )
  },

  create(body: CreateAlbumInput): Promise<GalleryAlbum> {
    return unwrap(portalClient.POST('/portal/albums', { body }))
  },

  update(id: string, body: UpdateAlbumInput): Promise<GalleryAlbum> {
    return unwrap(
      portalClient.PATCH('/portal/albums/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  addPhoto(id: string, body: AddAlbumPhotoInput): Promise<GalleryPhotoAdmin> {
    return unwrap(
      portalClient.POST('/portal/albums/{id}/photos', {
        params: { path: { id } },
        body,
      }),
    )
  },

  updatePhoto(
    id: string,
    photoId: string,
    body: UpdateAlbumPhotoInput,
  ): Promise<GalleryPhotoAdmin> {
    return unwrap(
      portalClient.PATCH('/portal/albums/{id}/photos/{photoId}', {
        params: { path: { id, photoId } },
        body,
      }),
    )
  },

  async reorderPhotos(id: string, photoIds: string[]): Promise<void> {
    await unwrap(
      portalClient.PATCH('/portal/albums/{id}/photos/order', {
        params: { path: { id } },
        body: { photoIds },
      }),
    )
  },

  async removePhoto(id: string, photoId: string): Promise<void> {
    await unwrap(
      portalClient.DELETE('/portal/albums/{id}/photos/{photoId}', {
        params: { path: { id, photoId } },
      }),
    )
  },

  publish(id: string, body: PublishAlbumInput): Promise<GalleryAlbum> {
    return unwrap(
      portalClient.POST('/portal/albums/{id}/publish', {
        params: { path: { id } },
        body,
      }),
    )
  },

  unpublish(id: string, body: AlbumVersionInput): Promise<GalleryAlbum> {
    return unwrap(
      portalClient.POST('/portal/albums/{id}/unpublish', {
        params: { path: { id } },
        body,
      }),
    )
  },

  async remove(id: string): Promise<void> {
    await unwrap(
      portalClient.DELETE('/portal/albums/{id}', { params: { path: { id } } }),
    )
  },

  listPublic(query: PublicAlbumListQuery) {
    return unwrapPage<AlbumSummary>(
      portalClient.GET('/portal/public/albums', {
        params: { query: { page: query.page, limit: query.limit } },
      }),
    )
  },

  getPublicBySlug(
    slug: string,
    page = 1,
    limit?: number,
  ): Promise<PublicAlbumDetail> {
    return unwrap(
      portalClient.GET('/portal/public/albums/{slug}', {
        params: { path: { slug }, query: { page, limit } },
      }),
    )
  },
}
