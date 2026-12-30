# 🧩 Shell · Launcher · Win32 Core Map (`docs/app_map/shell_launcher.md`)

상위 허브: [APP_MAP.md](../../APP_MAP.md) · 연관 맵: [cleaner.md](cleaner.md) | [ai_doctor.md](ai_doctor.md)

## 1. 프론트엔드 런처 & 네비게이션 쉘 (`app/src/`)
| 파일 | 주요 Export / 인터페이스 | 역할 |
| :--- | :--- | :--- |
| [main.tsx](../../app/src/main.tsx) | React root bootstrap | React 19 마운트 및 Zero-Blur CSS 로드 |
| [App.tsx](../../app/src/App.tsx) | `App` | 전역 `AppTopBar` + 런처/클리너/AI Speed Doctor 뷰 스위처 |
| [toolRegistry.ts](../../app/src/registry/toolRegistry.ts) | `ToolId`, `AppView`, `ToolModuleDefinition`, `TOOL_REGISTRY`, `getActiveTools`, `isActiveToolId` | 플러그인형 멀티 도구 레지스트리 (활성 2종 + 확장 예약 슬롯) |
| [toolRegistry.test.ts](../../app/src/registry/toolRegistry.test.ts) | Vitest suite | 레지스트리 활성/예약 슬롯 확장성 단위 테스트 |
| [useNavStore.ts](../../app/src/store/useNavStore.ts) | `useNavStore` | 전역 활성 뷰 상태 및 모듈 간 딥링크 전환 |
| [AppTopBar.tsx](../../app/src/modules/launcher/AppTopBar.tsx) | `AppTopBar` | 전역 초슬림 상단 스위처, Zero-Bypass 배지, 권한 표시 |
| [LauncherHome.tsx](../../app/src/modules/launcher/LauncherHome.tsx) | `LauncherHome` | 앱 시작 런처 허브 카드(C: 여유량/AI CLI 요약 + 확장 슬롯) |

## 2. Rust 진입점 & 공용 Win32 계층 (`app/src-tauri/src/`)
| 파일 | 주요 Export / 인터페이스 | 역할 |
| :--- | :--- | :--- |
| [main.rs](../../app/src-tauri/src/main.rs) | `main` | Windows GUI 서브시스템 바이너리 진입점 |
| [lib.rs](../../app/src-tauri/src/lib.rs) | `run` | WebView2 권한별 데이터 분리, `ScanState`/`DoctorState` 및 31개 IPC 핸들러 등록 |
| [commands/mod.rs](../../app/src-tauri/src/commands/mod.rs) | `clean`, `doctor`, `scan`, `system` | Tauri IPC 커맨드 모듈 집계 |
| [win/mod.rs](../../app/src-tauri/src/win/mod.rs) | `elevation`, `hardware`, `lock_check` | Win32 네이티브 하위 모듈 집계 |
| [win/elevation.rs](../../app/src-tauri/src/win/elevation.rs) | `is_elevated`, `configure_webview_data_dir`, `relaunch_as_admin` | `TokenElevation` 관리자 감지, UAC 원클릭 재실행, WebView2 데이터 분리 |
| [win/hardware.rs](../../app/src-tauri/src/win/hardware.rs) | `get_drive_info`, `get_all_fixed_drives`, `get_total_ram_bytes`, `get_available_ram_bytes`, `read_hkcu_env_var`, `set_hkcu_env_var`, `delete_hkcu_env_var`, `get_system_hardware_profile` | 드라이브·RAM·pagefile·서비스 조회 및 `HKCU\Environment` 읽기/쓰기/삭제 + `WM_SETTINGCHANGE` |
| [win/lock_check.rs](../../app/src-tauri/src/win/lock_check.rs) | `find_locking_processes` | 동적 `rstrtmgr.dll` 로드 기반 파일 잠금 프로세스 감지 |

## 3. CI · 버전 관리 · GitHub Release 자동화
| 파일 | 명령 / 트리거 | 역할 |
| :--- | :--- | :--- |
| [bump-version.mjs](../../app/scripts/bump-version.mjs) | `npm run version:bump -- X.Y.Z` | `package.json`, `Cargo.toml`, `tauri.conf.json` 버전 3종 일괄 동기화 |
| [ci.yml](../../.github/workflows/ci.yml) | `push`/`PR` (`main`) | `windows-latest` MSVC 검증(`typecheck`, `test`, `check:map`, 보안/성능 가드레일, `cargo test`) |
| [release.yml](../../.github/workflows/release.yml) | `v*` 태그 / 수동 실행 | 전체 검증 후 포터블 `.exe`/`.zip`·설치본·`SHA256SUMS.txt` GitHub Release 자동 발행 |
