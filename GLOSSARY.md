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

## Identity & Account (`identity-service`)

- **Pengguna / Akun** — `User` (`users`) — single madrasah account identified by `identifier` (NIS/NIP/username) with Argon2id password hash (transparently upgraded from legacy bcrypt on login), active flag, and soft deletion.
- **Sesi Autentikasi** — `AuthSession` (`auth_sessions`) — sliding refresh-token session with absolute expiry cap, rotation grace windows (30s web reuse grace, 5m native exam recovery grace), and parent-child SSO session families (`parent_session_id`, `app_key`).
- **SSO PKCE** — `SsoAuthorizationCode` (`sso_authorization_codes`) — single-use S256 PKCE authorization code bridging the central 241 Akun session (`central_refresh_token`) to per-app child sessions (`refresh_token`) across all 12 launchable apps.
- **Aplikasi Ujian Native** — `NativeAuth` (`/auth/native/{login,refresh,logout}`) — cookie-less, device-bound (`native:{deviceId}`) tablet authentication restricted to exam roles (`STUDENT`, `TEACHER`).
- **Peran & Hak Akses** — `Role` (`roles`), `Permission` (`permissions`), `user_roles`, `role_permissions` — RBAC catalog synced deterministically from `catalog/permissions.json` (498 permissions across 13 app buckets) and `catalog/default_roles.json` (34 roles), with break-glass role isolation and deletion protection for system/structural roles.
- **Profil & Alamat** — `Profile` (`profiles`) & `Address` (`addresses`) — personal profile (NIK, gender, birth info, religion, blood type, S3 avatar file) and Kemendagri 4-level canonical region addresses (`regions`: `PROVINCE`, `REGENCY`, `DISTRICT`, `VILLAGE`).
- **Data Referensi** — `Religion` (`religions`), `BloodType` (`blood_types`), `Region` (`regions`) — reference master tables with profile-usage delete protection (`409`) and internal batch lookup endpoints.
- **Satuan Pendidikan** — `SchoolUnit` (`school_units`), `SchoolUnitType` (`school_unit_types`), `SchoolUnitSocialMedia` (`school_unit_social_medias`) — singleton madrasah identity, NSM/NPSN, primary address, formatted kop surat letterhead (`/school-units/letterhead`), public profile (`/school-units/profile`), and social links.
- **Log Audit** — `AuditLog` (`audit_logs`) — centralized immutable audit trail ingested by services (`POST /audit-logs`) and queried by administrators (`GET /audit-logs`, `GET /audit-logs/summary`).
- **Peluncur Aplikasi** — `apps/account-web` (`241 Akun`) — centralized SSO sign-in, self-service profile/password management, and 12-app Bento portal launcher.

## Student (`student-service`)

- **Santri** — `StudentDto` (`students`) — core student identity and admission biodata record (`nis`, `nisn`, `gradeId`, `familyStatus`, `previousSchool*`, `admittedAt`) linked 1:1 to a `userId` in `identity-service`, with `status` (`ACTIVE`, `TRANSFERRED`, `DROPPED`, `GRADUATED`).
- **Nomor Peserta Ujian** — `ParticipantNumberDto` (`student_participant_numbers`) — deterministic per-semester exam participant number formatted `241-{YY}{seq}-{gradeLevel:02}-{ordinal:03}` issued atomically per semester.
- **Orang Tua / Wali** — `ParentDto` (`parents`) & `StudentParentDto` (`student_parents`) — parent or guardian record identified by unique active `nik` (with `occupationId`, optional `educationId`, and `income` range) linked to students via `relation` (`FATHER`, `MOTHER`, `GUARDIAN`) and `isPrimary`.
- **Penempatan Rombel** — `EnrollmentDto` (`student_enrollments`) — student placement in a `classroomId` for a `semesterId` with `status` (`ACTIVE`, `PROMOTED`, `REPEATED`, `TRANSFERRED`, `DROPPED`, `GRADUATED`), enforcing classroom capacity and supporting transfer, drop, and semester rollover.
- **Kelulusan & Penahanan Kelulusan** — `StudentGraduationDto` (`student_graduations`) & `GraduationHoldDto` (`student_graduation_holds`) — graduation record (`graduationDate`, `certificateNo`, `note`) transitioning a student and active enrollments to `GRADUATED`, alongside per-year hold decisions with documented `reason`.
- **Kenaikan Kelas** — `PromotionRecommendationDto` & `PromotionResultDto` (`/student-promotions/*`) — cross-academic-year progression (`PROMOTE` to higher grade level or `REPEAT` at same grade level with `declineReason`), recommending target classrooms by section suffix and report-card averages.

## HR & Payroll (`hr-service`)

- **Jenis Kepegawaian** — `EmploymentTypeDto` (`employment_types`) — madrasah employment status classification (`PNS`, `PPPK`, `GTY`, `GTT`, `PTY`, `PTT`).
- **Kategori Jabatan** — `PositionCategoryDto` (`position_categories`) — organizational grouping for staff roles (`LEADERSHIP` / Pimpinan, `EDUCATOR` / Pendidik, `EDUCATION_STAFF` / Tenaga Kependidikan).
- **Jabatan** — `PositionDto` (`positions`) — madrasah structural or functional role belonging to a `PositionCategory` (e.g., Kepala Madrasah, Guru, Bendahara, Operator).
- **Pegawai** — `EmployeeDto` (`employees`) — madrasah staff record linked by `userId` to identity profiles, carrying optional unique `nip` (Nomor Induk Pegawai) and `nuptk` (Nomor Unik Pendidik dan Tenaga Kependidikan), `employmentType`, and assigned positions.
- **Penugasan Jabatan** — `EmployeePositionDto` (`employee_positions`) — assignment of a `Position` to an `Employee` with `hireDate` and at most one active `isPrimary` position per employee.
- **Impor Massal Pegawai** — `BulkImportEmployeesResponseDto` & `ResolveBulkImportConflictsDto` — two-phase `.xlsx` employee import (`POST /employees/bulk-import` read-only preview + conflict detection, followed by `POST /employees/bulk-import/resolve` for skip/update resolution).
- **Komponen Gaji** — `SalaryComponentDto` (`salary_components`) — payroll line-item master (`BASE`, `ALLOWANCE`, `ATTENDANCE_DRIVEN`, `DEDUCTION`) with optional `AttendanceDriver` (`PRESENT_DAYS`, `ABSENT_DAYS`, `LATE_COUNT`, `LATE_MINUTES`, `EARLY_LEAVE_COUNT`, `LEAVE_DAYS`, `OFFICIAL_DUTY_DAYS`).
- **Penetapan Gaji** — `SalaryAssignmentDto` (`salary_assignments`) — effective-dated (`effectiveFrom`–`effectiveTo`) per-employee compensation rule storing either fixed `amount` or attendance-driven `rate` in integer Rupiah (`BIGINT`).
- **Periode Penggajian** — `PayrollRunDto` (`payroll_runs`) — monthly payroll batch (`ORIGINAL` or `ADJUSTMENT` with `sequence`) moving strictly through `DRAFT`, `SUBMITTED`, and `APPROVED` (`HALF_UP_RUPIAH` rounding), enforcing maker-checker separation of duties (`createdBy != approvedBy`).
- **Slip Gaji** — `PayslipDetailDto` (`payslips`, `payslip_lines`) — per-employee monthly payroll snapshot freezing attendance metrics, line items, and integer Rupiah `gross`, `deductions`, and `net` totals, with self-service `/payroll/payslips/me` routes for approved runs.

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

## Inventory (`inventory-service`)

- **Aset** — `InventoryAssetDto` (`inventory_assets`) — parent school asset catalog record identified by unique active `assetNumber` (`AST-{CATEGORY}/{YYYY}/{SEQ:03}`), storing category, brand/model, purchase date, integer Rupiah `purchasePrice`, `usefulLifeMonths`, optional `fundingSourceId`, and soft-delete status.
- **Unit Aset** — `InventoryAssetUnitDto` (`inventory_asset_units`) — individual numbered physical item belonging to an `Aset` (`{assetNumber}-{n:02}`), carrying unique active `barcode`, integer Rupiah `currentBookValue`, `conditionId`, `statusId`, `locationId`, and optional `custodianId`.
- **Kategori** — `InventoryCategoryDto` (`inventory_categories`) — hierarchical asset classification (`parentId`) with unique `code` and annual depreciation rate stored as `depreciation_rate_bps` (`0..=10000`) and exposed as `depreciationRatePercent`.
- **Lokasi** — `InventoryLocationDto` (`inventory_locations`) — physical storage or placement site (`code`, `name`, optional `building`, `room`, `rack`) referenced by asset units.
- **Kondisi** — `InventoryConditionDto` (`inventory_conditions`) — physical usability state of a unit (e.g., `GOOD` / Baik, `MINOR_DAMAGE` / Rusak Ringan, `MAJOR_DAMAGE` / Rusak Berat) with informational `isUsable` flag.
- **Status Aset** — `InventoryStatusDto` & `InventoryStatusKey` (`inventory_statuses`) — lifecycle status governing loan eligibility (`allowTransactions`) and protected system workflow keys (`AVAILABLE`, `LOAN_PENDING`, `LOAN_APPROVED`, `LOANED`, `LOAN_RETURNED`, `LOAN_REJECTED`).
- **Sumber Dana** — `InventoryFundingSourceDto` (`inventory_funding_sources`) — procurement funding origin (`BOS`, `FOUNDATION`, `COMMITTEE`, `GRANT`, `GOVERNMENT`, or custom entries) linked optionally to parent assets.
- **Peminjaman Aset** — `InventoryLoanDto` & `InventoryLoanItemDto` (`inventory_loans`, `inventory_loan_items`) — asset borrowing request (`LN-YYYYMMDD-NNNN`) for one or more lendable physical units with `expectedReturnDate`, `purpose`, auto-approval when no workflow is active, and full-set return capturing `returnedConditionId` and `notes`.
- **Riwayat Sirkulasi** — `InventoryHistoryDto` & `InventoryTransactionTypeDto` (`inventory_histories`, `inventory_transaction_types`) — immutable unit circulation log (`TX-LOAN-OUT`, `TX-LOAN-IN`, `TX-LOAN-CANCEL`) capturing previous/new condition, status, location, custodian, actor, and timestamp.
- **Alur Persetujuan** — `ApprovalWorkflowDto` & `ApprovalStepDto` (`approval_workflows`, `approval_steps`) — configurable multi-step approval chain per `targetEntity` (at most one active workflow per target, e.g., `InventoryLoan`) defining sequential mandatory and optional `approverRoleCode` steps.
- **Antrean Persetujuan** — `PendingApprovalDto` & `ApprovalLogDto` (`approval_instances`, `approval_logs`) — active pending approval instance tracked by `currentStepSequence`, processed atomically (`APPROVE_STEP`, `APPROVE_FINAL`, `REJECT`) with separation-of-duties enforcement (`requester_id != approver_id` and no duplicate approver across steps).

## Presence (`presence-service`)

- **Perangkat Gerbang** — `DeviceDto` (`presence_devices`) — madrasah gate scanner terminal authenticated via SHA-256-hashed bearer token or `presence_device` `HttpOnly` cookie with token rotation and soft deletion.
- **Kartu Presensi** — `CredentialDto` (`presence_credentials`) — physical RFID/QR gate credential issued to one active `PresenceSubjectType` (`STUDENT` or `EMPLOYEE`) with atomic replacement (`REPLACED`), revocation (`REVOKED`), and print-batch retrieval (`GET /presence/credentials/print`).
- **Pemindaian Gerbang** — `ScanResultDto` (`presence_scans`) — append-only kiosk card scan event (`ACCEPTED`, `DUPLICATE`, `REJECTED_UNKNOWN`, `REJECTED_REVOKED`, `REJECTED_INACTIVE`, `REJECTED_STALE`) supporting idempotent `clientEventId` replay, 60-second duplicate suppression, and offline batch ingestion (`MAX_OFFLINE_WINDOW_HOURS = 8`).
- **Presensi Harian** — `DailyPresenceDto` (`daily_presences`) — single per-user per-date attendance record (`PRESENT`, `LATE`, `ABSENT`, `ON_LEAVE`, `OFFICIAL_DUTY`, `NOT_EXPECTED`) evaluated in `Asia/Jakarta` with separate `SCAN` / `MANUAL` provenance, `lateMinutes`, `earlyLeaveMinutes`, and internal lookup endpoints for `hr-service` and `assessment-service`.
- **Koreksi Presensi** — `PresenceCorrectionDto` (`presence_corrections`) — append-only audit trail recording manual field overrides (`checkInAt`, `checkOutAt`, `status`, `note`) with previous/new values (up to 500 chars), mandatory reason, and actor identity.
- **Pola Kerja** — `WorkPatternWithDaysDto` (`work_patterns`, `work_pattern_days`) — weekly schedule template (`weekday` `0..=6`, `isWorkingDay`, `startTime`, `endTime`, `graceMinutes`) with at most one active default pattern.
- **Penugasan Pola Kerja** — `WorkPatternAssignmentDto` (`work_pattern_assignments`) — effective-dated (`effectiveFrom`–`effectiveTo`) work pattern override per user that automatically closes preceding open assignments.
- **Hari Libur / Non-Hari Kerja** — `NonWorkingDayDto` (`non_working_days`) — madrasah non-working calendar date excluded from expected attendance, monthly working-day counts, and leave working-day expansion, supporting bulk import (`<= 400`).
- **Jenis & Pengajuan Cuti / Izin** — `LeaveTypeDto`, `LeaveRequestDto`, & `LeaveBalanceDto` (`leave_types`, `leave_requests`, `leave_days`, `leave_balances`) — configurable leave categories (`ON_LEAVE` or `OFFICIAL_DUTY`), approval workflow (`PENDING`, `APPROVED`, `REJECTED`, `WITHDRAWN`) with materialized `leave_days`, per-user annual quota overrides, and teacher-recorded student absences (`POST /presence/student-absences`).
- **Periode Presensi** — `AttendancePeriodDto` (`attendance_periods`) — monthly attendance lock (`OPEN` / `CLOSED`) rejecting closure when incomplete check-ins exist (`409 INCOMPLETE_RECORDS`) and blocking subsequent manual edits, leave approvals, and scans into closed months.

## Assessment (`assessment-service`)

- **Komponen Penilaian** — `AssessmentItemDto` (`assessment_items`) — teacher-defined grading item (`DAILY`, `MIDTERM`, `FINAL`, `ASSIGNMENT`, `PRACTICAL`) on a `teachingAssignmentId` with item `weight`, `maxScore`, optional `material`, `kktp`, `assessmentDate`, and internal manual override flag (`isFinalOverride`).
- **Bobot Penilaian** — `AssessmentWeightDto` (`assessment_weights`) — per-`teachingAssignmentId` category weight percentages summing to `100` across assessment types.
- **Nilai Santri** — `StudentScoreDto` (`student_scores`) — student score per `(enrollmentId, assessmentItemId)` carrying original `score` and optional remedial/adjusted `adjustedScore` (`COALESCE(adjusted_score, score)` is effective score), plus homeroom correction audit fields.
- **Pengajuan Nilai** — `ScoreSubmissionResultDto` (`score_submissions`) — immutable per-subject snapshot of student scores, item metadata, and weights submitted by the subject teacher and consumed downstream by legger, final-score read views, and report-card generation.
- **Nilai Ujian & Penyesuaian** — `ExamScoreDto` (`exam_scores`) & `PUT /exam-scores/adjustments` — CBT exam results pushed internally from `exam-service` (`POST /exam-scores`), automatically synced into `assessment_items`/`student_scores` while preserving any manual `adjustedScore` on re-sync.
- **Presensi Pelajaran** — `AttendanceDto` (`attendances`) — per-enrollment, per-date, optional `scheduleId` lesson attendance (`PRESENT`, `ABSENT`, `LATE`, `EXCUSED`, `SICK`) with monthly recaps, trends, and daily presence suggestions from `presence-service`.
- **Nilai Ekstrakurikuler** — `ExtracurricularScoreDto` (`extracurricular_scores`) — semester extracurricular grade (`A`, `B`, `C`, `D`) and description per `(extracurricularId, enrollmentId)` managed by club coaches and reconciled live onto report cards.
- **Kokurikuler** — `CocurricularDetailDto` (`cocurricular_activities`, `cocurricular_scores`, `cocurricular_teachers`) — classroom cocurricular activities aligned to the 13 standard Panca Cinta (5) and DPL (8) dimensions with student attainment levels (`SB`, `B`, `C`, `K`).
- **Data Wali Kelas** — `HomeroomDataDto` (`homeroom_records`) — homeroom teacher entries per enrollment covering conduct grades (`worshipConduct`, `moralConduct`, `diligence`, `discipline`, `neatness`, `cleanliness`), absence overrides, homeroom/cocurricular notes, and even-semester promotion decisions (`PROMOTED`, `RETAINED`).
- **Legger & Nilai Akhir** — `LeggerDto`, `ClassFinalScoresDto`, & `SubjectFinalScorePrintDto` — print-ready classroom ledger and per-subject final-score aggregations computing weighted scores, KKM predicates (`A`–`D`), competency narratives, and dense classroom rankings.
- **Rapor & Format Rapor** — `ReportCardDto` (`report_cards`, `report_card_subjects`), `RaporFormatSettingsDto` (`rapor_format_settings`), & `RaporPrintDataDto` — semester report cards supporting draft generation, immutable `raporSnapshot` freezing on publish with post-commit audit logs, internal average lookups (`POST /report-cards/averages`), and print-ready JSON parts (`sampul`, `identitas`, `nilai`, `rapor`, `rekap`).
- **Jembatan RDM** — `RdmSettingsDto` (`rdm_settings`) & `/assessment-items/rdm/*` — pure-Rust Kemenag RDM `.xlsx` integration exporting `SUM`/`SAS` workbooks, patching official Kemenag templates in place (`POST /assessment-items/rdm/fill`), and previewing/importing scores under a 30 MiB decompression budget.

## Finance (`finance-service`)

- **Bagan Akun / COA** — `AccountDto` (`accounts`) — ISAK 35 chart of accounts (`ASSET`, `LIABILITY`, `NET_ASSET`, `REVENUE`, `EXPENSE`) with `normalBalance` (`DEBIT`/`CREDIT`), optional `restriction`, posting flag, and auto-allocated `11xx` cash accounts under header `1100`.
- **Akun Kas & Bank** — `CashAccountDto` (`cash_accounts`) — madrasah cash drawer (`CASH`, default `KAS_TUNAI`) or bank account (`BANK`) bound 1:1 to a posting `11xx` COA account with live ledger balance.
- **Pos Dana** — `FundDto` (`funds`) — fund accounting bucket classified by ISAK 35 `restriction` (`UNRESTRICTED`, `RESTRICTED`) and `kind` (`OPERATIONAL` or system `SAVINGS` / `TABUNGAN`) plus scoped inflow/outflow categories (`TransactionCategoryDto` / `transaction_categories`).
- **Periode Akuntansi** — `FiscalPeriodDto` (`fiscal_periods`) — monthly accounting period (`OPEN`/`CLOSED`) preventing backdated journal posting or reversal when closed, with audited reopening (`reopenReason`).
- **Jurnal Umum & Buku Besar** — `JournalEntryDto` (`journal_entries`, `journal_lines`) — immutable double-entry ledger entries (`JU`, `KM`, `KK`, `KT`, `INV`, `KWT`, `TAB`) supporting manual adjustments, opening balances, and linked `REVERSAL` entries preserving `sum(cash_accounts) == sum(funds)`.
- **Transaksi Kas** — `CashTransactionDto` (`cash_transactions`) — operational cash inflow (`KM`, posted immediately) or outflow (`KK`, `DRAFT` -> `PENDING_APPROVAL` -> `APPROVED`/`REJECTED`/`VOIDED`) with RAPBM over-budget checks and S3 proof attachments (`finance_proof_files`).
- **Mutasi Kas & Pemindahbukuan Dana** — `CashTransferDto` (`cash_transfers`) & `FundTransferDto` (`fund_transfers`) — transfers between cash/bank accounts within a fund or between operational funds within a cash account (with automatic `3101`/`3201` net-asset reclassification across restrictions).
- **Konfigurasi Biaya & Keringanan** — `FeeTypeDto` (`fee_types`), `FeePackageDto` (`fee_packages`), & `StudentFeeConcessionDto` (`student_fee_concessions`) — student/PPDB billing catalog (`MONTHLY`, `SEMESTER`, `ONE_TIME`) and effective-dated percentage or fixed-Rupiah fee discounts (`HALF_UP_RUPIAH`).
- **Tagihan Santri / Pendaftar** — `StudentBillDto` (`student_bills`, `student_bill_items`, `student_bill_adjustments`) — issued receivable (`INV`) for `STUDENT` or `APPLICANT` supporting bulk monthly SPP generation, waivers (`WAIVER` -> `4901`), write-offs (`WRITEOFF` -> `5107`), and voiding.
- **Pembayaran & Kwitansi** — `StudentPaymentDto` & `PaymentReceiptDto` (`student_payments`, `student_payment_allocations`) — allocated bill payment receipt (`KWT`, `CASH` or `TRANSFER`) preventing overpayment under row locks.
- **Konfirmasi Transfer** — `TransferConfirmationDto` (`transfer_confirmations`, `transfer_confirmation_items`) — student self-service bank transfer submission (`TRF`) with proof upload reviewed (`PENDING` -> `APPROVED`/`REJECTED`) by finance staff to post a payment.
- **Setoran Kasir** — `CashierDepositDto` (`cashier_deposits`, `cashier_deposit_items`) — multi-source cash handover batch (`STR`, `DRAFT` -> `SUBMITTED` -> `RECEIVED`/`REJECTED`) reconciling unremitted cash receipts across bill payments, savings deposits, and cash inflows.
- **Tabungan Santri** — `StudentSavingsAccountDto` & `StudentSavingsTransactionDto` (`student_savings_accounts`, `student_savings_transactions`) — restricted student savings subledger (`TAB`, `2101` liability under `TABUNGAN` fund) supporting deposits, opening balances, withdrawals, and running-balance-safe voids.
- **RAPBM / Anggaran** — `BudgetPlanDto` & `BudgetRealizationDto` (`budget_plans`, `budget_lines`) — versioned per-academic-year madrasah budget plan (`DRAFT` -> `APPROVED` -> `SUPERSEDED`) with reversal-aware cash-basis realization tracking and `.xlsx` export.
- **Laporan Keuangan ISAK 35** — `ActivityReportResponseDto`, `BalanceSheetReportResponseDto`, `CashFlowReportResponseDto`, & `ReportType` — 11 financial statements and operational reports (`cashbook`, `fund-cashbook`, `general-ledger`, `trial-balance`, `activity`, `balance-sheet`, `cash-flow`, `arrears`, `student-bills`, `savings-recap`, `savings-card`) with 9 `.xlsx` workbook exports.

## Admission (`admission-service`)

- **Gelombang Pendaftaran** — `WaveDto` (`admission_waves`) — scheduled PPDB intake window (`code`, `academicYearId`, `startDate`–`endDate`, `quota`, integer Rupiah `registrationFee`, `lastRegistrationSeq`) governing registration numbering (`{code}-{seq:04}`) and seat capacity.
- **Pendaftaran Santri Baru** — `ApplicationDetailDto` & `AdmissionStatus` (`admission_applications`) — applicant intake dossier (`NEW` or `TRANSFER`) moving through `DRAFT`, `SUBMITTED`, `REVISION_NEEDED`, `VERIFIED`, `ACCEPTED`, `ENROLLING`, `REJECTED`, and `ENROLLED`.
- **Orang Tua & Wali Pendaftar** — `ApplicationParentDto` & `ParentRelation` (`admission_application_parents`) — `FATHER`, `MOTHER`, and `GUARDIAN` rows linked to an application with settled `isPrimary` guardian selection and shared or independent 4-level Kemendagri addresses.
- **Jenis & Berkas Pendaftaran** — `DocumentTypeDto` & `AdmissionDocumentDto` (`admission_document_types`, `admission_documents`) — configurable upload slots (`REQUIRED`, `LATER`, `OPTIONAL`) with `PENDING`, `APPROVED`, and `REJECTED` verification states.
- **Pembayaran Pendaftaran** — `AdmissionPaymentDto` & `AdmissionPaymentStatus` (`admission_payments`) — per-application registration fee record (`UNPAID`, `PENDING`, `VERIFIED`, `REJECTED`) verified under wave row locks with automatic rollover of unverified applications when a wave fills.
- **Antrean Verifikasi Berkas & Keputusan** — `DocumentReviewQueueRowDto`, `DecisionQueueRowDto` — staff verification queue (`waiting`, `revision`, `done`) with auto-verification readiness (`verify_when_ready`) and acceptance/rejection workflow supporting `cancel-acceptance` and `cancel-rejection`.
- **Penomoran NIS & Daftar Ulang** — `NisPreviewResponseDto` & `EnrollmentProcessResponseDto` (`admission_nis_locks`) — per-academic-year sequential NIS composition (`{YY}{YY}{gradeLevel:02}{seq:03}`) serialized via `pg_advisory_xact_lock`, two-pass `student-service` sync, and `ENROLLING` handover guard.
- **Berkas Susulan** — `LateDocumentQueueRowDto` — post-submission tracking of `LATER` documents (`MISSING`, `PENDING`, `REJECTED`, `APPROVED`) with `Asia/Jakarta` `limitDate`/`overdueAfter` deadlines derived from the academic year's first semester.
- **Halaman Publik & Unduhan PPDB** — `LandingSectionKey` (`admission_landing_sections`, `admission_landing_images`) & `DownloadAdminDto` (`admission_downloads`) — draft/publish landing CMS (7 strictly validated section schemas with 24-hour unused image GC) and active PDF brochure downloads.
