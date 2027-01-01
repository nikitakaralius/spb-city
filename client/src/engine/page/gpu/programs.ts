import { describeBlend, describeCull, describeDepth } from './states.ts';
import type { Material } from 'three';
import { composeShaders, readShader } from './wgsl/compose.ts';
import type { Engine, Field, ProgramAbout, Shaders } from './engine.ts';
import type { PipelineBuilder } from './pipeline-builder.ts';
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
    rows.push({
      stride: isPerDraw ? 0 : (column?.stride ?? 0),
      step: isPoints || column?.isInstanced ? 'instance' : 'vertex',
      attributes: [attribute],
    });
    names.push(column ? name : null);
  }
  return { rows, names };
};

type Shaded = Material & { vertexShader: string; fragmentShader: string };

const ids = new Map<string, number>();

/** Тексты длинные, в ключах вместо них номера. */
const idOf = (text: string) => {
  let id = ids.get(text);
  if (!id) ids.set(text, (id = ids.size + 1));
  return id;
};

/** Программы и конвейеры: один раз собранное больше не собирается. */
export const createPrograms = (engine: Engine, builder: PipelineBuilder, sharedFields: Field[]) => {
  const programs = new Map<string, Program | null>();
  const pipelines = new Map<string, number>();
  const stats = { programs: 0, pipelines: 0, programMs: 0, pipelineMs: 0 };

  const build = ({ vertexShader, fragmentShader }: Shaded, { columns }: Layout, isSoft: boolean): Program | null => {
    const startedAt = performance.now();
    try {
      const integers = Object.fromEntries(Object.entries(columns).flatMap(([name, { integer }]) => (integer ? [[name, integer]] : [])));
      const shaders: Shaders = composeShaders(vertexShader, fragmentShader, sharedFields, integers, isSoft);
      const { vertex: _, fragment: __, ...about } = shaders;
      const { rows, names } = arrangeRows(about.attributes, columns, about.is_points);
      stats.programs++;
      return { ...about, id: engine.program(JSON.stringify(shaders)), rowNames: names, rowsText: JSON.stringify(rows) };
    } catch (error) {
      console.error(`Шейдер не собрался: ${error}`);
      return null;
    } finally {
      stats.programMs += performance.now() - startedAt;
    }
  };

  return {
    stats,
    /** Разбирает тексты заранее: потом программа собирается быстро. */
    warm: ({ vertexShader, fragmentShader }: Shaded) => {
      const startedAt = performance.now();
      readShader(vertexShader);
      readShader(fragmentShader);
      stats.programMs += performance.now() - startedAt;
    },
    /** null: не собралась. */
    programFor: (material: Shaded, layout: Layout, isSoft: boolean) => {
      const key = `${idOf(material.vertexShader)}|${idOf(material.fragmentShader)}|${isSoft ? 1 : 0}|${layout.key}`;
      let program = programs.get(key);
      if (program === undefined) programs.set(key, (program = build(material, layout, isSoft)));
      return program;
    },
    /** Номер конвейера. 0: ещё собирается в фоне, а ждать этот проход не велел. */
    pipelineFor: (
      program: Program,
      material: Material,
      state: number | string,
      classes: string,
      to: StoredTarget,
      isMirrored: boolean,
      canWait: boolean,
    ) => {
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
