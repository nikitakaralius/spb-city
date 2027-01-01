/** коробка в координатах сцены: от и до по x, по высоте, по z */
export type Bounds = number[];

/** задевает ли коробка поле зрения; slack: запас по высоте в метрах */
export const touchesView = (planes: ArrayLike<number>, [minX, maxX, minY, maxY, minZ, maxZ]: Bounds, slack = 0) => {
  for (let plane = 0; plane < 24; plane += 4) {
    const x = planes[plane] > 0 ? maxX : minX;
    const y = planes[plane + 1] > 0 ? maxY + slack : minY - slack;
    const z = planes[plane + 2] > 0 ? maxZ : minZ;
    if (planes[plane] * x + planes[plane + 1] * y + planes[plane + 2] * z + planes[plane + 3] < 0) {
      return false;
    }
  }
  return true;
};
