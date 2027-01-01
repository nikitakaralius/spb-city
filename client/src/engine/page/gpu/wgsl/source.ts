/** Одно объявление верхнего уровня: функция, константа, вход, выход или значение от игры. */
export interface Declaration {
  /** uniform, in, out, flat in, flat out, fn, const, var */
  role: string;
  name: string;
  /** тип у входов, выходов и значений */
  type: string;
  text: string;
  /** какие имена встречаются в тексте */
  words: Set<string>;
}

const WORD = /(?<![.\w])[A-Za-z_]\w*/g;
const DIRECTIVE = /^\s*#(\w+)\s*(.*?)\s*$/;
const HEAD = /^(uniform|(?:flat )?(?:in|out)|fn|const|var)(?:<private>)?\s+(\w+)\s*(?::\s*([^=;]+?)\s*(?=[=;]))?/;

/** Условие сборки: имена, defined(имя), !, && и ||. */
const isTrue = (condition: string, macros: Map<string, string>): boolean =>
  condition.split('||').some((some) =>
    some.split('&&').every((part) => {
      const [, not, name] = /^\s*(!?)\s*(?:defined\s*\(?\s*)?(\w+)\s*\)?\s*$/.exec(part) ?? [];
      if (!name) throw new Error(`Непонятное условие: ${condition}`);
      return macros.has(name) !== (not === '!');
    }),
  );

/** Оставляет строки, подходящие под #define, и подставляет значения. */
export const resolveConditions = (source: string) => {
  const macros = new Map<string, string>();
  /** isOpen: ветка идёт в сборку, wasOpen: одна из веток уже шла */
  const branches: { isOpen: boolean; wasOpen: boolean }[] = [];
  const lines: string[] = [];
  let hasValues = false;
  const fill = (text: string) => (hasValues ? text.replace(WORD, (word) => macros.get(word) || word) : text);

  for (const line of source.split('\n')) {
    const isOpen = branches.every((branch) => branch.isOpen);
    const [, name, rest] = DIRECTIVE.exec(line) ?? [];
    if (!name) {
      const comment = line.indexOf('//');
      const text = (comment < 0 ? line : line.slice(0, comment)).trimEnd();
      if (isOpen && text) lines.push(fill(text));
      continue;
    }
    const last = branches.at(-1);
    if (name === 'ifdef' || name === 'ifndef' || name === 'if') {
      const isMet = isOpen && (name === 'if' ? isTrue(rest, macros) : macros.has(rest) === (name === 'ifdef'));
      branches.push({ isOpen: isMet, wasOpen: isMet });
    } else if (name === 'elif' || name === 'else') {
      if (!last) throw new Error(`Лишнее #${name}`);
      const isParentOpen = branches.slice(0, -1).every((branch) => branch.isOpen);
      last.isOpen = isParentOpen && !last.wasOpen && (name === 'else' || isTrue(rest, macros));
      last.wasOpen ||= last.isOpen;
    } else if (name === 'endif') {
      if (!branches.pop()) throw new Error('Лишнее #endif');
    } else if (isOpen && name === 'define') {
      const [, macro, value] = /^(\w+)\s*(.*)$/.exec(rest)!;
      macros.set(macro, fill(value));
      hasValues ||= value !== '';
    } else if (isOpen && name === 'undef') {
      macros.delete(rest);
    } else if (isOpen) {
      throw new Error(`Непонятная строка: ${line}`);
    }
  }
  if (branches.length) throw new Error('Не хватает #endif');
  return lines;
};

const depthOf = (line: string) => {
  let depth = 0;
  for (const letter of line) {
    if (letter === '{' || letter === '(' || letter === '[') depth++;
    else if (letter === '}' || letter === ')' || letter === ']') depth--;
  }
  return depth;
};

/** Делит шейдер на объявления. Из повторных остаётся первое. */
export const readDeclarations = (source: string) => {
  const found = new Map<string, Declaration>();
  let text = '';
  let depth = 0;
  for (const line of resolveConditions(source)) {
    text += `${line}\n`;
    depth += depthOf(line);
    if (depth || !/[;}]$/.test(line)) continue;
    const head = HEAD.exec(text);
    if (!head) throw new Error(`Непонятное объявление: ${text}`);
    const [, role, name, type = ''] = head;
    if (!found.has(name)) found.set(name, { role, name, type, text, words: new Set(text.match(WORD)) });
    text = '';
  }
  if (text) throw new Error(`Объявление не закончено: ${text.slice(0, 200)}`);
  return found;
};

/** Всё, до чего можно дойти от main, в порядке объявления. */
export const reachable = (declarations: Map<string, Declaration>, from: string[]) => {
  const seen = new Set<string>();
  const queue = [...from];
  for (let name = queue.pop(); name !== undefined; name = queue.pop()) {
    const declaration = declarations.get(name);
    if (!declaration || seen.has(name)) continue;
    seen.add(name);
    queue.push(...declaration.words);
  }
  return [...declarations.values()].filter(({ name }) => seen.has(name));
};

/** Заменяет имена целиком; то, что идёт после точки, именем не считается. */
export const rename = (text: string, names: Map<string, string>) => text.replace(WORD, (word) => names.get(word) ?? word);
