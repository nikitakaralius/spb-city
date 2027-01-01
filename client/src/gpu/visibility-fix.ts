/**
 * wgpu 31 в браузере теряет occlusion_query_set прохода, и запрос видимости ломает весь кадр.
 * Подставляем его сами: движок заводит один такой набор.
 */
export const fixVisibilityQueries = (device: GPUDevice, encoder: GPUCommandEncoder) => {
  const createQuerySet = device.createQuerySet;
  const beginRenderPass = encoder.beginRenderPass;
  let occlusionQuerySet: GPUQuerySet | undefined;

  device.createQuerySet = function (this: GPUDevice, description) {
    const querySet = createQuerySet.call(this, description);
    if (description.type === 'occlusion') occlusionQuerySet = querySet;
    return querySet;
  };
  encoder.beginRenderPass = function (this: GPUCommandEncoder, description) {
    description.occlusionQuerySet ??= occlusionQuerySet;
    return beginRenderPass.call(this, description);
  };
};
