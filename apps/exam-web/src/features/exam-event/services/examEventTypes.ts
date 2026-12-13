export type Outcome<T> =
  { success: true; data: T } | { success: false; error: string }
