export type ToolId = 'cleaner' | 'ai-doctor';
export type AppView = 'launcher' | ToolId;
export type ToolModuleStatus = 'active' | 'coming_soon';
export type ToolAccent = 'emerald' | 'sky' | 'slate';

export interface ToolModuleDefinition {
  id: ToolId | string;
  title: string;
  shortTitle: string;
  subtitle: string;
  description: string;
  badge: string;
  accent: ToolAccent;
  status: ToolModuleStatus;
  highlights: readonly string[];
}

export const TOOL_REGISTRY: readonly ToolModuleDefinition[] = [
  {
    id: 'cleaner',
    title: 'C: 드라이브 초안전 클리너',
    shortTitle: 'SafeCleanC',
    subtitle: '40GB+ 여유 공간 상시 유지 · K: 7일 격리함 & 1초 원복',
    description:
      'gitbase·개발환경 의존성을 자동 역추적해 지워도 안전한 캐시와 절대 보호 경로를 분류하고, K: 격리함으로 무사고 정리합니다.',
    badge: 'MODULE 01',
    accent: 'emerald',
    status: 'active',
    highlights: [
      '4단계 안전 등급 + 백엔드 하드코딩 절대 보호 가드',
      'K: 7일 임시 격리함 & 1초 원복 · 감사 로그',
      '캐시 환경변수 K: 영구 이전 & 관리자 DISM 도우미',
    ],
  },
  {
    id: 'ai-doctor',
    title: 'AI Speed Doctor',
    shortTitle: 'AI Speed Doctor',
    subtitle: '사내망 AI CLI 병목 탐지 · 실시간 범인 추적 · AI 해결기',
    description:
      '프록시·DRM·DLP·백신·EDR이 설치된 회사 PC에서 claude/gemini/codex가 느린 원인을 표준 권한으로 실측하고, 민감정보 마스킹 후 AI CLI와 함께 해법을 찾습니다.',
    badge: 'MODULE 02',
    accent: 'sky',
    status: 'active',
    highlights: [
      'DRM 확장자 후킹(.bin vs .ts) · 프로세스 기동 지연 · Minifilter 실측',
      '프록시·IPv6 함정·SSL MITM·Keep-Alive 워터폴 + 실시간 범인 추적',
      '민감정보 마스킹 AI CLI 스트리밍 연동 · 자가 가속 · IT 예외 티켓',
    ],
  },
  {
    id: 'slot-future',
    title: '확장 도구 슬롯 (추가 예정)',
    shortTitle: 'Coming Soon',
    subtitle: 'ToolRegistry 기반 플러그인형 진입점 예약석',
    description:
      '향후 로컬 포트/좀비 프로세스 정리기, 사내 프록시·인증서 프로파일 매니저 등 새로운 워크스테이션 도구를 객체 1건 등록으로 즉시 확장할 수 있습니다.',
    badge: 'EXTENSIBLE SLOT',
    accent: 'slate',
    status: 'coming_soon',
    highlights: [
      'app/src/registry/toolRegistry.ts 단일 레지스트리 자동 라우팅',
      '모듈별 독립 Zustand 스토어로 전환 시 작업 상태 보존',
      'Zero-Blur 다크 UI & 기업 보안 무결성(Zero-Bypass) 공통 적용',
    ],
  },
] as const;

export function getActiveTools(): ToolModuleDefinition[] {
  return TOOL_REGISTRY.filter((t) => t.status === 'active');
}

export function isActiveToolId(id: string): id is ToolId {
  return TOOL_REGISTRY.some((t) => t.status === 'active' && t.id === id);
}
