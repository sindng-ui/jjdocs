# 🔒 AI Speed Doctor 기업 보안 & 아키텍처 가드레일 (`important/AI_DOCTOR_GUARDRAILS.md`)

> 최종 갱신: 2026-12-30 (150줄 이내 경량 핵심 불변식)

## 1. 기업 PC 무결성·보안 0이슈 불변식 (절대 위반 금지)
- **보안 에이전트 조작/우회 금지**: AV·EDR·DRM·DLP·방화벽·프록시 서비스를 중지·종료·언로드·우회하지 않는다. `HKLM` 레지스트리는 읽기 전용(`KEY_READ`)만 허용한다.
- **명령어 인젝션 차단 & stdin 전용 전달**:
  - 셸 문자열 결합(`cmd /C "<user>"`) 절대 금지. 모든 외부 실행은 `Command::new(exe).args([...])` + `CREATE_NO_WINDOW`.
  - AI CLI 호출 시 진단 프롬프트는 **반드시 `stdin`으로만 파이핑**한다(argv 노출·8,191자 제한·EDR 명령줄 로그 유출 원천 차단).
  - 커스텀 CLI 경로·인자에서 셸 메타문자(`& | ; < > \` $ % ! \r \n`) 발견 시 즉시 거부.
- **비밀정보 강제 스크러빙 + 기본 ON PII 마스킹**:
  - 환경변수는 허용 목록(`HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`, `NO_PROXY`, `NODE_OPTIONS`, `NODE_EXTRA_CA_CERTS`, `SSL_CERT_FILE`, `REQUESTS_CA_BUNDLE`, `CURL_CA_BUNDLE`, `UV_THREADPOOL_SIZE`, `CLAUDE_CODE_GIT_BASH_PATH`)만 읽고, 프록시 URL의 `user:pass@`는 메모리 적재 전 즉시 `<REDACTED>@`로 치환.
  - `sk-*`, `AIza*`, `gh[pou]_*`, `xox*-*`, `AKIA*`, `Bearer <token>` 스크러빙은 비활성화 불가.
  - 사용자명·호스트명·도메인·사설IP·프록시호스트·작업폴더명 마스킹은 기본 ON.
- **엄격한 CSP & 네트워크/인증서 안전**:
  - `app/src-tauri/tauri.conf.json`에 `"csp": null` 금지 (외부 스크립트·원격 fetch 차단 CSP 유지).
  - 네트워크 프로브는 허용 목록 5종 호스트(`PROBE_ALLOWLIST_HOSTS`)에 경량 `HEAD`만 전송, TLS 검증 우회(`SECURITY_FLAG_IGNORE_*`) 금지.
  - 사내 Root CA `.pem` 추출은 Windows `ROOT` 저장소의 **공개 X.509 인증서**만 대상(개인키 접근 0).
- **안전 파일 처리**: 벤치마크 임시 폴더는 RAII `TempBenchDir`로 종료/오류 시 자동 삭제, `.claudeignore` 등은 `.bak` 백업 후 병합, 스냅샷 JSON 임포트는 2MB 상한 + 스키마 버전 검증.

## 2. Windows GNU (`w64devkit`) & PPL 안전성 불변식
- **동적 DLL 로딩 유지**: `ntdll.dll`, `winhttp.dll`, `crypt32.dll`은 `LoadLibraryW`/`GetModuleHandleW` + `GetProcAddress`로 동적 로드해 `x86_64-pc-windows-gnu` 링커 호환성과 외부 크레이트 0개 원칙 유지.
- **PPL 안전 프로세스 프로파일링**: `OpenProcess(PROCESS_ALL_ACCESS)` 금지 — `NtQuerySystemInformation(5)` 256바이트 x64 ABI 레이아웃 검증 테스트(`process_profiler.rs`) 유지.

## 3. 수정 경로 → 선독할 문서 트리거 표
| 수정 경로 | 선독 문서 |
| :--- | :--- |
| `app/src-tauri/src/doctor/*` | `important/AI_DOCTOR_GUARDRAILS.md`, `docs/app_map/ai_doctor.md` |
| `app/src/modules/ai-doctor/*` | `important/AI_DOCTOR_GUARDRAILS.md`, `important/UI_GUARDRAILS.md`, `docs/app_map/ai_doctor.md` |
| `app/src-tauri/tauri.conf.json` | `important/AI_DOCTOR_GUARDRAILS.md` |
