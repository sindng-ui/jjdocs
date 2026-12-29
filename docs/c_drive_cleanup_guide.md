# 🛡️ C: 드라이브 40GB+ 상시 유지 완벽 가이드 (`jjdocs`)

작성일: 2026-12-29  
대상 환경: Windows PC (AMD Ryzen 5 7500F / NVIDIA GeForce RTX 4070 Ti / RAM 32 GB)

---

## 1. 현재 내 PC 실측 현황 요약

| 드라이브 | 사용량 | 여유 공간 | 비고 |
| :--- | ---: | ---: | :--- |
| **`C:`** | 181.4 GB | **14.0 ~ 17.6 GB** | ⚠️ 목표 **40 GB 이상** 대비 부족 |
| **`K:`** | 866.4 GB | **296.7 GB** | 주요 작업·캐시 영구 이전 대상 (`gitbase`, `ai-toolkit`, `ComfyUI`) |
| **`S:`** | 279.8 GB | **220.2 GB** | 여유 넉넉 |

- **이미 K:로 잘 이전된 환경변수**: `HF_HOME=K:\hf_cache`, `OLLAMA_MODELS=K:\ollama_models`, `TORCH_HOME=K:\torch_cache`, `CUDA_PATH=K:\NVIDIA_CUDA_121`
- **목표 달성 예상치**: 아래 Tier 1 + Tier 2 항목만 안전하게 정리·이전해도 **55 ~ 68 GB 확보 → C: 여유 65 ~ 80 GB+** 달성!

---

## 2. 핵심 질문 확인: `C:\AMD` (3.40 GB) 삭제해도 되나?

> **결론: 100% 안전하게 통째로 삭제 가능합니다! (+3.40 GB 확보)**

- **하드웨어 근거**: CPU는 `AMD Ryzen 5 7500F`(내장 그래픽 없음), GPU는 `NVIDIA GeForce RTX 4070 Ti`입니다.
- **폴더 실체**: `C:\AMD`는 드라이버 설치 시 압축이 풀린 **임시 설치기 캐시**입니다.
  - `WHQL-AMD-Software-Adrenalin-Edition-22.11.1` (1.5 GB, 2022-11) & `22.5.2` (1.4 GB, 2022-06)
  - `AMD-Software-Adrenalin-Edition-23.4.3 / 23.7.1 / 24.7.1` (~350 MB, 2023~2024)
  - `Chipset_Software` / `Chipset_Installer` (~142 MB, 2023~2024)
- **실행 참조 검증**: 실행 중인 Windows 서비스·프로세스 중 `C:\AMD`를 참조하는 항목 **0건**. 실제 Ryzen 칩셋 드라이버는 이미 `C:\Windows\System32\DriverStore`와 `C:\Program Files\AMD`에 정상 설치되어 있습니다.
- **주의 사항**: 일반 사용자 권한에서는 `0.34 GB`만 보이고 **3.06 GB가 NTFS 관리자 ACL로 숨겨져 있습니다.** 반드시 **관리자 권한(UAC)**으로 실행한 `SafeCleanC` 앱에서 정리해야 전체 3.40 GB가 깔끔하게 제거됩니다.

---

## 3. 안전 등급별 정리 · 이전 · 보호 목록표

### 🟢 Tier 1 — 100% 안전 즉시 정리/축소 대상 (예상 확보: **약 45 ~ 50 GB**)

| 항목 / 경로 | 현재 용량 | 내 PC 용도 및 판단 근거 | 권장 조치 |
| :--- | ---: | :--- | :--- |
| `C:\pagefile.sys` | **15.25 GB** | RAM 32 GB + 이미 **`K:\pagefile.sys` 48 GB** 할당 (실사용 ~19 MB) | C:를 크래시 덤프용 **1024 MB 고정**으로 축소 (**+14.25 GB 영구 확보**) |
| `C:\Users\simja\AppData\Local\NVIDIA\DXCache` | **12.15 GB** | RTX 4070 Ti DirectX 셰이더 캐시 (실행하는 게임만 소량 재생성) | 정리 + NVIDIA 제어판 셰이더 캐시 상한 `5 GB` 제한 (**+11 GB 순확보**) |
| `C:\Users\simja\AppData\Local\uv\cache` | **6.35 GB** | Python/LoRA/ComfyUI 패키지 다운로드 캐시 (2026-10 이후 미수정) | 삭제 + `UV_CACHE_DIR=K:\_dev_caches\uv_cache` 이전 |
| `C:\ProgramData\Ubisoft\Ubisoft Game Launcher\patch` | **3.92 GB** | Ubisoft 게임 업데이트 패치 다운로드 잔재 | Ubisoft Connect 종료 상태에서 삭제 |
| `C:\AMD` | **3.40 GB** | 구 AMD GPU/칩셋 설치 압축 해제 캐시 (참조 0건) | 관리자 권한으로 완전 삭제 |
| `C:\Users\simja\AppData\Local\npm-cache` | **3.11 GB** | Node/npm 패키지 다운로드 캐시 | 삭제 + `NPM_CONFIG_CACHE=K:\_dev_caches\npm-cache` 이전 |
| `AppData\Local\*-updater` (7종) + `Downloaded Installations` | **2.98 GB** | LM Studio(0.54G), ComfyUI 2종(0.85G), Orca(0.39G), Antigravity(0.34G), Obsidian(0.32G), UnityHub(0.26G) 구 셋업 캐시 | 전체 안전 삭제 |
| `AppData\Local\electron` + `electron-builder` | **1.29 GB** | `happytool_electron` 빌드 시 내려받은 Electron 바이너리 캐시 | 삭제 + `ELECTRON_CACHE` / `ELECTRON_BUILDER_CACHE` K: 이전 |
| `C:\Users\simja\.nuget\packages` | **0.85 GB** | .NET NuGet 캐시 (2023-04 이후 미사용, `gitbase` 내 `.csproj` **0개**) | 안전 삭제 |
| Chrome `Cache`+`Code Cache`, `Dependencies\BinaryCache`, `Temp` | **1.41 GB** | 순수 브라우저·임시 캐시 (로그인·북마크·확장 건드리지 않음) | 캐시 하위 폴더만 선별 삭제 |
| `C:\Windows\WinSxS` (전체 16.2 GB) | **+1 ~ 3 GB** | 누적된 구 Windows 업데이트 컴포넌트 | `DISM /Online /Cleanup-Image /StartComponentCleanup` 공식 정리 (직접 삭제 절대 금지!) |

### 🟡 Tier 2 — 용도 확인 후 선택 정리 / K: 이전 대상 (추가 확보: **약 15 ~ 20 GB**)

| 항목 / 경로 | 현재 용량 | 내 PC 용도 및 판단 근거 | 권장 조치 |
| :--- | ---: | :--- | :--- |
| `AppData\Roaming\Python\Python310` (+ `Library`) | **6.34 GB** | 2024~2025년 구 SD/LoRA 패키지 추정. 현재 PC 설치 Python은 3.11(`ai-toolkit`), 3.13, `K:\compy` 3.12뿐 | **K: 7일 임시 격리함**으로 이동 → 며칠간 LoRA·개발 무이상 확인 후 영구 비우기 |
| `C:\Users\simja\.gradle` | **4.53 GB** | `gitbase` Android 프로젝트 8개 사용 중 (`8.14.3`~`9.9.2` 구버전 4개 누적) | 삭제 말고 `GRADLE_USER_HOME=K:\_dev_caches\gradle_home` 영구 이전 |
| `AppData\Local\Google\DriveFS` | **3.08 GB** | Google Drive 데스크톱 오프라인 캐시 (2026-04 이후 미갱신, 프로세스 미실행) | 미사용 확인 후 K: 격리함 이동 |
| `AppData\Local\Roblox` | **4.71 GB** | `Downloads`(0.68G, 2024년), 구버전 `Versions/version-5337...`(0.75G), `rbx-storage`(1.74G) | 구버전·구 Downloads·캐시만 선별 정리 (+1.4 ~ 3.1 GB) |
| `.rustup\toolchains\stable-x86_64-pc-windows-msvc` + `.cargo\registry` | **2.33 GB** | 현재 PC는 `gnu` + `w64devkit`으로 Tauri 빌드(MSVC `cl.exe` 미설치). `msvc`(1.30G) 미사용 | `msvc` 툴체인 정리 + `.cargo\registry` 캐시 정리 |
| `C:\Users\simja\.gemini\antigravity-ide` | **1.92 GB** | 구 Antigravity IDE 대화·아티팩트 기록 (2026-08 이후 미사용) | 필요 시 K: 백업 후 정리 |

### 🔴 Tier 4 — 절대 삭제 금지 목록 (`SafeCleanC` 백엔드 하드코딩 차단!)

| 경로 | 용량 | 보호 사유 (`gitbase` & LoRA 실측 역추적) |
| :--- | ---: | :--- |
| `C:\Users\simja\AppData\Local\Programs\Python\Python311` | ~1.53 GB 내 | **`K:\Antigravity_Projects\gitbase\ai-toolkit\venv\pyvenv.cfg`가 직접 참조! 삭제 시 캐릭터 LoRA 학습 venv 즉시 파손** |
| `C:\Users\simja\.cargo\w64devkit` & `.rustup\toolchains\stable-x86_64-pc-windows-gnu` | 2.81 GB | **`happytool_tauri`, `happyns`, `jjdr`, `pd2s` 등 Tauri 2 앱 빌드 필수 컴파일러/링커** |
| `C:\Users\simja\AppData\Local\Android\Sdk` | 3.36 GB | `gitbase` Android/Gradle 프로젝트 8개 빌드 필수 (이전 시 반드시 `ANDROID_HOME` 환경변수 동반 변경) |
| `C:\Windows\System32`, `C:\Windows\SysWOW64`, `C:\Windows\Installer`, `C:\Windows\WinSxS` 직접 삭제 | - | OS 및 설치 프로그램 복구 필수 영역 |
| `AppData\Local\Google\Chrome\User Data\Profile 1` 본체 (History/Cookies/Login Data/IndexedDB) | - | 로그인 세션·북마크·확장 데이터 보호 |

---

## 4. C: 40GB+ 영구 유지를 위한 4단계 작업 매뉴얼

### ① `C:\pagefile.sys` 축소 (+14.25 GB 영구 확보)
1. `SafeCleanC` 앱의 **[K: 이전·시스템 도우미] → [가상 메모리 설정 열기]** 클릭 (또는 실행창에 `SystemPropertiesPerformance.exe` 입력).
2. `고급` 탭 → 가상 메모리 `변경...` 클릭.
3. 상단 `모든 드라이브에 대한 페이징 파일 크기 자동 관리` 체크 해제.
4. `C:` 선택 → `사용자 지정 크기`:
   - 처음 크기: **`1024`** MB
   - 최대 크기: **`1024`** MB
   - **[설정]** 버튼 클릭!
5. `K:`는 기존처럼 넉넉하게 유지 (시스템 관리 크기 또는 16384~49152 MB).
6. 확인 후 PC 재부팅 → `C:\pagefile.sys`가 15.25 GB에서 **1.00 GB**로 즉시 축소됩니다.

### ② 개발 캐시 `K:\_dev_caches\` 영구 이전 (재증식 원천 차단!)
`SafeCleanC` 앱의 **[K: 이전 마법사]**에서 원클릭 적용하거나, PowerShell에서 아래 사용자 환경변수를 등록합니다:

```powershell
[Environment]::SetEnvironmentVariable('UV_CACHE_DIR', 'K:\_dev_caches\uv_cache', 'User')
[Environment]::SetEnvironmentVariable('NPM_CONFIG_CACHE', 'K:\_dev_caches\npm-cache', 'User')
[Environment]::SetEnvironmentVariable('GRADLE_USER_HOME', 'K:\_dev_caches\gradle_home', 'User')
[Environment]::SetEnvironmentVariable('ELECTRON_CACHE', 'K:\_dev_caches\electron_cache', 'User')
[Environment]::SetEnvironmentVariable('ELECTRON_BUILDER_CACHE', 'K:\_dev_caches\electron_builder_cache', 'User')
```
> 환경변수 적용 후 새 터미널부터는 모든 다운로드 캐시가 `K:`에 쌓이며, 기존 `C:` 캐시는 `SafeCleanC`로 안전하게 격리/삭제하면 다시는 C: 용량을 갉아먹지 않습니다.

### ③ NVIDIA 셰이더 캐시 상한 설정
1. 바탕화면 우클릭 → **NVIDIA 제어판** (또는 NVIDIA App) → `3D 설정 관리`.
2. **셰이더 캐시 크기(Shader Cache Size)** 항목을 `무제한` → **`5 GB`** (또는 `10 GB`)로 제한.
3. `SafeCleanC`에서 `AppData\Local\NVIDIA\DXCache` 정리 → 이후 최대 5 GB를 절대 넘지 않습니다.

### ④ Windows 공식 `WinSxS` 정리 (관리자 권한)
`SafeCleanC` 앱의 **[관리자 권한 재실행] → [K: 이전·시스템 도우미] → [DISM WinSxS 정리]** 실행, 또는 관리자 PowerShell에서:
```powershell
DISM.exe /Online /Cleanup-Image /StartComponentCleanup
```

---

## 5. `SafeCleanC` 초안전 정리 워크플로우 (7일 K: 격리함)

1. **`SafeCleanC` 실행** → 상단 `[관리자 권한으로 재실행]` 클릭(UAC 승인) → `C:\AMD` 등 ACL 보호 영역까지 100% 스캔.
2. **🟢 완전 안전** 탭 항목 선택 → 기본 삭제 모드인 **`📦 K: 7일 임시 격리함 이동`** 실행!
   - `C:` 여유 공간은 **그 즉시 확보**됩니다.
   - 파일은 `K:\_SafeCleanC_Quarantine\`에 매니페스트(원본 경로·크기·만료일)와 함께 안전하게 보관됩니다.
3. **🟡 확인 필요** 탭에서 `Python310`, `DriveFS` 등을 근거 카드("내 PC 참조 0건") 확인 후 동일하게 **K: 격리함**으로 이동.
4. 며칠 동안 `gitbase` Tauri 빌드, `ai-toolkit` LoRA 학습, 게임을 평소처럼 실행해 문제없음을 확인한 뒤 **[📦 K: 격리함] → [영구 비우기]** 클릭!
   - 만약 조금이라도 이상하면 **[원래 위치로 1초 원복]** 클릭으로 100% 복구됩니다.

---

## 6. 월 1회 40GB+ 유지 정기 점검 체크리스트

- [ ] `SafeCleanC` 관리자 모드로 스캔 실행 → **스냅샷 Diff**로 전달 대비 +1 GB 이상 급증한 폴더 확인
- [ ] `AppData\Local\*-updater` 신규 업데이트 잔재 정리
- [ ] `NVIDIA\DXCache` 및 브라우저 `Cache`/`Code Cache` 점검
- [ ] `K:\_SafeCleanC_Quarantine\` 7일 만료 항목 영구 비우기
- [ ] C: 여유 용량 **40 GB 이상** 녹색 게이지 확인!
