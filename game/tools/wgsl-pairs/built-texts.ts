import { bakeShaders, layerCount } from '../../../client/src/engine/page/render/material-bake.ts';
import { compositeFragment, makeAtmosphereCompositeFragment } from '../../../client/src/engine/page/shaders/post-effects.ts';
import { carFragment } from '../../../client/src/engine/page/traffic/car-rendering.ts';
import { createCrowdShaders } from '../../../client/src/engine/page/traffic/metro-ride/crowd-shaders.ts';
import { metroFragment, metroVertexHighp } from '../../../client/src/engine/page/traffic/metro-shaders.ts';
import { lampGlintFragment, waterFragment, waterVertex } from '../../../client/src/engine/page/water/shaders.ts';
import { withDefines } from '../../../client/src/engine/shared/shader-text.ts';

/** Пары, где хоть один текст игра собирает кодом. texts: тексты файлов по именам. */
export const builtTexts = (texts: { [name: string]: string }) => {
  const at = (name: string) => {
    const found = Object.keys(texts).filter((file) => file.endsWith(`${name}.wgsl`));
    if (found.length !== 1) throw new Error(`${name}: файлов ${found.length}`);
    return texts[found[0]];
  };
  const pair = (vertex: string, fragment: string) => ({ vertex, fragment });
  const crowdShaders = createCrowdShaders();
  const screen = at('/postprocess/screen.vert');
  const effects = ['', '#define SUNF\n', '#define BL2\n#define COMPO\n#define STARS\n#define SUNF\n#define FILM\n#define DROP\n#define CHR\n#define SHP\n'];
  const composed = ['', '#define AO\n', '#define AO\n#define AO4\n#define SHF\n#define GIC\n#define RF\n'];
  return [
    pair(waterVertex, waterFragment),
    pair(waterVertex, at('/lite-water.frag')),
    pair(waterVertex, lampGlintFragment),
    pair(screen, lampGlintFragment),
    pair(at('/traffic/shaders/car.vert'), carFragment),
    pair(metroVertexHighp, metroFragment),
    pair(crowdShaders.vertex(at('/crowd.vert')), crowdShaders.fragment(at('/crowd.frag'))),
    pair(crowdShaders.vertex(at('/person.vert')), crowdShaders.fragment(at('/person.frag'))),
    ...Array.from({ length: layerCount }, (_, layer) => pair(bakeShaders.vertex, bakeShaders.layer(layer))),
    pair(bakeShaders.vertex, bakeShaders.slopes),
    ...effects.flatMap((set) => [pair(screen, compositeFragment(set)), pair(at('/composite.vert'), compositeFragment(set))]),
    pair(screen, `#define NLM 32\n#define STN 36\n#define STL 700.\n${at('/light-shafts.frag')}`),
    pair(screen, `#define GMX 6.\n${at('/downsample-color-depth.frag')}`),
    pair(screen, `#define SSN 26\n${at('/screen-reflection.frag')}`),
    ...composed.map((set) => pair(screen, makeAtmosphereCompositeFragment(set))),
    pair(at('battle/zone/shaders/wall.vert'), withDefines(at('battle/zone/shaders/wall.frag'), { FADE_HEIGHT: '34.' })),
    pair(withDefines(at('/plane.vert'), { BLADE_KIND_FROM: 2.5, BLADE_KIND_TO: 3.5 }), at('/plane.frag')),
    pair(withDefines(at('/plane.vert'), { BLADE_KIND_FROM: 2.5, BLADE_KIND_TO: 3.5 }), at('/plume.frag')),
    pair(withDefines(at('/propeller-disc.vert'), { DISC_RADIUS: 1.5, DISC_AT: 'vec3f(0.0, 1.0, 2.0)' }), at('/propeller-disc.frag')),
    pair(withDefines(at('/lamp-glow.vert'), { POINT_SCALE: '2.' }), at('/lamp-glow.frag')),
  ];
};
