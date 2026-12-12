import { toIsoFromLocalInput, toLocalDateTimeInput } from '@/shared/format'
import { parseTagsCsv, type PostFormValues } from '../schemas/postSchema'
import type {
  CreatePostInput,
  PostAdminDetail,
  PostType,
  UpdatePostInput,
} from '../types'

export function emptyPostFormValues(): PostFormValues {
  return {
    title: '',
    summary: '',
    body: '',
    categoryId: '',
    tagsText: '',
    coverFileId: null,
    coverAltText: '',
    expiresAt: '',
    attachmentFileId: null,
    metaTitle: '',
    metaDescription: '',
  }
}

export function postDetailToFormValues(post: PostAdminDetail): PostFormValues {
  return {
    title: post.title,
    summary: post.summary,
    body: post.body,
    categoryId: post.category?.id ?? '',
    tagsText: post.tags.map((tag) => tag.name).join(', '),
    coverFileId: post.coverFileId ?? null,
    coverAltText: post.coverAltText ?? '',
    expiresAt: toLocalDateTimeInput(post.expiresAt),
    attachmentFileId: post.attachmentFileId ?? null,
    metaTitle: post.metaTitle ?? '',
    metaDescription: post.metaDescription ?? '',
  }
}

export function toCreatePostPayload(
  type: PostType,
  values: PostFormValues,
): CreatePostInput {
  const expiresIso = values.expiresAt
    ? toIsoFromLocalInput(values.expiresAt)
    : ''
  const tags = parseTagsCsv(values.tagsText)
  return {
    type,
    title: values.title.trim(),
    summary: values.summary.trim(),
    body: values.body,
    ...(values.categoryId ? { categoryId: values.categoryId } : {}),
    ...(values.coverFileId ? { coverFileId: values.coverFileId } : {}),
    ...(values.coverAltText.trim()
      ? { coverAltText: values.coverAltText.trim() }
      : {}),
    ...(tags.length > 0 ? { tags } : {}),
    ...(type === 'PENGUMUMAN' && expiresIso ? { expiresAt: expiresIso } : {}),
    ...(type === 'PENGUMUMAN' && values.attachmentFileId
      ? { attachmentFileId: values.attachmentFileId }
      : {}),
    ...(values.metaTitle.trim() ? { metaTitle: values.metaTitle.trim() } : {}),
    ...(values.metaDescription.trim()
      ? { metaDescription: values.metaDescription.trim() }
      : {}),
  }
}

export function toUpdatePostPayload(
  type: PostType,
  version: number,
  values: PostFormValues,
): UpdatePostInput {
  const expiresIso = values.expiresAt
    ? toIsoFromLocalInput(values.expiresAt)
    : ''
  return {
    version,
    title: values.title.trim(),
    summary: values.summary.trim(),
    body: values.body,
    categoryId: values.categoryId || null,
    coverFileId: values.coverFileId || null,
    coverAltText: values.coverAltText.trim() || null,
    tags: parseTagsCsv(values.tagsText),
    ...(type === 'PENGUMUMAN'
      ? {
          expiresAt: expiresIso || null,
          attachmentFileId: values.attachmentFileId || null,
        }
      : {}),
    metaTitle: values.metaTitle.trim() || null,
    metaDescription: values.metaDescription.trim() || null,
  }
}
