type Context = CanvasRenderingContext2D | OffscreenCanvasRenderingContext2D;

export interface Recording {
  calls: unknown[][];
  /** последний холст, на котором рисовали, каким он был перед чтением пикселей */
  picture: ImageData;
}

const WIDTH_CHANGE = ['width', 'height'] as const;

/** Записывает вызовы всех холстов, пока работает `paint`. Холсты и градиенты в списке заменены номерами. */
export const record = (paint: () => void): Recording => {
  const calls: unknown[][] = [];
  const canvases = new Map<unknown, number>();
  const gradients = new Map<unknown, number>();
  const undo: (() => void)[] = [];
  let picture: ImageData | null = null;
  let last: Context | null = null;
  let isQuiet = false;

  const numberOf = ({ canvas }: Context) => {
    if (!canvases.has(canvas)) {
      canvases.set(canvas, canvases.size);
      calls.push([canvases.get(canvas), 'new', canvas.width, canvas.height]);
    }
    return canvases.get(canvas);
  };
  const plain = (value: unknown) => {
    if (canvases.has(value)) return { canvas: canvases.get(value) };
    if (gradients.has(value)) return { gradient: gradients.get(value) };
    return value;
  };
  const replace = (type: object, name: string, property: PropertyDescriptor) => {
    const before = Object.getOwnPropertyDescriptor(type, name)!;
    Object.defineProperty(type, name, property);
    undo.push(() => Object.defineProperty(type, name, before));
  };
  const snapshot = (context: Context) => {
    isQuiet = true;
    picture = context.getImageData(0, 0, context.canvas.width, context.canvas.height);
    isQuiet = false;
  };

  for (const type of [CanvasRenderingContext2D.prototype, OffscreenCanvasRenderingContext2D.prototype]) {
    for (const [name, before] of Object.entries(Object.getOwnPropertyDescriptors(type))) {
      if (before.set) {
        replace(type, name, {
          ...before,
          set(this: Context, value) {
            calls.push([numberOf(this), name, plain(value)]);
            before.set!.call(this, value);
          },
        });
      } else if (typeof before.value === 'function' && name !== 'constructor') {
        replace(type, name, {
          ...before,
          value(this: Context, ...args: unknown[]) {
            if (isQuiet) return before.value.apply(this, args);
            if (name === 'getImageData') snapshot(this);
            else if (name !== 'measureText') {
              last = this;
              calls.push([numberOf(this), name, ...args.map(plain)]);
            }
            const result = before.value.apply(this, args);
            if (result instanceof CanvasGradient) gradients.set(result, gradients.size);
            return result;
          },
        });
      }
    }
  }
  const { addColorStop } = CanvasGradient.prototype;
  CanvasGradient.prototype.addColorStop = function (offset, color) {
    calls.push([gradients.get(this), 'stop', offset, color]);
    addColorStop.call(this, offset, color);
  };
  undo.push(() => (CanvasGradient.prototype.addColorStop = addColorStop));
  for (const type of [HTMLCanvasElement.prototype, OffscreenCanvas.prototype]) {
    for (const name of WIDTH_CHANGE) {
      const before = Object.getOwnPropertyDescriptor(type, name)!;
      replace(type, name, {
        ...before,
        set(this: HTMLCanvasElement, value: number) {
          before.set!.call(this, value);
          if (canvases.has(this) && !picture) calls.push([canvases.get(this), 'resize', this.width, this.height]);
        },
      });
    }
  }

  try {
    paint();
    if (!picture) snapshot(last!);
  } finally {
    undo.reverse().forEach((run) => run());
  }
  return { calls, picture: picture! };
};
