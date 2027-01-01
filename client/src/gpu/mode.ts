/** Новый движок на Rust и WebGPU включается ссылкой ?gpu, пока не догнал старый. */
export const isGpu = (place: { search: string }) => new URLSearchParams(place.search).has('gpu');
