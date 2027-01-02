//! Заплатки к wgpu в браузере: сборка конвейера в фоне и запрос видимости, который wgpu 31 теряет.

use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
let isInstalled = false;
let state = { kind: 'direct' };
const ready = [];

export const install = () => {
  if (isInstalled) return;
  isInstalled = true;
  const device = GPUDevice.prototype;
  const encoder = GPUCommandEncoder.prototype;
  const { createRenderPipeline, createQuerySet } = device;
  const { beginRenderPass } = encoder;
  let occlusionQuerySet;
  device.createRenderPipeline = function (description) {
    if (state.kind === 'replay') return state.pipeline;
    if (state.kind === 'direct') return createRenderPipeline.call(this, description);
    state.device = this;
    state.description = description;
    return {};
  };
  device.createQuerySet = function (description) {
    const querySet = createQuerySet.call(this, description);
    if (description.type === 'occlusion') occlusionQuerySet = querySet;
    return querySet;
  };
  encoder.beginRenderPass = function (description) {
    description.occlusionQuerySet ??= occlusionQuerySet;
    return beginRenderPass.call(this, description);
  };
};

export const record = () => {
  state = { kind: 'record' };
};

export const start = (id) => {
  const { device, description } = state;
  state = { kind: 'direct' };
  device.createRenderPipelineAsync(description).then(
    (pipeline) => ready.push({ id, pipeline }),
    (error) => console.error(`Конвейер не собрался: ${error}`),
  );
};

export const nextReady = () => {
  const next = ready.shift();
  if (!next) return -1;
  state = { kind: 'replay', pipeline: next.pipeline };
  return next.id;
};

export const stopReplay = () => {
  state = { kind: 'direct' };
};
"#)]
extern "C" {
    /// До создания устройства.
    pub fn install();
    /// Следующий конвейер не собирать, а запомнить его описание.
    pub fn record();
    /// Отдать запомненное браузеру.
    pub fn start(id: u32);
    /// Номер готового конвейера, и wgpu на следующий заказ получит именно его; -1: готовых нет.
    #[wasm_bindgen(js_name = nextReady)]
    pub fn next_ready() -> i32;
    #[wasm_bindgen(js_name = stopReplay)]
    pub fn stop_replay();
}
