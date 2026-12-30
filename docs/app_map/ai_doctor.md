# ⚡ Module 02: AI Speed Doctor Domain Map (`docs/app_map/ai_doctor.md`)

상위 허브: [APP_MAP.md](../../APP_MAP.md) · 연관 맵: [shell_launcher.md](shell_launcher.md) | [cleaner.md](cleaner.md)

## 1. Rust 백엔드 진단·연동 엔진 (`app/src-tauri/src/{doctor,commands}/`)
| 파일 | 주요 인터페이스 | 역할 |
| :--- | :--- | :--- |
| [doctor/mod.rs](../../app/src-tauri/src/doctor/mod.rs) | `collect_system_pressure`, `run_full_diagnosis` | AI Speed Doctor 전체 진단 파이프라인 오케스트레이터 |
| [doctor/models.rs](../../app/src-tauri/src/doctor/models.rs) | `DoctorReport`, `ProcessDelta`, `SecurityAgentInfo`, `MinifilterInfo`, `IoBenchResult`, `SpawnBenchResult`, `NetworkProbeResult`, `AiCliInfo`, `BottleneckFinding`, `LiveTraceSample`, `RemediationItem`, `SanitizeOptions`, `DoctorSnapshot` | Doctor Rust ↔ TS `camelCase` DTO |
| [doctor/process_profiler.rs](../../app/src-tauri/src/doctor/process_profiler.rs) | `snapshot_processes`, `compute_process_deltas`, `logical_cpu_count` | 동적 `ntdll.dll` `NtQuerySystemInformation(5)` 기반 PPL 안전 전 프로세스 CPU/I·O 델타 프로파일러 |
| [doctor/security_detector.rs](../../app/src-tauri/src/doctor/security_detector.rs) | `match_security_process`, `detect_security_agents`, `classify_minifilter_altitude`, `detect_minifilters` | 국내외 AV/EDR/DRM/DLP/SASE 시그니처 매칭 + `HKLM` Minifilter Altitude 분석 + 관리자 `fltmc` |
| [doctor/io_bench.rs](../../app/src-tauri/src/doctor/io_bench.rs) | `TempBenchDir`, `run_io_benchmark`, `run_spawn_benchmark`, `detect_cloud_sync_path`, `detect_network_path` | RAII 임시 폴더 기반 `.bin` vs `.ts` DRM 확장자 후킹 감별 + 프로세스 기동 지연 + 스파이크 상관 결합 |
| [doctor/network_probe.rs](../../app/src-tauri/src/doctor/network_probe.rs) | `PROBE_ALLOWLIST_HOSTS`, `strip_proxy_credentials`, `inspect_and_export_corp_root_cas`, `inspect_proxy_and_env`, `run_network_probe` | 동적 `winhttp.dll`/`crypt32.dll` 기반 프록시·PAC·WPAD·IPv6 함정·SSL MITM 발급자·Keep-Alive 워터폴 프로브 |
| [doctor/cli_bridge.rs](../../app/src-tauri/src/doctor/cli_bridge.rs) | `validate_no_shell_metachars`, `detect_ai_clis`, `inspect_git_repo_health`, `sanitize_text`, `build_ai_advisor_prompt`, `ask_ai_cli_streaming` | AI CLI(`claude`/`gemini`/`codex`/커스텀) 탐지, 비밀키 강제 스크러빙 + PII 마스킹, `stdin` 전용 비동기 스트리밍 |
| [doctor/remediation.rs](../../app/src-tauri/src/doctor/remediation.rs) | `analyze_bottlenecks`, `list_remediations`, `apply_remediation`, `rollback_remediation`, `read_remediation_log`, `generate_it_exclusion_ticket` | 쾌적도 점수화, 합법적 자가 가속 5종(롤백/감사로그), 사내 보안·IT팀 예외 신청서 생성 |
| [doctor/snapshot.rs](../../app/src-tauri/src/doctor/snapshot.rs) | `default_home_baseline`, `report_to_snapshot`, `compare_snapshots`, `parse_snapshot_json` | 집 PC 기준선 스냅샷 내보내기/불러오기(2MB 상한) 및 1:1 속도 비교 |
| [commands/doctor.rs](../../app/src-tauri/src/commands/doctor.rs) | `DoctorState` + 15개 Tauri IPC 커맨드 | 진단·실시간 500ms 감시·AI CLI 스트리밍·자가 가속·롤백·IT 티켓·스냅샷 IPC |

## 2. React 프론트엔드 & Web Worker (`app/src/`)
| 파일 | 주요 인터페이스 | 역할 |
| :--- | :--- | :--- |
| [doctor.ts](../../app/src/types/doctor.ts) | `DoctorReport`, `LiveTraceSample`, `SanitizeOptions` 등 | Doctor 백엔드 DTO 미러링 타입 |
| [doctorApi.ts](../../app/src/utils/doctorApi.ts) | `doctorApi` | Doctor 전용 Tauri `invoke`/`listen` 브리지 |
| [doctorLogic.ts](../../app/src/utils/doctorLogic.ts) · [doctorLogic.test.ts](../../app/src/utils/doctorLogic.test.ts) | `filterMinifilters`, `aggregateLiveTraceSamples`, `summarizeBaselineDiffs` | Minifilter 필터링·실시간 범인 집계·기준선 요약 순수 로직 및 Vitest |
| [doctorWorker.ts](../../app/src/workers/doctorWorker.ts) · [useDoctorWorker.ts](../../app/src/hooks/useDoctorWorker.ts) | `useDoctorWorker` | 실시간 프로세스 집계 및 Minifilter 검색 전용 Web Worker |
| [useAiDoctorStore.ts](../../app/src/store/useAiDoctorStore.ts) | `useAiDoctorStore`, `DEFAULT_SANITIZE_OPTIONS` | AI Speed Doctor Zustand 스토어 (라이브 240샘플 링버퍼·스트리밍·마스킹 옵션) |
| [AiDoctorWorkspace.tsx](../../app/src/modules/ai-doctor/AiDoctorWorkspace.tsx) | `AiDoctorWorkspace` | AI Speed Doctor 메인 5탭 대시보드 및 진단/스트리밍 오케스트레이션 |
| [DoctorOverviewPanel.tsx](../../app/src/modules/ai-doctor/DoctorOverviewPanel.tsx) | `DoctorOverviewPanel` | 쾌적도 게이지, 집 vs 회사 비교, 스냅샷 Import/Export, SafeCleanC 연계 배너 |
| [SecurityIoPanel.tsx](../../app/src/modules/ai-doctor/SecurityIoPanel.tsx) | `SecurityIoPanel` | DRM 확장자 비교, 프로세스 스폰 막대, 보안 에이전트, 가상화 Minifilter 목록 |
| [NetworkProxyPanel.tsx](../../app/src/modules/ai-doctor/NetworkProxyPanel.tsx) | `NetworkProxyPanel` | 프록시/WPAD/NO_PROXY/사내 Root CA 및 AI API 5종 워터폴 표 |
| [LiveTracePanel.tsx](../../app/src/modules/ai-doctor/LiveTracePanel.tsx) | `LiveTracePanel` | 실시간 감시 제어 및 Web Worker 집계 가상화 범인 랭킹 테이블 |
| [AiAdvisorPanel.tsx](../../app/src/modules/ai-doctor/AiAdvisorPanel.tsx) · [AiAdvisorPanel.test.tsx](../../app/src/modules/ai-doctor/AiAdvisorPanel.test.tsx) | `AiAdvisorPanel` | AI CLI 선택, 기본 ON 민감정보 마스킹(단일 핸들러 체크박스), 실시간 스트리밍 출력 및 회귀 테스트 |
| [RemediationPanel.tsx](../../app/src/modules/ai-doctor/RemediationPanel.tsx) | `RemediationPanel` | 원클릭 자가 가속 프리셋, 감사 로그·롤백, 사내 IT/보안팀 예외 신청서 생성기 |
