import type { SchoolProfileAbout } from '../types'

export function visionContent(about?: SchoolProfileAbout) {
  const vision = about?.vision?.trim()
  return [
    { label: 'Visi', lines: vision ? [vision] : [] },
    {
      label: 'Misi',
      lines: about?.missions?.map((line) => line.trim()).filter(Boolean) ?? [],
    },
  ].filter(({ lines }) => lines.length > 0)
}
