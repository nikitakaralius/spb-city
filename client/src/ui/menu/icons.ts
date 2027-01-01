const SUN = '<circle cx="12" cy="12" r="4"/><path d="M12 3v2M12 19v2M3 12h2M19 12h2M5.600 5.600l1.400 1.400M17 17l1.400 1.400M5.600 18.400L7 17M17 7l1.400-1.400"/>';
const CLOUD = '<path d="M7.500 15.500a4 4 0 0 1 .3-8 5 5 0 0 1 9.500 1.300 3.400 3.400 0 0 1-.3 6.700z"/>';
const FLAKE = '<path d="M12 3v18M4.200 7.500l15.600 9M19.800 7.500l-15.600 9M9.500 4.500L12 7l2.500-2.500M9.500 19.500L12 17l2.500 2.500"/>';
const MOON = '<path d="M19.500 14.500A8 8 0 0 1 9.500 4.500a8 8 0 1 0 10 10z"/>';
const WHEELS = '<circle cx="7.200" cy="16.500" r="1.900"/><circle cx="16.800" cy="16.500" r="1.900"/>';
const UNDER = 'M9.100 16.500h5.800';
const EXIT = '<path d="M10 4H5v16h5M14 8l4 4-4 4M18 12H9"/>';
const ICONS = {
  '[data-m=walk]': '<circle cx="13" cy="4.500" r="1.800"/><path d="M8 11.500l3-3 2.500.5 1.500 3 3 1M12 9l-1 5.500 3 2.500 1 4.500M10.500 15.500L9 18l-3 3"/>',
  '[data-m=boat]': '<path d="M3 13h18l-3 5H6zM6 13l2-5h6l3 5M3 21c1.500 0 1.500-1 3-1s1.500 1 3 1 1.500-1 3-1 1.500 1 3 1 1.500-1 3-1 1.500 1 3 1"/>',
  '[data-m=car]': '<path d="M3 16v-4l2.500-1L8 6.500h8l2.500 4.500 2.500 1v4zM5.500 11h13"/><circle cx="7.500" cy="16.500" r="2"/><circle cx="16.500" cy="16.500" r="2"/>',
  '[data-m=fly]': '<path d="M2.500 10c3-3 6.500-2.500 9.500 2 3-4.500 6.500-5 9.500-2M12 12v3M7 19l5-3 5 3"/>',
  '[data-t=dawn]': '<path d="M3 18h18M7 18a5 5 0 0 1 10 0M12 3v6M9.500 5.500L12 3l2.500 2.500M4 12l1.500 1M20 12l-1.500 1"/>',
  '[data-t=day]': SUN,
  '[data-t=dusk]': '<path d="M3 18h18M7 18a5 5 0 0 1 10 0M12 3v6M9.500 6.500L12 9l2.500-2.500M4 12l1.500 1M20 12l-1.500 1"/>',
  '[data-t=white]': '<path d="M3 15h18M6 19h12M7.500 15a4.500 4.500 0 0 1 9 0M18 3.500a3 3 0 1 0 3 4 3.500 3.500 0 0 1-3-4z"/>',
  '[data-t=night]': MOON,
  '[data-t=autumn]': '<path d="M5 19L16 8M6 18C3 10 9 4 20 4c0 11-6 17-14 14zM11 13V8.500M11 13h4.500"/>',
  '[data-t=winter]': '<path d="M9 8v13M3.400 11.300l11.200 6.500M14.600 11.300L3.400 17.800M18 3a3.500 3.500 0 1 0 3.500 4.800A4 4 0 0 1 18 3z"/>',
  '[data-t=frost]': FLAKE,
  '[data-w=clear]': SUN,
  '[data-w=cloud]': `<g transform="translate(0 1)">${CLOUD}</g>`,
  '#brain': `<g transform="translate(0 -2)">${CLOUD}</g><path d="M8.500 17l-1 3M12.500 17l-1 3M16.500 17l-1 3"/>`,
  '[data-w=storm]': `<g transform="translate(0 -2)">${CLOUD}</g><path d="M13 14.500L10.500 18h3L11 21.500"/>`,
  '[data-w=snow]': `<g transform="translate(0 -2)">${CLOUD}</g><path d="M8 17.500v.1M12 19.500v.1M16 17.500v.1M10 21.500v.1M14.500 21.500v.1" stroke-width="2.400"/>`,
  '[data-w=aurora]': '<path d="M4 17c0-6 3-4 4-10M9 18c0-7 3-5 4-13M14 18c0-7 3-5 5-12M3 21h18"/>',
  '#bfl': '<path d="M6 12V7l6-4 6 4v5M3 16c1.500 0 1.500-1.500 3-1.500S7.500 16 9 16s1.500-1.500 3-1.500 1.500 1.500 3 1.500 1.500-1.500 3-1.500 1.500 1.500 3 1.500M3 20.500c1.500 0 1.500-1.500 3-1.500s1.500 1.500 3 1.500 1.500-1.500 3-1.500 1.500 1.500 3 1.500 1.500-1.500 3-1.500 1.500 1.500 3 1.500"/>',
  '#bfind': '<circle cx="12" cy="12" r="9"/><path d="M15.500 8.500l-2 5-5 2 2-5z"/>',
  '#bbr': '<path d="M2 18h20M5 18v-4M19 18v-4M5 14l5-7M19 14l-5-7M7 11.200V14M17 11.200V14"/>',
  '#bsail': '<path d="M12 3v14M12 4c5 2 7 6 7 10h-7zM12 6c-4 2-6 5-6.500 8H12M3.500 17h17L18 21H6z"/>',
  '#bfw': '<path d="M12 12v9M12 9V3M9.500 10L5 6.500M14.500 10L19 6.500M9 13l-5 1M15 13l5 1"/>',
  '#bconv': '<path d="M5 21V4M5 4h13l-3 4 3 4H5"/>',
  '#bgame': '<path d="M3 11a9 8 0 0 1 18 0zM3 11l9 8 9-8M9 11l3 8 3-8M12 3v8"/><circle cx="12" cy="20.500" r="1"/>',
  '#bgame.out': EXIT,
  '#braces': '<path d="M4 21V4h16v11H4"/><path fill="#000" stroke="none" d="M4 4h4v3.67H4zM12 4h4v3.67h-4zM8 7.67h4v3.66H8zM16 7.67h4v3.66h-4zM4 11.33h4V15H4zM12 11.33h4V15h-4z"/>',
  '#braces.out': EXIT,
  '#bfinish': '<circle cx="12" cy="12" r="9"/><path d="M9 9h6v6H9z"/>',
  '[data-car=classic]': `<path d="${UNDER}M5.300 16.500H2.500V12l4-.5L8 7.500h7.500l2 4 4 .5v4.500h-2.800M6.500 11.500h11M12 7.500v4"/>${WHEELS}`,
  '[data-car=tagaz]': `<path d="${UNDER}M5.300 16.500H2.500v-3.500l4-1.500L9 8h6l3 3.500 3.500 1v4h-2.800M6.500 11.500H18M12 8v3.500"/>${WHEELS}`,
  '[data-car=bmw330i]': `<path d="${UNDER}M5.300 16.500H2v-3l4.500-1.800C8.500 9.200 9.800 8.300 12 8.300s4 .9 6 3.200l4 .8v4.200h-3.300M6.500 11.700l11.500-.2"/>${WHEELS}`,
  '[data-car=fiesta]': `<path d="${UNDER}M5.300 16.500H3v-3.700l3.700-1.300L9.500 7.500h8l2.700 4 .8 1.500v3.500h-2.300M6.700 11.500h13.500"/>${WHEELS}`,
  '[data-car=accent]': `<path d="${UNDER}M5.300 16.500H2.500v-3.200l4.200-1.800L9.500 8h6.500l3.500 3.500 1.500 1v4h-2.300M6.700 11.500h12.800M13 8v3.500"/>${WHEELS}`,
  '#bmap': '<path d="M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2zM9 4v14M15 6v14"/>',
};

const icon = (body: string) => `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.600" stroke-linecap="round" stroke-linejoin="round">${body}</svg>`)}")`;
export const iconRules = Object.entries(ICONS).map(([target, body]) => `#menu ${target}::before{--icon:${icon(body)}}`).join('');
