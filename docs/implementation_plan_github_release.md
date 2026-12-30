# 🚀 구현 계획서: GitHub Actions CI & 자동 버전 릴리즈 파이프라인

작성일: 2026-12-30  
*(보관 규칙: 본 계획서는 작성일로부터 7일 경과 시 `docs/history/` 폴더로 이동 관리합니다.)*

---

## 1. 목표
- 사내 PC처럼 **GitHub에서만 다운로드 가능한 환경**에서 안전하고 간편하게 최신 버전을 받아 실행할 수 있도록 자동 빌드·버전 릴리즈 파이프라인을 구축합니다.
- 로컬 PC(`x86_64-pc-windows-gnu` + `w64devkit`)와 GitHub Actions(`windows-latest` + `x86_64-pc-windows-msvc`) 간 타깃 충돌 없이 양쪽 모두 100% 정상 빌드되도록 구성합니다.

## 2. 릴리즈 산출물 구성 (회사 PC 맞춤)
1. **`DevWorkstationSuite-<tag>-windows-x64-portable.exe`**: 설치/관리자 권한 없이 즉시 실행 가능한 단일 포터블 실행 파일.
2. **`DevWorkstationSuite-<tag>-windows-x64-portable.zip`**: 사내 프록시/SWG가 `.exe` 직접 다운로드를 차단하는 환경용 포터블 아카이브(`README_RUN.txt` 동봉).
3. **NSIS / MSI 설치본**: 설치형 배포가 필요한 환경용 인스톨러.
4. **`SHA256SUMS.txt`**: 사내 보안팀·사용자 무결성 검증용 SHA-256 해시 목록.

## 3. 자동 검증 게이트 (릴리즈 발행 전 필수 ALL PASS)
- `npm run typecheck` · `npm run test:run` · `npm run check:map` · `npm run build`
- Zero-Blur / Zero-XSS / Strict CSP / 전 파일 900줄 미만 정적 검사
- `cargo test --target x86_64-pc-windows-msvc` (Windows ABI·보안 스크러버·읽기 전용 스모크 테스트)

## 4. 신규 릴리즈 배포 방법
```powershell
cd app
npm run version:bump -- 1.2.0
git add -A && git commit -m "chore: release v1.2.0"
git tag -a v1.2.0 -m "Release v1.2.0"
git push origin main --follow-tags
```
또는 GitHub 웹 UI → `Actions` → `Release DevWorkstation Suite` → `Run workflow`로 수동 발행할 수 있습니다.
