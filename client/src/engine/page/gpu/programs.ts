import { describeBlend, describeCull, describeDepth } from './states.ts';
import type { Material } from 'three';
import type { Engine, ProgramAbout } from './engine.ts';
import { INTEGER_ATTRIBUTES } from '../render/d3d-attributes.ts';
import type { PipelineBuilder } from './pipeline-builder.ts';
import type { Translator } from './translator.ts';
import type { Column, Layout } from './buffers.ts';
import type { StoredTarget } from './images.ts';

export interface Program extends ProgramAbout {
  id: number;
  /** в каком порядке подключать буферы: столбец, по которому его найти, или null у постоянного нуля */
  rowNames: (string | null)[];
  rowsText: string;
}

interface Row {
  stride: number;
  step: string;
  attributes: { format: string; offset: number; shaderLocation: number }[];
}

/**
 * Собирает строки вершин: столбцы из одного массива идут одним буфером. Чего у сетки нет, читается нулём.
 * Точка рисуется квадратом: её данные общие для четырёх углов, а данные экземпляра общие для всех точек вызова.
 */
export const arrangeRows = (attributes: ProgramAbout['attributes'], columns: Layout['columns'], isPoints = false) => {
  const rows: Row[] = [];
  const names: (string | null)[] = [];
  for (const { name, location } of attributes) {
    const column = columns[name] as Column | undefined;
    const same = column ? names.findIndex((known) => known !== null && columns[known].source === column.source) : names.indexOf(null);
    const attribute = { format: column?.format ?? 'float32x4', offset: column?.offset ?? 0, shaderLocation: location };
    if (same >= 0) {
      rows[same].attributes.push(attribute);
      continue;
    }
    const isPerDraw = isPoints && column?.isInstanced;
    rows.push({ stride: isPerDraw ? 0 : (column?.stride ?? 0), step: isPoints || column?.isInstanced ? 'instance' : 'vertex', attributes: [attribute] });
    names.push(column ? name : null);
  }
  return { rows, names };
};

type Shaders = Material & { vertexShader: string; fragmentShader: string };

const table = Object.keys(INTEGER_ATTRIBUTES);

/** Один порядок имён: тогда угаданный заранее перевод подойдёт и настоящей сетке. */
const byTable = (a: string, b: string) => table.indexOf(a) - table.indexOf(b);

const ids = new Map<string, number>();

/** Тексты длинные, в ключах вместо них номера. */
const idOf = (text: string) => {
  let id = ids.get(text);
  if (!id) ids.set(text, (id = ids.size + 1));
  return id;
};

/** Программы и конвейеры: один раз собранное больше не собирается. */
export const createPrograms = (engine: Engine, builder: PipelineBuilder, translator: Translator) => {
  const programs = new Map<string, Program | null>();
  const pipelines = new Map<string, number>();
  const stats = { programs: 0, pipelines: 0, programMs: 0, pipelineMs: 0 };

  const build = (translated: string, isSoft: boolean, { columns }: Layout): Program | null => {
    const startedAt = performance.now();
    try {
      const id = engine.program(translated, isSoft);
      const about = JSON.parse(translated) as ProgramAbout;
      const { rows, names } = arrangeRows(about.attributes, columns, about.is_points);
      stats.programs++;
      return { ...about, id, rowNames: names, rowsText: JSON.stringify(rows) };
    } catch (error) {
      console.error(`Шейдер не перевёлся: ${error}`);
      return null;
    } finally {
      stats.programMs += performance.now() - startedAt;
    }
  };

  /** Перевод пары шейдеров: готовый из фона, а если ждать нельзя, то сразу. */
  const translate = ({ vertexShader: vertex, fragmentShader: fragment }: Shaders, integers: string, canWait: boolean) => {
    const key = `${idOf(vertex)}|${idOf(fragment)}|${integers}`;
    const ready = translator.get(key);
    if (ready !== undefined) return ready;
    if (canWait && translator.ask(key, vertex, fragment, integers)) return undefined;
    const startedAt = performance.now();
    try {
      return translator.keep(key, engine.translate(vertex, fragment, integers));
    } catch (error) {
      console.error(`Шейдер не перевёлся: ${error}`);
      return translator.keep(key, null);
    } finally {
      stats.programMs += performance.now() - startedAt;
    }
  };

  return {
    stats,
    /** Переводит заранее. Сетки ещё нет, поэтому целые столбцы угадываются по именам: у города они всегда одни. */
    warm: (material: Shaders) => {
      const integers: { [name: string]: string } = {};
      for (const name in INTEGER_ATTRIBUTES) if (new RegExp(`\\b${name}\\b`).test(material.vertexShader)) integers[name] = INTEGER_ATTRIBUTES[name];
      translate(material, JSON.stringify(integers), true);
    },
    /** undefined: шейдер ещё переводится, null: не перевёлся. */
    programFor: (material: Shaders, layout: Layout, isSoft: boolean, canWait: boolean) => {
      const { vertexShader: vertex, fragmentShader: fragment } = material;
      const integers: { [name: string]: string } = {};
      for (const name of Object.keys(layout.columns).sort(byTable)) {
        const { integer } = layout.columns[name];
        if (integer && vertex.includes(name)) integers[name] = integer;
      }
      const key = `${idOf(vertex)}|${idOf(fragment)}|${isSoft ? 1 : 0}|${layout.key}`;
      let program = programs.get(key);
      if (program === undefined) {
        const translated = translate(material, JSON.stringify(integers), canWait);
        if (translated === undefined) return undefined;
        programs.set(key, (program = translated === null ? null : build(translated, isSoft, layout)));
      }
      return program;
    },
    /** Номер конвейера. 0: ещё собирается в фоне, а ждать этот проход не велел. */
    pipelineFor: (program: Program, material: Material, state: number | string, classes: string, to: StoredTarget, isMirrored: boolean, canWait: boolean) => {
      const key = `${program.id}|${state}|${classes}|${to.format}|${to.depthFormat}|${to.samples}|${isMirrored ? 1 : 0}`;
      let id = pipelines.get(key);
      if (id === undefined || (!id && !canWait)) {
        const startedAt = performance.now();
        const blend = describeBlend(material);
        const description = {
          program: program.id,
          textures: classes,
          color: to.format,
          blend: to.format.endsWith('32float') ? null : blend,
          writesColor: material.colorWrite,
          depth: to.depthFormat ? describeDepth(material, to.depthFormat) : null,
          samples: to.samples,
          cull: describeCull(material),
          mirrored: isMirrored,
        };
        const text = `{"rows":${program.rowsText},${JSON.stringify(description).slice(1)}`;
        const build = () => engine.pipeline(text);
        id = 0;
        if (canWait) builder.start(build, engine.free_pipeline.bind(engine), (ready) => pipelines.get(key) || pipelines.set(key, ready));
        else id = build();
        pipelines.set(key, id);
        stats.pipelines++;
        stats.pipelineMs += performance.now() - startedAt;
      }
      return id;
    },
  };
};
