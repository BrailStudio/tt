const p = { width: 22, height: 22, viewBox: "0 0 24 24", fill: "none", stroke: "currentColor", strokeWidth: 1.8, strokeLinecap: "round" as const, strokeLinejoin: "round" as const };

export const PlayIcon = () => <svg {...p}><path d="M7 4.5v15l12-7.5z" /></svg>;
export const BoxIcon = () => <svg {...p}><path d="M3.5 7.5 12 3l8.5 4.5v9L12 21l-8.5-4.5z" /><path d="M3.5 7.5 12 12l8.5-4.5M12 12v9" /></svg>;
export const ShirtIcon = () => <svg {...p}><path d="M8 3 3 6l2 4 3-1v12h8V9l3 1 2-4-5-3a4 4 0 0 1-8 0z" /></svg>;
export const UserIcon = () => <svg {...p}><circle cx="12" cy="8" r="4" /><path d="M4 21c1-4 4-6 8-6s7 2 8 6" /></svg>;
export const GearIcon = () => <svg {...p}><circle cx="12" cy="12" r="3" /><path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M19.1 4.9 17 7M7 17l-2.1 2.1" /></svg>;
export const LogoMark = () => (
  <svg width="30" height="30" viewBox="0 0 30 30" aria-hidden="true">
    <rect x="3" y="3" width="6" height="24" fill="var(--glacier)" />
    <rect x="9" y="3" width="15" height="6" fill="var(--glacier)" />
    <rect x="9" y="12" width="10" height="6" fill="var(--glacier-deep)" />
    <rect x="21" y="0" width="5" height="5" fill="var(--aurora)" />
  </svg>
);
