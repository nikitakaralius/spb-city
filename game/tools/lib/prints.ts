/** Именованные отпечатки: их по тем же именам сверяют тесты на Rust. */
import { createDigest } from './digest.ts';

export type Digest = ReturnType<typeof createDigest>;

export const createPrints = () => {
  const prints: Record<string, string> = {};
  const record = (name: string, run: (digest: Digest) => unknown) => {
    const digest = createDigest();
    run(digest);
    prints[name] = digest.hex;
  };
  return { prints, record };
};
