//! Печёт настоящие узоры игры и смотрит на слои.

#![cfg(not(target_arch = "wasm32"))]

use gpu::draw::{BakeShaders, MaterialBaker, Recipe, Renderer};
use gpu::scene::{Store, Uniforms};
use gpu::shaders::engine::page::render::shaders as texts;

const PIXELS: u32 = 512;

#[test]
fn step_until_empty_bakes_every_layer() {
    // Arrange
    let recipe = |layer: usize| {
        let (source, pack) = if layer == 13 {
            (texts::materials::NOISE, texts::PLAIN_PACK_MAIN)
        } else {
            (texts::materials::RIPPLES, texts::HEIGHT_PACK_MAIN)
        };
        Recipe { tile: 3., depth: 0.3, occlusion: 2., slope: 1., shader: [texts::MATERIAL_BAKE_HEADER, source, pack].concat() }
    };
    let mut renderer = pollster::block_on(Renderer::headless(8, 8, &Uniforms::new())).expect("видеокарта есть");
    let mut store = Store::new();
    let shaders = BakeShaders { vertex: texts::BAKE_TRIANGLE_VERT, slopes: texts::NORMAL_OCCLUSION_FRAG };
    let mut baker = MaterialBaker::new(&mut store, shaders, (0..17).map(recipe).collect());
    let read = |baker: &MaterialBaker, store: &mut Store, renderer: &mut Renderer, layer| {
        renderer.read_target(store, baker.target().expect("печь уже начали"), layer).bytes
    };

    // Act
    baker.start(&mut renderer, &mut store, PIXELS, 4);
    let blank = [0, 16].map(|layer| read(&baker, &mut store, &mut renderer, layer)[..4].to_vec());
    let steps = std::iter::from_fn(|| baker.step(&mut renderer, &mut store)).count();
    let layers = [0, 13, 16].map(|layer| read(&baker, &mut store, &mut renderer, layer));
    baker.start(&mut renderer, &mut store, PIXELS, 8);

    // Assert
    assert_eq!(renderer.take_errors(), Vec::<String>::new());
    assert_eq!(blank, [[128, 128, 255, 128], [128, 128, 255, 255]]);
    assert_eq!((steps, baker.left()), (17, 0));
    for layer in &layers {
        let [low, high] = [layer.iter().step_by(4).min(), layer.iter().step_by(4).max()];
        assert!(high.zip(low).is_some_and(|(high, low)| high - low > 20), "узор виден: {low:?} {high:?}");
    }
    assert_eq!(layers[0], layers[2]);
    assert_ne!(layers[0], layers[1]);
}
