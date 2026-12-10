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
