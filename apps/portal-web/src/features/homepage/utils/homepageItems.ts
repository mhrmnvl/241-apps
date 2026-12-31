import type { HomepageSection } from '../types'

export function hasHomepageItems(sections: HomepageSection[] = []): boolean {
  return sections.some(({ items }) => items.length > 0)
}
