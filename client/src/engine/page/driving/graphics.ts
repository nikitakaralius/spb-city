
// Use lean defaults on first launch without overwriting saved settings or disabling manual weather.
export const cityGraphics = new URLSearchParams(globalThis.location?.search).get('effects') !== 'full';
