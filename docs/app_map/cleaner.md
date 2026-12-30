# 🧹 Module 01: SafeCleanC Domain Map (`docs/app_map/cleaner.md`)

상위 허브: [APP_MAP.md](../../APP_MAP.md) · 연관 맵: [shell_launcher.md](shell_launcher.md) | [ai_doctor.md](ai_doctor.md)

## 1. Rust 백엔드 (`app/src-tauri/src/{scanner,analyzer,cleaner,commands}/`)
| 파일 | 주요 인터페이스 | 역할 |
| :--- | :--- | :--- |
| [scanner/mod.rs](../../app/src-tauri/src/scanner/mod.rs) | `models`, `walker` | 스캐너 모듈 집계 |
| [scanner/models.rs](../../app/src-tauri/src/scanner/models.rs) | `SafetyTier`, `CleanMode`, `PcContext`, `CleanItem`, `DirNode`, `ScanResult`, `DryRunReport`, `QuarantineEntry`, `RelocateTarget`, `SnapshotDiff`, `AuditEntry` | 클리너 Rust ↔ TS `camelCase` DTO |
| [scanner/walker.rs](../../app/src-tauri/src/scanner/walker.rs) | `measure_path`, `collect_large_directories`, `is_reparse_point` | `rayon` 병렬 디스크 스캔, Reparse Point 무한루프 차단, 취소 지원 |
| [analyzer/mod.rs](../../app/src-tauri/src/analyzer/mod.rs) | `classifier`, `context`, `rules` | 분석기 모듈 집계 |
| [analyzer/context.rs](../../app/src-tauri/src/analyzer/context.rs) | `discover_pc_context`, `detect_default_workspace_roots`, `parse_pyvenv_home`, `parse_rustup_default_toolchain` | 작업폴더·Python/Rust/Android/Node 의존성 자동 역추적 |
| [analyzer/rules.rs](../../app/src-tauri/src/analyzer/rules.rs) | `evaluate_builtin_rules` | C: 드라이브 주요 캐시·고아 파일·보호 항목 규칙 평가 |
| [analyzer/classifier.rs](../../app/src-tauri/src/analyzer/classifier.rs) | `classify_all` | 규칙 + 미등록 300MB+ 대용량 폴더 결합 및 등급 정렬 |
| [cleaner/mod.rs](../../app/src-tauri/src/cleaner/mod.rs) | `executor`, `guard`, `quarantine`, `relocate` | 클리너 실행 모듈 집계 |
| [cleaner/guard.rs](../../app/src-tauri/src/cleaner/guard.rs) | `is_hardcoded_protected`, `validate_path_policy`, `validate_action_target` | OS·개인폴더·프로필·Reparse Point·보호 경로 삭제 원천 차단 |
| [cleaner/quarantine.rs](../../app/src-tauri/src/cleaner/quarantine.rs) | `default_quarantine_root`, `move_to_quarantine_in_root`, `list_quarantine_in_root`, `restore_from_quarantine_in_root`, `purge_quarantine_in_root`, `append_audit_log`, `read_audit_log` | K: 7일 임시 격리함, 복사 검증 후 제거, 1초 원복, JSONL 감사 로그 |
| [cleaner/executor.rs](../../app/src-tauri/src/cleaner/executor.rs) | `dry_run_clean`, `move_to_recycle_bin`, `execute_clean` | 3중 드라이런, 휴지통/격리/영구삭제 디스패처 |
| [cleaner/relocate.rs](../../app/src-tauri/src/cleaner/relocate.rs) | `list_relocate_targets`, `apply_env_relocation`, `run_dism_cleanup`, `open_in_explorer`, `open_virtual_memory_settings`, `compute_and_save_snapshot_diff` | 5종 캐시 K: 영구 이전, DISM, 가상메모리/탐색기, 스냅샷 Diff |
| [commands/scan.rs](../../app/src-tauri/src/commands/scan.rs) | `ScanState`, `start_scan`, `cancel_scan` | 스캔 IPC 및 `scan-progress` 스트리밍 |
| [commands/clean.rs](../../app/src-tauri/src/commands/clean.rs) | `dry_run_clean`, `execute_clean`, `list_quarantine`, `restore_quarantine`, `purge_quarantine`, `get_audit_log` | 정리·격리함·감사 로그 IPC |
| [commands/system.rs](../../app/src-tauri/src/commands/system.rs) | `get_system_status`, `relaunch_admin`, `list_relocate_targets`, `apply_relocation`, `run_dism_cleanup`, `open_in_explorer`, `open_virtual_memory_settings`, `get_snapshot_diff` | 시스템 상태·UAC·이전·DISM IPC |

## 2. React 프론트엔드 (`app/src/`)
| 파일 | 주요 인터페이스 | 역할 |
| :--- | :--- | :--- |
| [CleanerWorkspace.tsx](../../app/src/modules/cleaner/CleanerWorkspace.tsx) | `CleanerWorkspace` | SafeCleanC 메인 워크스페이스 (런처 통합 래퍼) |
| [disk.ts](../../app/src/types/disk.ts) | `ScanResult`, `CleanItem`, `SystemStatus` 등 | 클리너 백엔드 DTO 미러링 타입 |
| [format.ts](../../app/src/utils/format.ts) · [format.test.ts](../../app/src/utils/format.test.ts) | `formatBytes`, `formatSignedBytes`, `TIER_META` | 용량 포맷터·등급 메타 및 단위 테스트 |
| [filterLogic.ts](../../app/src/utils/filterLogic.ts) | `filterAndSortItems`, `filterLargeDirs` | 순수 필터·정렬 로직 |
| [tauriApi.ts](../../app/src/utils/tauriApi.ts) | `tauriApi` | 클리너 전용 Tauri `invoke`/`listen` 브리지 |
| [filterWorker.ts](../../app/src/workers/filterWorker.ts) · [useFilterWorker.ts](../../app/src/hooks/useFilterWorker.ts) | `useFilterWorker` | 대용량 항목·폴더 필터/정렬 전용 Web Worker |
| [useCleanerStore.ts](../../app/src/store/useCleanerStore.ts) · [useCleanerStore.test.ts](../../app/src/store/useCleanerStore.test.ts) | `useCleanerStore` | 클리너 Zustand 스토어 및 단일 토글 회귀 테스트 |
| [HeaderBar.tsx](../../app/src/components/HeaderBar.tsx) | `HeaderBar` | UAC 승격, 작업 폴더 편집, 스캔 시작/취소 |
| [DriveGaugeCard.tsx](../../app/src/components/DriveGaugeCard.tsx) | `DriveGaugeCard` | C: 목표 여유(40GB+) 게이지 및 스냅샷 Diff 요약 |
| [PcContextPanel.tsx](../../app/src/components/PcContextPanel.tsx) | `PcContextPanel` | 자동 역추적 프로파일(CPU/GPU/보호 경로/환경변수) |
| [CategoryTabs.tsx](../../app/src/components/CategoryTabs.tsx) | `CategoryTabs` | 6개 탭, 검색, 정렬, 전체 선택, 정리 실행 버튼 |
| [ItemVirtualList.tsx](../../app/src/components/ItemVirtualList.tsx) · [ItemVirtualList.test.tsx](../../app/src/components/ItemVirtualList.test.tsx) | `ItemVirtualList` | 가상화 리스트 + 단일 핸들러 체크박스 및 회귀 테스트 |
| [ItemDetailDrawer.tsx](../../app/src/components/ItemDetailDrawer.tsx) | `ItemDetailDrawer` | 선택 항목 상세 근거 및 탐색기 열기 |
| [LargeTreePanel.tsx](../../app/src/components/LargeTreePanel.tsx) | `LargeTreePanel` | 50MB+ 대용량 폴더 가상 리스트 |
| [CleanConfirmModal.tsx](../../app/src/components/CleanConfirmModal.tsx) | `CleanConfirmModal` | 3중 안전 확인 모달(드라이런·잠금·격리/휴지통/삭제) |
| [QuarantinePanel.tsx](../../app/src/components/QuarantinePanel.tsx) | `QuarantinePanel` | K: 7일 격리함·1초 원복·감사 로그 뷰어 |
| [RelocateWizardModal.tsx](../../app/src/components/RelocateWizardModal.tsx) | `RelocateWizardModal` | 5종 캐시 K: 영구 이전, 가상메모리, 관리자 DISM 콘솔 |
