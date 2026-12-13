import React from 'react';

export type MascotStatus = 'IDLE' | 'FOCUS' | 'PAUSED' | 'BREAK' | 'SUCCESS' | 'INTERRUPTED';
const labels: Record<MascotStatus, string> = {
  IDLE: 'Idle', FOCUS: 'Focusing', PAUSED: 'Paused', BREAK: 'On a break', SUCCESS: 'Session complete', INTERRUPTED: 'Session interrupted',
};

/** Original NFDesk desk-bot illustration; the reduced-motion version is static. */
export const Mascot: React.FC<{ status: MascotStatus; animate?: boolean }> = ({ status, animate = true }) => (
  <div className={`nfdesk-mascot ${animate ? 'nfdesk-mascot-motion' : ''}`} role="img" aria-label={`NFDesk robot: ${labels[status]}`}>
    <svg viewBox="0 0 96 96" aria-hidden="true" className="h-full w-full">
      <path d="M48 13v8" stroke="currentColor" strokeWidth="4" strokeLinecap="round"/><circle cx="48" cy="10" r="4" fill="#fbbf24"/>
      <rect x="17" y="24" width="62" height="51" rx="15" fill="#292524" stroke="#a8a29e" strokeWidth="3"/>
      <rect x="25" y="33" width="46" height="28" rx="9" fill="#0c0a09" stroke="#57534e" strokeWidth="2"/>
      {status === 'SUCCESS' ? <path d="m36 48 8 7 16-17" fill="none" stroke="#34d399" strokeWidth="4" strokeLinecap="round" strokeLinejoin="round"/> : <><circle cx="38" cy="47" r="4" fill={status === 'INTERRUPTED' ? '#fb7185' : '#fbbf24'}/><circle cx="58" cy="47" r="4" fill={status === 'INTERRUPTED' ? '#fb7185' : '#fbbf24'}/></>}
      <path d="M35 67h26" stroke="#d6d3d1" strokeWidth="3" strokeLinecap="round"/>
      <rect x="9" y="39" width="7" height="20" rx="3" fill="#78716c"/><rect x="80" y="39" width="7" height="20" rx="3" fill="#78716c"/>
      <path d="M33 77v7m30-7v7" stroke="#a8a29e" strokeWidth="5" strokeLinecap="round"/>
    </svg>
    <style>{`.nfdesk-mascot{width:76px;height:76px;color:#a8a29e}.nfdesk-mascot-motion{animation:nfdesk-bob 2.8s ease-in-out infinite}@keyframes nfdesk-bob{50%{transform:translateY(-3px)}}@media(prefers-reduced-motion:reduce){.nfdesk-mascot-motion{animation:none!important}}`}</style>
  </div>
);
export default Mascot;
