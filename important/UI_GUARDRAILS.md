# 🛡️ SafeCleanC UI & 회귀 방지 가드레일 (`important/UI_GUARDRAILS.md`)

> 최종 갱신: 2026-12-30 (150줄 이내 경량 핵심 불변식)

## 1. 체크박스 단일 핸들러 불변식 (Double-Toggle 원천 차단)
- **금지**: 체크박스 `<input type="checkbox" onChange={toggle}>`를 감싸는 부모 `<div>`에 동일한 `toggle`을 호출하는 `onClick`을 중복 부착하지 않는다. (클릭 1회에 `onChange` + 버블링 `onClick`이 2회 실행되어 `false -> true -> false`로 선택 불가 회귀 발생!)
- **필수**: 개별 행 체크박스는 단일 핸들러(`<button role="checkbox" aria-checked={...} onClick={(e) => { e.stopPropagation(); onToggle(id); }}>`)만 사용하고, 행 클릭(`onFocus`)으로 버블링되지 않도록 `stopPropagation()`을 명시한다.
- **회귀 테스트**: `app/src/components/ItemVirtualList.test.tsx`, `app/src/store/useCleanerStore.test.ts`

## 2. 성능 & UI 불변식
- **Zero-Blur**: `backdrop-blur`, `backdrop-filter: blur`, `filter: blur`, `blur-*` 사용 금지.
- **대용량 처리**: 목록 렌더링은 `@tanstack/react-virtual` + `React.memo`, 필터·정렬은 `app/src/workers/filterWorker.ts` 전용 Web Worker 유지.
- **파일 크기**: 모든 소스 파일 900줄 미만 유지.

## 3. 수정 경로 → 선독할 문서 트리거 표
| 수정 경로 | 선독 문서 |
| :--- | :--- |
| `app/src/components/*` | `important/UI_GUARDRAILS.md`, `APP_MAP.md` |
| `app/src-tauri/src/cleaner/guard.rs` | `docs/c_drive_cleanup_guide.md`, `APP_MAP.md` |
| `app/src-tauri/src/analyzer/*` | `docs/c_drive_cleanup_guide.md`, `APP_MAP.md` |
