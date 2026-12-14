export const EVERY_CLASSROOM = '__all__'
export const EVERY_GRADE = '__all__'
export const EVERY_SUBJECT = '__all__'
export const EVERY_TYPE = '__all__'

export function isEveryClassroom(value: string | null | undefined): boolean {
  return !value || value === EVERY_CLASSROOM
}
