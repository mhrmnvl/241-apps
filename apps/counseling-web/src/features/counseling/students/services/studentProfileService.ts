import { studentProfileApi } from '../api/studentProfileApi'

export const studentProfileService = {
  getProfile: (studentId: string, semesterId?: string) =>
    studentProfileApi.getProfile(studentId, semesterId),
}
