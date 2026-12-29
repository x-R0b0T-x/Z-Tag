export function ztagLogoSvg(uid: string): string {
  return `<svg viewBox="0 0 128 128" width="100%" height="100%" xmlns="http://www.w3.org/2000/svg">
    <defs>
      <radialGradient id="vd-${uid}" cx="35%" cy="28%" r="72%">
        <stop offset="0%" stop-color="#3c424f"/>
        <stop offset="48%" stop-color="#1a1d24"/>
        <stop offset="100%" stop-color="#090b0f"/>
      </radialGradient>
      <linearGradient id="vg-${uid}" x1="0%" y1="0%" x2="100%" y2="100%">
        <stop offset="0%" stop-color="#FDE68A"/>
        <stop offset="52%" stop-color="#F59E0B"/>
        <stop offset="100%" stop-color="#EA580C"/>
      </linearGradient>
      <linearGradient id="t1-${uid}" x1="0%" y1="0%" x2="100%" y2="100%">
        <stop offset="0%" stop-color="#FDE68A"/>
        <stop offset="50%" stop-color="#F59E0B"/>
        <stop offset="100%" stop-color="#EA580C"/>
      </linearGradient>
      <linearGradient id="h1-${uid}" x1="0%" y1="0%" x2="0%" y2="100%">
        <stop offset="0%" stop-color="#ffffff" stop-opacity="0.38"/>
        <stop offset="100%" stop-color="#ffffff" stop-opacity="0"/>
      </linearGradient>
      <clipPath id="vc-${uid}">
        <circle cx="56" cy="56" r="47"/>
      </clipPath>
    </defs>
    <circle cx="56" cy="56" r="47" fill="url(#vd-${uid})" stroke="rgba(255,255,255,0.22)" stroke-width="2"/>
    <g clip-path="url(#vc-${uid})">
      <path d="M47.54 4.3 L67.28 4.3 L36.26 107.7 L19.34 107.7 Z" fill="#ffffff" fill-opacity="0.09"/>
      <path d="M75.74 4.3 L87.02 4.3 L55.06 107.7 L45.66 107.7 Z" fill="#ffffff" fill-opacity="0.055"/>
    </g>
    <circle cx="56" cy="56" r="39.48" fill="none" stroke="#ffffff" stroke-opacity="0.16" stroke-width="1.4"/>
    <circle cx="56" cy="56" r="33.37" fill="none" stroke="#ffffff" stroke-opacity="0.136" stroke-width="1.2"/>
    <circle cx="56" cy="56" r="27.26" fill="none" stroke="#ffffff" stroke-opacity="0.12" stroke-width="1.2"/>
    <circle cx="56" cy="56" r="17" fill="url(#vg-${uid})" stroke="#1B0D03" stroke-opacity="0.35" stroke-width="1.5"/>
    <circle cx="56" cy="56" r="11.56" fill="none" stroke="#1B0D03" stroke-opacity="0.22" stroke-width="1"/>
    <circle cx="56" cy="56" r="4.76" fill="#0d1015"/>
    <g>
      <path d="M64 64 H106 C111 64 115 68 115 73 V107 C115 112 111 116 106 116 H64 C60 116 57 114 55 111 L45 96 C43 92 43 88 45 84 L55 69 C57 66 60 64 64 64 Z"
            fill="url(#t1-${uid})" stroke="#0b0d11" stroke-width="4.2"/>
      <path d="M62 66 H106 C109.5 66 112.5 68.8 112.5 72.5 V88 H47.5 L57.5 70 C58.8 67.5 60 66 62 66 Z"
            fill="url(#h1-${uid})"/>
      <circle cx="56" cy="90" r="4.8" fill="#1B0D03" stroke="#ffffff" stroke-opacity="0.45" stroke-width="1.2"/>
      <path d="M71 77 H100 L73 103 H102" fill="none" stroke="#1B0D03" stroke-width="8.5" stroke-linecap="round" stroke-linejoin="round"/>
    </g>
  </svg>`;
}
