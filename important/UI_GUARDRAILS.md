# 🛡️ DevWorkstation Suite UI & 회귀 방지 가드레일 (`important/UI_GUARDRAILS.md`)

> 최종 갱신: 2026-12-30 (150줄 이내 경량 핵심 불변식)

## 1. 체크박스 단일 핸들러 불변식 (Double-Toggle 원천 차단)
- **금지**: 체크박스 `<input type="checkbox" onChange={toggle}>`를 감싸는 부모 `<div>`에 동일한 `toggle`을 호출하는 `onClick`을 중복 부착하지 않는다. (클릭 1회에 `onChange` + 버블링 `onClick`이 2회 실행되어 `false -> true -> false` 회귀 발생!)
- **필수**: 개별 체크박스는 단일 핸들러(`<button role="checkbox" aria-checked={...} onClick={(e) => { e.stopPropagation(); onToggle(...); }}>`)만 사용한다.
- **회귀 테스트**: `app/src/components/ItemVirtualList.test.tsx`, `app/src/store/useCleanerStore.test.ts`, `app/src/modules/ai-doctor/AiAdvisorPanel.test.tsx`

## 2. 성능 & DOM 보안 불변식
- **Zero-Blur**: `backdrop-blur`, `backdrop-filter: blur`, `filter: blur`, `blur-*` 전면 금지.
- **Zero-XSS**: `dangerouslySetInnerHTML`, `innerHTML`, `eval`, `new Function` 전면 금지. AI CLI 스트리밍 출력·IT 티켓은 반드시 안전한 React 텍스트/JSX 노드로 렌더링.
- **대용량 처리**: 목록 렌더링은 `@tanstack/react-virtual` + `React.memo`, 대용량 필터·집계는 전용 Web Worker(`filterWorker.ts`, `doctorWorker.ts`) 유지.
- **파일 크기**: 모든 소스 파일 900줄 미만 유지.

## 3. 수정 경로 → 선독할 문서 트리거 표
| 수정 경로 | 선독 문서 |
| :--- | :--- |
| `app/src/components/*`, `app/src/modules/cleaner/*` | `important/UI_GUARDRAILS.md`, `docs/app_map/cleaner.md` |
| `app/src/modules/launcher/*`, `app/src/registry/*` | `important/UI_GUARDRAILS.md`, `docs/app_map/shell_launcher.md` |
| `app/src/modules/ai-doctor/*`, `app/src-tauri/src/doctor/*` | `important/AI_DOCTOR_GUARDRAILS.md`, `docs/app_map/ai_doctor.md` |
| `app/src-tauri/src/cleaner/guard.rs`, `analyzer/*` | `docs/c_drive_cleanup_guide.md`, `docs/app_map/cleaner.md` |
