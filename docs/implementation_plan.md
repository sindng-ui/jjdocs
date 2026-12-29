# 📋 SafeCleanC 구현 계획서 (`docs/implementation_plan.md`)

작성일: 2026-12-29  
*(보관 규칙: 본 계획서는 작성일로부터 7일 경과 시 `docs/history/` 폴더로 이동 관리합니다.)*

---

## 1. 프로젝트 목표
- 형님 PC `C:` 드라이브 여유 공간을 현재 ~14~17 GB에서 **항상 40 GB 이상**으로 안전하게 유지.
- 단순 파일 삭제기가 아닌, **`K:\Antigravity_Projects\gitbase` 및 LoRA/개발 환경을 자동 역추적**하여:
  - *"내 PC에서 무슨 용도로 어디서 쓰는지"*
  - *"지워도 100% 안전한지 / K:로 이전해야 하는지 / 절대 지우면 안 되는지"*
  를 자동 분류하고, **K: 7일 임시 격리함 + 1초 원복**으로 사고 확률 0%로 정리하는 Windows 전용 Tauri 2 앱(`SafeCleanC`) 구축.

---

## 2. 기술 스택 & 빌드 환경
- **Desktop Core**: Tauri 2 + Rust (`x86_64-pc-windows-gnu` + `w64devkit`)
- **Win32 Native**: `windows-sys` 0.59 (UAC 승격 `ShellExecuteW("runas")`, `TokenElevation`, `GetDiskFreeSpaceExW`, `FindFirstFileW`, `SHFileOperationW` 휴지통, 동적 `rstrtmgr.dll` Restart Manager 파일 잠금 감지, `HKCU\Environment` 레지스트리 이전)
- **Parallel Scan**: `rayon` 멀티스레드 워커 + Reparse Point 무한루프 차단 + ACL Access Denied 카운터
- **Frontend**: React 19 + TypeScript + Vite 6 + Tailwind CSS 3 + Zustand + `@tanstack/react-virtual` + Lucide React
- **성능/품질 규칙**:
  - **Zero-Blur UI**: `backdrop-filter: blur`, `filter: blur`, `blur-*` 전면 금지
  - **멀티워커 & 메모이제이션**: Rust `rayon` + Frontend `filterWorker.ts` Web Worker + `@tanstack/react-virtual` + `React.memo`/`useMemo`
  - **파일 크기 관리**: 전 소스 파일 900줄 미만 (목표 150~350줄) 모듈 분리
  - **문서화**: `docs/c_drive_cleanup_guide.md`, `docs/test_result_safecleanc.txt`, `APP_MAP.md` 상시 동기화

---

## 3. 단계별 구현 로드맵
1. **Step 1**: 가이드 문서(`docs/c_drive_cleanup_guide.md`), 계획서(`docs/implementation_plan.md`), 초기 `APP_MAP.md` 생성
2. **Step 2**: `app/` Tauri 2 + React 19 + `w64devkit` 스캐폴딩 및 아이콘 생성
3. **Step 3**: Rust 백엔드 4대 서브시스템(`win/`, `scanner/`, `analyzer/`, `cleaner/`, `commands/`) 구현 + `cargo test` 단위 테스트
4. **Step 4**: React 19 Zero-Blur UI + `filterWorker.ts` Web Worker + 가상화 리스트 + 3중 안전 모달 + K: 격리함 + K: 이전/DISM 마법사 구현 + Vitest 테스트
5. **Step 5**: `tsc`, `vitest`, `vite build`, `cargo test`, `tauri build --no-bundle` 검증 + 실제 PC 읽기 전용 진단 스모크 테스트 + 성능·규칙 점검(`docs/test_result_safecleanc.txt`) + `APP_MAP.md` 최종 동기화
