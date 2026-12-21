<script setup lang="ts">
import { ClassroomScopeFilters } from '@/features/lookup/classroom'
import { useHomeroomSharedScope } from '../composables/useHomeroomSharedScope'

const scope = useHomeroomSharedScope()
</script>

<template>
  <ClassroomScopeFilters
    v-model:semester-id="scope.selectedSemesterId.value"
    v-model:grade-id="scope.selectedGradeId.value"
    v-model:classroom-id="scope.selectedClassroomId.value"
    :semesters="scope.semesters.value"
    :grade-options="scope.gradeOptions.value"
    :classrooms="scope.classroomOptions.value"
    without-all
  />
</template>
