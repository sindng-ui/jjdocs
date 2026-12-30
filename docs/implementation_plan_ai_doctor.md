# 🚀 구현 계획서: DevWorkstation Suite (멀티 도구 런처 허브 + AI Speed Doctor)

작성일: 2026-12-30  
*(보관 규칙: 본 계획서는 작성일로부터 7일 경과 시 `docs/history/` 폴더로 이동 관리합니다.)*

---

## 1. 프로젝트 목표
- 기존 `SafeCleanC` (C: 드라이브 초안전 클리너)를 100% 무손상으로 유지하면서, 앱 실행 시 **확장형 멀티 도구 런처 허브**에서 원하는 모듈을 선택할 수 있는 구조(`toolRegistry.ts`)로 업그레이드합니다.
- 신규 축으로 **AI Speed Doctor (회사 PC AI CLI 병목 탐지·실시간 범인 추적·AI CLI 연동 해결기)**를 구축해, 강력한 프록시·DRM·DLP·백신·EDR이 설치된 사내 PC에서 `claude`/`gemini`/`codex`가 느린 원인을 정량 규명하고 실질적 해결까지 돕습니다.
- **기업 보안 무결성(Zero Security Issues)**을 최우선 원칙으로 적용합니다.

---

## 2. 기업 보안 무결성(Zero Security Issue) 원칙
1. **외부 신규 의존성 0개**: `Cargo.toml`·`package.json`에 미검증 서드파티 패키지를 추가하지 않고 기존 크레이트 + Win32 동적 DLL 로딩(`ntdll.dll`, `winhttp.dll`, `crypt32.dll`)으로 구현.
2. **엄격한 CSP 적용**: `tauri.conf.json`에 외부 스크립트/네트워크 차단 CSP 명시.
3. **명령어 인젝션 원천 차단**: 모든 프로세스 호출은 셸 문자열 결합 없이 `Command::new(exe).args([...])` + `CREATE_NO_WINDOW`, AI CLI 프롬프트는 **전용 `stdin` 파이핑**(argv 노출·8,191자 제한·EDR 명령줄 로그 유출 차단).
4. **보안 프로그램 무력화·우회 전면 금지**: `HKLM` 쓰기 금지, `PROCESS_ALL_ACCESS` 금지, TLS 인증서 검증 우회 금지, 보안 에이전트 종료/중지 금지.
5. **비밀정보 강제 스크러빙 + 기본 ON PII 마스킹**: API 키/토큰/프록시 비밀번호는 비활성화 불가 강제 마스킹, 사용자명/호스트명/사설IP/프록시 호스트/작업폴더명은 기본 ON 마스킹 + 전송 전 미리보기 제공.
6. **안전한 파일 작업 및 원복**: 벤치마크 임시 폴더 RAII 자동 정리, `.claudeignore` 등 `.bak` 백업, `HKCU` 환경변수 최적화 감사 로그 및 1클릭 원복 지원.
7. **프론트엔드 XSS/성능 불변식**: `dangerouslySetInnerHTML`/`eval` 전면 금지, Zero-Blur UI, Web Worker(`doctorWorker.ts`) + `@tanstack/react-virtual` + `React.memo`, 모든 소스 파일 900줄 미만.

---

## 3. 단계별 로드맵
1. **Step 1**: 멀티 도구 런처 허브(`toolRegistry.ts`, `useNavStore.ts`, `LauncherHome.tsx`, `AppTopBar.tsx`), 기존 `SafeCleanC` 무손상 래핑(`CleanerWorkspace.tsx`), `tauri.conf.json` 엄격 CSP 적용
2. **Step 2**: Rust 핵심 진단 엔진(`doctor/models.rs`, `process_profiler.rs`, `security_detector.rs`, `io_bench.rs`, `network_probe.rs`)
3. **Step 3**: AI CLI 스트리밍 브리지·민감정보 마스킹(`cli_bridge.rs`), 자가 가속·IT 예외 티켓(`remediation.rs`), 집 vs 회사 스냅샷 비교(`snapshot.rs`), Tauri IPC(`commands/doctor.rs`)
4. **Step 4**: React 19 Zero-Blur UI 7개 모듈 컴포넌트 + 전용 `doctorWorker.ts` Web Worker + 가상화·메모이제이션 + Vitest 테스트
5. **Step 5**: `APP_MAP.md` 2단계 허브 분할(`docs/app_map/*.md` + `npm run check:map`), `important/AI_DOCTOR_GUARDRAILS.md` 추가, 전체 빌드·테스트·보안·성능 검증(`docs/test_result_ai_doctor.txt`)
