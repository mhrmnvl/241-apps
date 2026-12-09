# Glossary

Indonesian domain terms for MTs Persis 241 Al-Ikhlash Rust services, the English identifier in code/APIs, and meaning.

## Library (`library-service`)

- **Kategori Buku** — `BookCategory` (`book_categories`) — Dewey Decimal Classification (DDC) or madrasah book classification group.
- **Judul Buku** — `BookTitle` (`book_titles`) — bibliographic title record (title, author, publisher, year, optional ISBN, DDC code, shelf location).
- **Eksemplar** — `BookCopy` (`book_copies`) — one physical copy of a title, identified by unique `copyCode` (barcode/inventory number), with `condition` (`GOOD`, `DAMAGED`, `LOST`) and `status` (`AVAILABLE`, `BORROWED`, `MAINTENANCE`, `RETIRED`).
- **Sumber Perolehan** — `AcquisitionSource` — how a copy was acquired (`BOS`, `GRANT`, `PURCHASE`, `OTHER`).
- **Aturan Perpustakaan** — `LibraryPolicy` (`library_policies`) — borrowing limits, duration, renewal caps, and daily fine in integer Rupiah per `BorrowerType` (`STUDENT` or `EMPLOYEE`).
- **Peminjaman** — `BookLoan` (`book_loans`) — circulation record for one physical copy lent to a `borrowerUserId` (`ACTIVE`, `RETURNED`, `LOST`). Overdue is derived from `status == ACTIVE && dueDate < todayJakarta`.
- **Denda** — `LoanFine` (`loan_fines`) — monetary fine in integer Rupiah for `OVERDUE`, `DAMAGED_BOOK`, or `LOST_BOOK`, with status `UNPAID`, `PAID`, or `WAIVED`.
- **Bebas Pustaka** — `ClearanceStatus` (`CLEAR` / `BLOCKED`) — confirmation that a borrower has zero active loans and zero unpaid fines.
- **Pustakawan** — `LIBRARIAN` — staff role managing library catalog, circulation, fines, policies, and clearance.

## Counseling (`counseling-service`)

- **Kode Etik Santri** — `EthicsRule` (`ethics_rules`) — madrasah code of conduct clause with `severity` (`LIGHT`, `MODERATE`, `SEVERE`), optional integer `points`, and `defaultSanction`.
- **Pelanggaran & Kesiangan** — `StudentIncident` (`student_incidents`) — recorded `VIOLATION` or morning `TARDINESS` entry (`OPEN`, `FOLLOW_UP`, `RESOLVED`) with optional evidence files (`IncidentEvidence` / `incident_evidences`).
- **Kasus Konseling** — `CounselingCase` (`counseling_cases`) — student guidance case (`BK-YYYY-NNNN`) with `category`, `source`, non-sensitive `summary`, and `status` (`OPEN`, `IN_PROGRESS`, `MONITORING`, `RESOLVED`, `CLOSED`).
- **Sesi Konseling** — `CounselingSession` (`counseling_sessions`) — confidential BK session record (`confidentialNotes`, `assessment`, `actionPlan`) gated strictly by `counseling-sessions.read-sensitive` and `counseling-sessions.manage`.
- **Surat Internal** — `CounselingLetter` (`counseling_letters`) — internal BK/Kesantrian correspondence (`PARENT_SUMMONS` / PO, `WARNING_LETTER` / SP 1–3, `STATEMENT_LETTER` / PS, `DISPENSATION` / SDIS, `ATTENDANCE_NOTICE` / SPEM) with calendar-year numbering, snapshots, multi-subject dispensations (`counseling_letter_subjects`), and wet-ink scan archiving (`SIGNED_ARCHIVED`).
- **Penandatangan & Kop Surat** — `LetterSigner` (`counseling_signers`) & `LetterSettings` (`counseling_letter_settings`) — authorized signatory (`PRINCIPAL`, `STUDENT_AFFAIRS`, `COUNSELOR`, `OTHER`) and madrasah letterhead/numbering settings.
- **Izin Keluar-Masuk** — `StudentGatePass` (`student_gate_passes`) — daily student gate pass (`IZ-YYYY-NNNN`) for temporary exit (`EXIT_RETURN`) or early leave (`EXIT_EARLY`) with status `OUT`, `RETURNED`, `COMPLETED`, or `CANCELLED`.
- **Kegiatan Kesantrian** — `StudentActivity` (`student_activities`) — student-affairs activity archive (`LDKS`, `MABIT`, `MATSAMA`, `TAHFIDZ`, `COMPETITION`, `SOCIAL`, `OTHER`) with categorized documents (`ActivityDocument` / `activity_documents`) and linked dispensation letters.
- **Profil Pembinaan Santri** — `StudentGuidanceProfile` — 360° student guidance overview aggregating incidents, points, active `WARNING_LETTER` level in the active academic year, warning history, letters (including multi-student dispensations), gate passes, and non-sensitive case summaries (`sessionCount` only).
- **Guru BK & Kesantrian** — `COUNSELOR`, `STUDENT_AFFAIRS_STAFF`, `VICE_PRINCIPAL_STUDENT_AFFAIRS` — madrasah guidance and student-affairs roles managing counseling, discipline, internal letters, gate passes, and activities.

## Correspondence (`correspondence-service`)

- **Kop Surat** — `CorrespondenceSetting` (`correspondence_settings`) — singleton (`key = 'default'`) madrasah letterhead configuration, institution code, Arabic header/closing motto, default numbering pattern, and image asset slots (`logo`, `stamp`, `basmalah`).
- **Penandatangan** — `CorrespondenceSigner` (`correspondence_signers`) — authorized correspondence signatory (`name`, `title`, optional `nip`, digital signature image) with at most one active default signer.
- **Kategori Surat** — `LetterCategory` (`letter_categories`) & `letter_sequence_counters` — letter classification with unique active `code` (e.g., `SKep`, `SPem`, `SUnd`), `defaultLayout` (`FORMAL_LETTER` or `DECREE`), optional numbering pattern override, and per-year sequence counter.
- **Template Surat** — `LetterTemplate` (`letter_templates`) — reusable correspondence blueprint tied to a category, specifying `layoutType`, `entitySource` (`NONE`, `STUDENT`, `EMPLOYEE`, `EMPLOYEES_MULTI`), sanitized HTML body, optional `decreeSections`, and optional appendix.
- **Surat Keluar** — `OutgoingLetter` (`outgoing_letters`) — official outgoing correspondence (`COMPOSED`, `EXTERNAL_UPLOAD`, `RESERVED_ONLY`) moving through `DRAFT`, `RESERVED`, `ISSUED`, and `VOID`, freezing immutable `letterheadSnapshot` and `signerSnapshot` at issuance and supporting signed archive scans.
- **Surat Keputusan / SK** — `LetterLayoutType::Decree` & `DecreeSections` — formal decision letter layout structured into `headerTitle`, `aboutTitle`, `considering` (Menimbang), `recalling` (Mengingat), `noticing` (Memperhatikan), `decisions` (Memutuskan), and `copies` (Tembusan).
- **Reservasi Nomor** — `OutgoingLetterStatus::Reserved` (`POST /correspondence/outgoing-letters/reserve`) — pre-allocated official letter sequence and formatted `letterNumber` without issuing the final document yet.
- **Surat Masuk** — `IncomingLetter` (`incoming_letters`) — logged external correspondence with sender, origin letter number, `urgency` (`NORMAL`, `IMPORTANT`, `URGENT`), summary, and optional scanned PDF/image file.
- **Agenda Masuk** — `incoming_agenda_counters` (`agendaYear`, `agendaNumber`) — sequential per-year incoming mail registry number allocated atomically in PostgreSQL.
- **Disposisi** — `DispositionDto` / `MyDisposition` (`letter_dispositions`) — staff follow-up assignment on an incoming letter (`PENDING`, `IN_PROGRESS`, `DONE`) with assignee snapshot, instruction, due date, completion note, and self-service `/correspondence/me/dispositions` routes.

## Academic (`academic-service`)

- **Pengaturan Akademik** — `AcademicSettingDto` (`academic_settings`) — singleton (`singleton = true`) madrasah academic configuration with `defaultPassingScore`, `weeklyHolidays`, `schoolName`, and `schoolAddress`.
- **Tahun Ajaran** — `AcademicYearDto` (`academic_years`) — school year record (`name` in `YYYY/YYYY`, `startYear`, `isActive`) where at most one academic year is active at a time.
- **Semester** — `SemesterDto` (`semesters`) & `SemesterTypeDto` (`semester_types`) — term (`Ganjil` / `Genap`, `startDate`, `endDate`) within an academic year where at most one semester is active, supporting atomic rollover via `POST /semester-rollovers`.
- **Tingkat** — `GradeDto` (`grades`) & `GradeAcademicYearDto` (`grade_academic_years`) — grade level (e.g., VII, VIII, IX) mapped to an active curriculum per academic year.
- **Kelas** — `ClassroomDto` (`classrooms`) — homeroom class section (`code`, `name`, `capacity`) tied to a grade and academic year, supporting copy-across-year and rich context lookups.
- **Wali Kelas** — `ClassroomContextSupervisorDto` (`classroom_supervisors`) — homeroom teacher assignment linking an employee to a classroom for a semester.
- **Pengurus Kelas** — `ClassroomContextStructureDto` (`classroom_structures`) — student classroom leadership roles (e.g., ketua kelas, sekretaris, bendahara) per classroom and semester.
- **Kurikulum** — `CurriculumDto` (`curricula`), `CurriculumSubjectDto` (`curriculum_subjects`), & `grade_academic_years` — curriculum per academic year linked to grades via `grade_academic_years`, with curriculum-subject entries storing `passingScore` (`KKM`) and `hoursPerWeek`.
- **Mata Pelajaran** — `SubjectDto` (`subjects`) — subject catalog entry (`code`, `name`) referenced by curricula, layouts (`parentLabel` on `grade_subject_layouts`), and teaching assignments.
- **Tata Letak Mapel** — `SubjectLayoutEntryDto` (`grade_subject_layouts`) — ordered subject display and grouping layout per grade for report cards and public summaries.
- **Penugasan Mengajar** — `TeachingAssignmentDto` (`teaching_assignments`) — assignment of a teacher (`employeeId`) to teach a subject in a classroom for a semester, tracking teaching load and self-service `/teaching-assignments/me`.
- **Slot Waktu & Jadwal** — `TimeSlotDto` (`time_slots`), `TimeSlotTypeDto` (`time_slot_types`), & `ScheduleDto` (`schedules`) — daily lesson periods (`MONDAY`–`SATURDAY`) and classroom timetable entries with conflict detection and batch upsert.
- **Kalender Akademik** — `AcademicCalendarDto` (`academic_calendars`) & `CalendarTypeDto` (`academic_calendar_types`) — scheduled academic events, holidays, and exam windows per semester with bulk deletion.
- **Ekstrakurikuler** — `ExtracurricularDto` (`extracurriculars`) & `ExtracurricularRosterDto` (`extracurricular_members`) — co-curricular activities with weekly schedules, coaches, and semester member rosters.
- **Prestasi Santri** — `AchievementDto` (`student_achievements`) — recorded student academic and non-academic achievements categorized by competition field and level.
- **Daftar Referensi** — `SimpleListItemDto` (`SimpleListKind`, 17 reference tables) — standardized lookup lists (`occupations`, `educations`, `income-ranges`, `financing-sources`, `disability-types`, `special-needs`, `student-residences`, `parent-residences`, `transportations`, `travel-distances`, `travel-times`, `parent-life-statuses`, `domiciles`, `scholarship-categories`, `scholarship-provider-types`, `competition-fields`, `competition-levels`) exposing CRUD and internal summary/batch endpoints.
