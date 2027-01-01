/** Погода, в которой сравниваем: имя в файле города, чем её включить в игре и сколько видов осадков должно идти. */
export const MOODS = [
  { name: 'day', title: 'Ясный день', time: 'day', weather: 'clear', hasLamps: false, falling: 0 },
  { name: 'sunset', title: 'Закат', time: 'dusk', weather: 'clear', hasLamps: false, falling: 0 },
  { name: 'rain', title: 'Дождливый вечер', time: 'dusk', weather: 'rain', hasLamps: true, falling: 2 },
  { name: 'snow', title: 'Снежный вечер', time: 'winter', weather: 'snow', hasLamps: true, falling: 1 },
] as const;

export type Mood = (typeof MOODS)[number];
