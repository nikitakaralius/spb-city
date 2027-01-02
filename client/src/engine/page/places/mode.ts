/** Ссылка ?noscenes: город без уличных сценок и зверей, чтобы честно сравнить его с версией на Rust. */
export const hasNoScenes = ({ search }: Pick<Location, 'search'>) => new URLSearchParams(search).has('noscenes');
