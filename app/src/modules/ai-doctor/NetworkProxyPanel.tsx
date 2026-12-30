import React from 'react';
import { Globe, Lock, Network, ShieldAlert } from 'lucide-react';
import type { DoctorReport } from '../../types/doctor';

interface NetworkProxyPanelProps {
  report: DoctorReport;
}

export const NetworkProxyPanel: React.FC<NetworkProxyPanelProps> = React.memo(
  ({ report }) => {
    const { proxy, endpoints } = report.network;

    return (
      <div className="flex flex-col gap-3 overflow-y-auto pr-1">
        {/* Proxy & Env Overview */}
        <div className="grid grid-cols-1 gap-3 lg:grid-cols-2">
          <div className="rounded-lg border border-borderline bg-surface p-4 text-xs">
            <h3 className="inline-flex items-center gap-1.5 text-sm font-bold text-slate-100">
              <Network className="h-4 w-4 text-sky-400" />
              프록시 &amp; NO_PROXY 설정 (비밀번호 자동 제거됨)
            </h3>
            <dl className="mt-3 space-y-1.5 font-mono text-[11px]">
              <div className="flex justify-between gap-2 rounded bg-elevated px-2.5 py-1.5">
                <dt className="text-slate-400">ENV HTTP_PROXY</dt>
                <dd className="truncate text-slate-100">
                  {proxy.envHttpProxy ?? '(미설정)'}
                </dd>
              </div>
              <div className="flex justify-between gap-2 rounded bg-elevated px-2.5 py-1.5">
                <dt className="text-slate-400">ENV HTTPS_PROXY</dt>
                <dd className="truncate text-slate-100">
                  {proxy.envHttpsProxy ?? '(미설정)'}
                </dd>
              </div>
              <div className="flex justify-between gap-2 rounded bg-elevated px-2.5 py-1.5">
                <dt className="text-slate-400">ENV NO_PROXY</dt>
                <dd
                  className={`truncate ${
                    proxy.missingLoopbackInNoProxy
                      ? 'font-bold text-rose-300'
                      : 'text-slate-100'
                  }`}
                >
                  {proxy.envNoProxy ?? '(미설정)'}
                  {proxy.missingLoopbackInNoProxy ? ' ⚠ localhost 누락' : ''}
                </dd>
              </div>
              <div className="flex justify-between gap-2 rounded bg-elevated px-2.5 py-1.5">
                <dt className="text-slate-400">WinINET 프록시 / WPAD</dt>
                <dd className="truncate text-slate-100">
                  {proxy.wininetProxyEnabled
                    ? proxy.wininetProxyServer ?? 'ON'
                    : 'OFF'}{' '}
                  · WPAD {proxy.wininetAutoDetectWpad ? 'ON' : 'OFF'}
                </dd>
              </div>
              {proxy.wininetPacUrl && (
                <div className="flex justify-between gap-2 rounded bg-elevated px-2.5 py-1.5">
                  <dt className="text-slate-400">PAC URL</dt>
                  <dd className="truncate text-amber-300">
                    {proxy.wininetPacUrl}
                  </dd>
                </div>
              )}
            </dl>
          </div>

          <div className="rounded-lg border border-borderline bg-surface p-4 text-xs">
            <h3 className="inline-flex items-center gap-1.5 text-sm font-bold text-slate-100">
              <Lock className="h-4 w-4 text-emerald-400" />
              Node/TLS 인증서 &amp; 사내 Root CA
            </h3>
            <dl className="mt-3 space-y-1.5 font-mono text-[11px]">
              <div className="flex justify-between gap-2 rounded bg-elevated px-2.5 py-1.5">
                <dt className="text-slate-400">NODE_OPTIONS</dt>
                <dd className="truncate text-slate-100">
                  {report.network.nodeOptions ?? '(미설정)'}
                </dd>
              </div>
              <div className="flex justify-between gap-2 rounded bg-elevated px-2.5 py-1.5">
                <dt className="text-slate-400">NODE_EXTRA_CA_CERTS</dt>
                <dd className="truncate text-slate-100">
                  {report.network.nodeExtraCaCerts ?? '(미설정)'}
                </dd>
              </div>
              <div className="flex justify-between gap-2 rounded bg-elevated px-2.5 py-1.5">
                <dt className="text-slate-400">SSL_CERT_FILE</dt>
                <dd className="truncate text-slate-100">
                  {report.network.sslCertFile ?? '(미설정)'}
                </dd>
              </div>
            </dl>
            <div className="mt-2.5 rounded border border-borderline bg-canvas p-2.5">
              <div className="text-[11px] font-semibold text-slate-300">
                Windows ROOT 저장소 내 사내/프록시 CA ({proxy.corpRootCas.length}건)
              </div>
              {proxy.corpRootCas.length === 0 ? (
                <div className="mt-1 text-[11px] text-slate-500">
                  사내 프록시 Root CA 미감지 (표준 공용 CA 환경)
                </div>
              ) : (
                <div className="mt-1.5 flex flex-wrap gap-1.5">
                  {proxy.corpRootCas.map((ca) => (
                    <span
                      key={ca}
                      className="rounded border border-amber-700 bg-amber-950 px-2 py-0.5 font-mono text-[10px] text-amber-200"
                    >
                      {ca}
                    </span>
                  ))}
                </div>
              )}
            </div>
          </div>
        </div>

        {/* Endpoint Waterfall Table */}
        <div className="rounded-lg border border-borderline bg-surface p-4">
          <div className="mb-3 flex items-center justify-between">
            <h3 className="inline-flex items-center gap-1.5 text-sm font-bold text-slate-100">
              <Globe className="h-4 w-4 text-sky-400" />
              AI API · 패키지 레지스트리 워터폴 실측 (허용 목록 5종 HEAD 프로브)
            </h3>
            <span className="text-[11px] text-slate-400">
              TLS 검증 활성 · 자격증명 미전송
            </span>
          </div>

          <div className="overflow-x-auto">
            <table className="w-full border-collapse text-left text-xs">
              <thead>
                <tr className="border-b border-borderline text-[11px] text-slate-400">
                  <th className="py-2 pr-3">호스트</th>
                  <th className="py-2 pr-3">IPv4 / IPv6</th>
                  <th className="py-2 pr-3">1차 요청 (Cold)</th>
                  <th className="py-2 pr-3">2차 (Keep-Alive)</th>
                  <th className="py-2 pr-3">TLS 인증서 발급자</th>
                  <th className="py-2">진단 배지</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-borderline font-mono text-[11px]">
                {endpoints.map((ep) => (
                  <tr key={ep.host} className="hover:bg-elevated/60">
                    <td className="py-2.5 pr-3 font-semibold text-slate-100">
                      {ep.host}
                      {ep.httpStatus && (
                        <span className="ml-1.5 text-[10px] text-slate-500">
                          HTTP {ep.httpStatus}
                        </span>
                      )}
                    </td>
                    <td className="py-2.5 pr-3 text-slate-300">
                      v4: {ep.tcpConnectMs !== null ? `${ep.tcpConnectMs}ms` : '-'}
                      {' / '}
                      v6: {ep.dnsIpv6Ms !== null ? `${ep.dnsIpv6Ms}ms` : '-'}
                    </td>
                    <td className="py-2.5 pr-3 text-slate-100">
                      {ep.firstRequestMs !== null
                        ? `${ep.firstRequestMs.toFixed(0)} ms`
                        : '-'}
                    </td>
                    <td className="py-2.5 pr-3 text-slate-100">
                      {ep.secondRequestMs !== null
                        ? `${ep.secondRequestMs.toFixed(0)} ms`
                        : '-'}
                    </td>
                    <td className="max-w-[220px] truncate py-2.5 pr-3 text-slate-300">
                      {ep.tlsIssuer ?? ep.error ?? '-'}
                    </td>
                    <td className="py-2.5">
                      <div className="flex flex-wrap gap-1 font-sans">
                        {ep.sslMitmDetected && (
                          <span className="inline-flex items-center gap-1 rounded border border-rose-700 bg-rose-950 px-1.5 py-0.5 text-[10px] font-bold text-rose-300">
                            <ShieldAlert className="h-3 w-3" />
                            SSL MITM
                          </span>
                        )}
                        {ep.ipv6TrapDetected && (
                          <span className="rounded border border-amber-700 bg-amber-950 px-1.5 py-0.5 text-[10px] font-bold text-amber-300">
                            IPv6 함정
                          </span>
                        )}
                        {ep.keepAliveReused === false && (
                          <span className="rounded border border-amber-700 bg-amber-950 px-1.5 py-0.5 text-[10px] font-bold text-amber-300">
                            Keep-Alive 미재사용
                          </span>
                        )}
                        {ep.keepAliveReused === true && !ep.sslMitmDetected && (
                          <span className="rounded border border-emerald-800 bg-emerald-950 px-1.5 py-0.5 text-[10px] text-emerald-300">
                            정상
                          </span>
                        )}
                        {ep.error && (
                          <span className="rounded border border-rose-800 bg-rose-950 px-1.5 py-0.5 text-[10px] text-rose-300">
                            오류
                          </span>
                        )}
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </div>
    );
  }
);
