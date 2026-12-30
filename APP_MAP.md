# 🗺️ DevWorkstation Suite Master Hub (`APP_MAP.md`)

> 최종 업데이트: 2026-12-30 (2단계 허브 분할 완료 · 검증: `cd app && npm run check:map`)

Windows 전용 **DevWorkstation Suite** (Tauri 2 + Rust `x86_64-pc-windows-gnu` + React 19 Zero-Blur)의 초경량 마스터 허브입니다. 상세 파일·인터페이스 표는 도메인별 하위 맵에서 관리합니다.

## 1. 핵심 아키텍처 원칙
- **확장형 멀티 도구 쉘**: [toolRegistry.ts](app/src/registry/toolRegistry.ts) 단일 레지스트리 기반 런처 허브 + 독립 Zustand 스토어 상태 보존.
- **기업 보안 무결성 (Zero-Bypass)**: 엄격한 CSP, 외부 신규 크레이트/패키지 0개, 셸 인젝션 차단, AI CLI `stdin` 전용 전달, 비밀키 강제 스크러빙 + 기본 ON PII 마스킹, 보안 에이전트 조작 금지.
- **성능 우선**: Zero-Blur 다크 UI, Rust `tokio`/`rayon` + Web Worker(`filterWorker.ts`, `doctorWorker.ts`), `@tanstack/react-virtual` + `React.memo`, 전 파일 900줄 미만.

## 2. 수정 경로 → 하위 맵 & 가드레일 라우팅 표
| 수정 경로 | 선독 가드레일 | 상세 도메인 맵 |
| :--- | :--- | :--- |
| `app/src/App.tsx`, `registry/*`, `modules/launcher/*`, `src-tauri/src/win/*` | [UI_GUARDRAILS.md](important/UI_GUARDRAILS.md) | [shell_launcher.md](docs/app_map/shell_launcher.md) |
| `app/src/components/*`, `modules/cleaner/*`, `src-tauri/src/{scanner,analyzer,cleaner}/*` | [UI_GUARDRAILS.md](important/UI_GUARDRAILS.md) | [cleaner.md](docs/app_map/cleaner.md) |
| `app/src/modules/ai-doctor/*`, `workers/doctorWorker.ts`, `src-tauri/src/doctor/*` | [AI_DOCTOR_GUARDRAILS.md](important/AI_DOCTOR_GUARDRAILS.md) | [ai_doctor.md](docs/app_map/ai_doctor.md) |

## 3. 도메인 인덱스 (`docs/app_map/`)
- **[Shell · Launcher · Win32 Core](docs/app_map/shell_launcher.md)**: 앱 진입점, `ToolRegistry` 멀티 도구 런처, 공통 상단 스위처, Tauri IPC 등록부, Win32 네이티브(권한·하드웨어·잠금).
- **[Module 01 — SafeCleanC (C: 초안전 클리너)](docs/app_map/cleaner.md)**: 병렬 스캐너, 의존성 역추적·안전 분류기, 절대 보호 가드·K: 7일 격리함·이전 마법사, 클리너 UI & `filterWorker`.
- **[Module 02 — AI Speed Doctor (AI CLI 병목 진단·해결기)](docs/app_map/ai_doctor.md)**: `NtQuerySystemInformation` 프로세스 프로파일러, DRM/EDR/Minifilter/WinHTTP·CryptoAPI 프로브, 민감정보 마스킹 AI CLI 스트리밍 브리지, 자가 가속·IT 티켓·스냅샷 Diff, Doctor UI & `doctorWorker`.

## 4. 주요 문서 및 검증 리포트 (`docs/`, `important/`)
- 가드레일: [important/UI_GUARDRAILS.md](important/UI_GUARDRAILS.md), [important/AI_DOCTOR_GUARDRAILS.md](important/AI_DOCTOR_GUARDRAILS.md)
- 계획서·가이드: [docs/implementation_plan.md](docs/implementation_plan.md), [docs/implementation_plan_ai_doctor.md](docs/implementation_plan_ai_doctor.md), [docs/implementation_plan_github_release.md](docs/implementation_plan_github_release.md), [docs/performance_improvement_plan.md](docs/performance_improvement_plan.md), [docs/c_drive_cleanup_guide.md](docs/c_drive_cleanup_guide.md)
- 검증·릴리즈 자동화: [docs/test_result_safecleanc.txt](docs/test_result_safecleanc.txt), [docs/test_result_ai_doctor.txt](docs/test_result_ai_doctor.txt), [app/scripts/check-map.mjs](app/scripts/check-map.mjs), [app/scripts/bump-version.mjs](app/scripts/bump-version.mjs), [.github/workflows/ci.yml](.github/workflows/ci.yml), [.github/workflows/release.yml](.github/workflows/release.yml)
