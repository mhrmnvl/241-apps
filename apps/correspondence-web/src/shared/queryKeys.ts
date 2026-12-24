export const queryKeys = {
  categories: ['correspondence', 'categories'] as const,
  categoriesOutgoing: ['correspondence', 'categories', 'outgoing'] as const,
  dashboard: ['correspondence', 'dashboard'] as const,
  incomingLetter: <A>(letterId: A) =>
    ['correspondence', 'incoming-letter', letterId] as const,
  incomingLetters: ['correspondence', 'incoming-letters'] as const,
  lookupContext: ['correspondence', 'lookup-context'] as const,
  lookupsContext: ['correspondence', 'lookups', 'context'] as const,
  myDispositions: ['correspondence', 'my-dispositions'] as const,
  outgoingLetter: <A>(id: A) =>
    ['correspondence', 'outgoing-letter', id] as const,
  outgoingLetters: ['correspondence', 'outgoing-letters'] as const,
  settings: ['correspondence', 'settings'] as const,
  signers: ['correspondence', 'signers'] as const,
  templates: ['correspondence', 'templates'] as const,
  templatesOutgoing: ['correspondence', 'templates', 'outgoing'] as const,
}
