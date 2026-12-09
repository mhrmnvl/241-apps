import type { components, operations } from '@mts241alikhlash/library-api'

export type BookCategory = components['schemas']['BookCategory']
export type CreateCategoryInput = components['schemas']['CreateCategoryInput']
export type UpdateCategoryInput = components['schemas']['UpdateCategoryInput']

export type BookTitle = components['schemas']['BookTitle']
export type CreateTitleInput = components['schemas']['CreateTitleInput']
export type UpdateTitleInput = components['schemas']['UpdateTitleInput']
export type TitleSortBy = components['schemas']['TitleSortBy']
export type SortOrder = components['schemas']['SortOrder']
export type ListTitlesQuery = NonNullable<
  operations['handle_list_titles']['parameters']['query']
>

export type BookCopy = components['schemas']['BookCopy']
export type CopyCondition = components['schemas']['CopyCondition']
export type CopyStatus = components['schemas']['CopyStatus']
export type AcquisitionSource = components['schemas']['AcquisitionSource']
export type CreateCopyInput = components['schemas']['CreateCopyInput']
export type UpdateCopyInput = components['schemas']['UpdateCopyInput']
