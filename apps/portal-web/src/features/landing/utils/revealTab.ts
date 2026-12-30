export function revealTab(event: Event) {
  if (!(event.target instanceof Element)) return
  event.target
    .closest('.marker-tab')
    ?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
}
