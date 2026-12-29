# 🗺️ jjdocs & SafeCleanC Master Map (`APP_MAP.md`)

`jjdocs` 워크스페이스의 C: 드라이브 40GB+ 상시 유지 가이드 문서와 Windows 전용 초안전 C: 클리너 Tauri 2 앱 **`SafeCleanC`** 의 전체 아키텍처·모듈·IPC·워커·UI 컴포넌트 인터페이스 맵입니다.

> 최종 업데이트: 2026-12-30 (개별 체크박스 중복 토글 수정, 회귀 테스트 2종 및 `important/UI_GUARDRAILS.md` 추가)

---

## 1. 문서·가드레일 및 테스트 결과 (`important/`, `docs/`)

| 파일 | 역할 |
| :--- | :--- |
| [important/UI_GUARDRAILS.md](file:///k:/Antigravity_Projects/gitbase/jjdocs/important/UI_GUARDRAILS.md) | 체크박스 단일 핸들러·Zero-Blur·900줄 제한 핵심 불변식 및 수정 경로 트리거 표 |
| [docs/c_drive_cleanup_guide.md](file:///k:/Antigravity_Projects/gitbase/jjdocs/docs/c_drive_cleanup_guide.md) | 형님 PC C: 드라이브 실측 진단표, `C:\AMD` 3.4GB 검증, `pagefile.sys` 축소, K: 환경변수 영구 이전, 월간 체크리스트 |
| [docs/implementation_plan.md](file:///k:/Antigravity_Projects/gitbase/jjdocs/docs/implementation_plan.md) | 구현 계획서 (작성일로부터 7일 경과 시 `docs/history/` 이동 대상) |
| [docs/test_result_safecleanc.txt](file:///k:/Antigravity_Projects/gitbase/jjdocs/docs/test_result_safecleanc.txt) | TypeScript·Vitest·Vite·Rust 단위 테스트·읽기전용 실측 스모크·Tauri 릴리스 빌드·성능(Zero-Blur / 900줄) 검증 리포트 |

---

## 2. Rust 백엔드 아키텍처 (`app/src-tauri/`)

- **빌드 설정**: [Cargo.toml](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/Cargo.toml), [.cargo/config.toml](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/.cargo/config.toml) (`x86_64-pc-windows-gnu` + `w64devkit`), [tauri.conf.json](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/tauri.conf.json), [capabilities/default.json](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/capabilities/default.json)
- **진입점**: [main.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/main.rs), [lib.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/lib.rs) (WebView2 권한별 `WEBVIEW2_USER_DATA_FOLDER` 분리 + 16개 Tauri IPC 핸들러 등록)

### 2.1 Win32 네이티브 계층 (`src-tauri/src/win/`)
| 모듈 | 주요 인터페이스 | 역할 |
| :--- | :--- | :--- |
| [elevation.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/win/elevation.rs) | `is_elevated`, `configure_webview_data_dir`, `relaunch_as_admin` | `TokenElevation` 관리자 감지, `ShellExecuteW("runas")` 원클릭 UAC 재실행, WebView2 데이터 디렉터리 분리 |
| [hardware.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/win/hardware.rs) | `get_drive_info`, `get_all_fixed_drives`, `get_system_hardware_profile`, `get_pagefile_entries`, `get_running_processes`, `find_services_referencing`, `read_hkcu_env_var`, `set_hkcu_env_var` | 드라이브 여유공간, CPU/GPU/RAM, `FindFirstFileW` 기반 잠긴 `pagefile.sys` 크기 조회, 실행 프로세스/서비스 참조 검사, `HKCU\Environment` 읽기/쓰기 + `WM_SETTINGCHANGE` 브로드캐스트 |
| [lock_check.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/win/lock_check.rs) | `find_locking_processes` | 동적 `LoadLibraryW("rstrtmgr.dll")` Restart Manager 기반 파일 잠금 프로세스 사전 감지 |

### 2.2 병렬 스캐너 계층 (`src-tauri/src/scanner/`)
| 모듈 | 주요 인터페이스 | 역할 |
| :--- | :--- | :--- |
| [models.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/scanner/models.rs) | `SafetyTier`, `CleanMode`, `PcContext`, `CleanItem`, `DirNode`, `ScanResult`, `DryRunReport`, `QuarantineEntry`, `RelocateTarget`, `SnapshotDiff`, `AuditEntry` | Rust ↔ TypeScript 1:1 `camelCase` 직렬화 DTO |
| [walker.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/scanner/walker.rs) | `measure_path`, `collect_large_directories`, `is_reparse_point` | `rayon` 멀티스레드 고속 스캔, Reparse Point(정션/심볼릭 링크) 무한루프 차단, ACL Access Denied 집계, `AtomicBool` 취소 지원 |

### 2.3 내 PC 자동 역추적 & 안전 분류 계층 (`src-tauri/src/analyzer/`)
| 모듈 | 주요 인터페이스 | 역할 |
| :--- | :--- | :--- |
| [context.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/analyzer/context.rs) | `discover_pc_context`, `detect_default_workspace_roots`, `parse_pyvenv_home`, `parse_rustup_default_toolchain` | `gitbase`/작업폴더 자동 스캔 (`pyvenv.cfg` → `Python311` 보호, `rustup`/`.cargo/config.toml` → `gnu`+`w64devkit` 보호, `build.gradle` → Android SDK 보호, `.csproj` → NuGet 사용여부, 환경변수·서비스 참조) |
| [rules.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/analyzer/rules.rs) | `evaluate_builtin_rules` | `C:\pagefile.sys`, `C:\AMD`, `NVIDIA\DXCache`, `uv\cache`, `npm-cache`, `Ubisoft\patch`, `*-updater`, `electron*`, `.nuget`, Chrome 캐시, `Roaming\Python\Python3XX` 고아 탐지, `Roblox` 구버전/캐시, `.gradle`, `.rustup`, `.cargo`, 보호 항목 평가 |
| [classifier.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/analyzer/classifier.rs) | `classify_all` | 규칙 결과 + 미등록 300MB+ 대용량 폴더 자동 탐지 결합 및 등급/용량순 정렬 |

### 2.4 초안전 실행·격리·이전 계층 (`src-tauri/src/cleaner/`)
| 모듈 | 주요 인터페이스 | 역할 |
| :--- | :--- | :--- |
| [guard.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/cleaner/guard.rs) | `is_hardcoded_protected`, `validate_path_policy`, `validate_action_target` | **백엔드 하드코딩 절대 보호 가드레일** (OS 핵심, 드라이브 루트, 개인폴더, Chrome 프로필 본체, Reparse Point, 동적 `protected_paths` 삭제 원천 차단) |
| [quarantine.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/cleaner/quarantine.rs) | `default_quarantine_root`, `move_to_quarantine_in_root`, `list_quarantine_in_root`, `restore_from_quarantine_in_root`, `purge_quarantine_in_root`, `append_audit_log`, `read_audit_log` | `K:\_SafeCleanC_Quarantine\` 복사 검증 후 원본 제거(복사 실패 시 원본 무손상), 7일 보관 매니페스트, 1초 원복, 영구 비우기, JSONL 감사 로그 |
| [executor.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/cleaner/executor.rs) | `dry_run_clean`, `move_to_recycle_bin`, `execute_clean` | 드라이런 3중 검증(가드+크기+Restart Manager 잠금), `SHFileOperationW` 휴지통 이동, 격리/휴지통/영구삭제 디스패처 |
| [relocate.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/cleaner/relocate.rs) | `list_relocate_targets`, `apply_env_relocation`, `run_dism_cleanup`, `open_in_explorer`, `open_virtual_memory_settings`, `compute_and_save_snapshot_diff` | 5종 캐시 환경변수 K: 영구 이전, 관리자 DISM `WinSxS` 실시간 로그 실행, 가상메모리/탐색기 열기, 스냅샷 용량 증가 Diff |

### 2.5 Tauri IPC 커맨드 (`src-tauri/src/commands/`)
- [scan.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/commands/scan.rs): `start_scan`, `cancel_scan` (이벤트: `scan-progress`)
- [clean.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/commands/clean.rs): `dry_run_clean`, `execute_clean`, `list_quarantine`, `restore_quarantine`, `purge_quarantine`, `get_audit_log`
- [system.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/src/commands/system.rs): `get_system_status`, `relaunch_admin`, `list_relocate_targets`, `apply_relocation`, `run_dism_cleanup` (이벤트: `dism-log`), `open_in_explorer`, `open_virtual_memory_settings`, `get_snapshot_diff`
- **통합 스모크 테스트**: [tests/live_readonly_smoke.rs](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src-tauri/tests/live_readonly_smoke.rs) (실제 PC 읽기 전용 진단 검증)

---

## 3. React 19 Zero-Blur 프론트엔드 (`app/src/`)

| 파일 | 역할 |
| :--- | :--- |
| [types/disk.ts](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/types/disk.ts) | 백엔드 DTO 미러링 TypeScript 인터페이스 |
| [utils/format.ts](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/utils/format.ts) & [filterLogic.ts](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/utils/filterLogic.ts) & [format.test.ts](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/utils/format.test.ts) | 용량/부호 포맷터, 안전등급 메타, 순수 필터·정렬 로직 및 Vitest 단위 테스트 |
| [utils/tauriApi.ts](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/utils/tauriApi.ts) | 타입 안전 Tauri `invoke`/`listen` 브리지 |
| [workers/filterWorker.ts](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/workers/filterWorker.ts) & [hooks/useFilterWorker.ts](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/hooks/useFilterWorker.ts) | 대용량 항목·폴더 필터/정렬 전용 Web Worker + React 훅 |
| [store/useCleanerStore.ts](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/store/useCleanerStore.ts) & [useCleanerStore.test.ts](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/store/useCleanerStore.test.ts) | Zustand 전역 상태 스토어 (스캔 결과·선택·탭·정렬·목표 40GB·격리함·이전목록) 및 개별 선택 토글 회귀 테스트 |
| [components/HeaderBar.tsx](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/components/HeaderBar.tsx) | 표준/관리자 모드 배지, 원클릭 UAC 재실행, 작업 폴더 편집, 스캔 시작/취소 |
| [components/DriveGaugeCard.tsx](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/components/DriveGaugeCard.tsx) | C: 목표 여유(기본 40GB 슬라이더) 게이지, 선택 정리 예상 여유, ACL 경고 배너, 스냅샷 Diff 요약 |
| [components/PcContextPanel.tsx](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/components/PcContextPanel.tsx) | 자동 역추적 프로파일 (CPU/GPU/Pagefile, 잠금 보호 경로, 환경변수) |
| [components/CategoryTabs.tsx](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/components/CategoryTabs.tsx) | 6개 탭(안전/확인/K:이전/보호/대용량트리/K:격리함), 검색, 정렬, 전체 선택, 정리 실행 버튼 |
| [components/ItemVirtualList.tsx](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/components/ItemVirtualList.tsx) & [ItemVirtualList.test.tsx](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/components/ItemVirtualList.test.tsx) | `@tanstack/react-virtual` 가상화 리스트 + `React.memo` `ItemRow` (단일 핸들러 다크 체크박스, 보호 항목 잠금) 및 단일 클릭 회귀 테스트 |
| [components/ItemDetailDrawer.tsx](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/components/ItemDetailDrawer.tsx) | 선택 항목 상세 근거 패널 (용도·참조 프로젝트·삭제 영향·권장 조치·탐색기 열기) |
| [components/LargeTreePanel.tsx](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/components/LargeTreePanel.tsx) | 50MB+ 대용량 폴더 가상 리스트 + 스냅샷 Diff 증감 배지 |
| [components/CleanConfirmModal.tsx](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/components/CleanConfirmModal.tsx) | 3중 안전 확인 모달 (드라이런·Restart Manager 잠금 경고·K: 격리함[기본]/휴지통/영구삭제) |
| [components/QuarantinePanel.tsx](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/components/QuarantinePanel.tsx) | K: 7일 격리함 목록, 1초 원복, 영구 비우기, 감사 로그 뷰어 |
| [components/RelocateWizardModal.tsx](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/components/RelocateWizardModal.tsx) | 5종 캐시 K: 영구 이전 마법사, `pagefile.sys` 가상메모리 설정 열기, 관리자 DISM 실시간 콘솔 |
| [App.tsx](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/App.tsx) & [index.css](file:///k:/Antigravity_Projects/gitbase/jjdocs/app/src/index.css) | 메인 레이아웃 및 Zero-Blur 다크 테마 스타일 |
