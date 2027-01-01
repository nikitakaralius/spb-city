/** Скачивает игру и город, проверяет их и запускает. Сборка подставляет имена, размеры и отпечатки архивов. */
(async () => {
  // До загрузки игры: ссылка ?battle меняет стартовый экран, а отметка от src/battle/story/passage.ts просит войти сразу.
  const { classList } = document.documentElement;
  classList.toggle('battle', new URLSearchParams(location.search).has('battle'));
  try {
    classList.toggle('hurry', sessionStorage.getItem('start-now') !== null);
    sessionStorage.removeItem('start-now');
  } catch {}

  addEventListener('beforeinstallprompt', (event) => {
    event.preventDefault();
    self.__installOffer = event as typeof self.__installOffer;
  });

  /** Браузер до десяти минут отдаёт старую страницу из памяти. Каждую версию перезагружаемся ради неё только один раз. */
  const refresh = async () => {
    const { build } = await (await fetch('version.json', { cache: 'no-store' })).json();
    if (build === document.documentElement.dataset.build || sessionStorage.getItem('build') === build) return;
    if (document.body.classList.contains('play')) return;
    sessionStorage.setItem('build', build);
    if (classList.contains('hurry')) sessionStorage.setItem('start-now', '1');
    location.reload();
  };
  refresh().catch(() => {});

  interface Archive {
    name: string;
    size: number;
    sha256: string;
  }
  const archives = JSON.parse("{{archives}}") as Record<'app' | 'spb', Archive>;
  const wanted = [archives.app, archives.spb];
  const total = wanted.reduce((sum, { size }) => sum + size, 0);
  const status = document.getElementById('st')!;
  const bar = document.getElementById('bar')!;

  /** Игра рисует только через WebGPU: без него город качать незачем. */
  const findObstacle = async () => {
    if (!self.DecompressionStream || !self.OffscreenCanvas || !navigator.gpu)
      return 'Игре нужен WebGPU, а этот браузер его не умеет. Открой в свежем Chrome, Edge или Safari';
    if (!(await navigator.gpu.requestAdapter().catch(() => null)))
      return 'Браузер рисует без видеокарты, и город не запустится. Открой настройки браузера, раздел «Система», включи графическое (аппаратное) ускорение и перезапусти браузер';
    return null;
  };
  const obstacle = await findObstacle();
  if (obstacle) {
    document.body.classList.add('nogl');
    status.textContent = obstacle;
    (bar.parentNode as HTMLElement).style.display = 'none';
    return;
  }

  const lastAttempt = 8;
  const megabytes = (bytes: number) => (bytes / 1e6).toFixed(1).replace('.', ',');
  const pause = (ms: number) => new Promise((done) => setTimeout(done, ms));
  let before = 0;

  /** Качает один архив, пока тот не придёт целиком. null: не вышло. */
  const load = async (pack: Archive) => {
    const bytes = new Uint8Array(pack.size);
    let received = 0;
    let canResume = true;

    const showProgress = () => {
      bar.style.width = `${((before + received) / total) * 100}%`;
      status.textContent = `Качаю город: ${megabytes(before + received)} из ${megabytes(total)} МБ`;
    };

    /** У части людей скачивание замирает молча: после тишины обрываем соединение и докачиваем с того же места. */
    const download = async (attempt: number) => {
      const from = canResume ? received : 0;
      canResume = true;
      const connection = new AbortController();
      let lastByteAt = performance.now();
      const watch = setInterval(() => {
        if (performance.now() - lastByteAt > (received ? 8000 : 6000)) connection.abort();
      }, 500);
      try {
        const response = await fetch(pack.name, {
          signal: connection.signal,
          cache: attempt ? 'no-store' : 'default',
          headers: from ? { Range: `bytes=${from}-` } : {},
        }).catch((error) => {
          if (from && error.name !== 'AbortError') canResume = false;
          throw error;
        });
        if (!response.ok) throw new Error(response.status as unknown as string);
        if (response.status !== 206) received = 0;
        const reader = response.body!.getReader();
        for (;;) {
          const { done, value } = await reader.read();
          if (done) break;
          if (received + value.length > pack.size) {
            received = 0;
            throw new Error('size');
          }
          lastByteAt = performance.now();
          bytes.set(value, received);
          received += value.length;
          showProgress();
        }
        if (received !== pack.size) throw new Error('short');
      } finally {
        clearInterval(watch);
      }
    };

    const verify = async () => {
      const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
      if ([...digest].map((byte) => byte.toString(16).padStart(2, '0')).join('') === pack.sha256) return;
      received = 0;
      throw new Error('sha');
    };

    for (let attempt = 0; ; attempt++) {
      try {
        await download(attempt);
        await verify();
        before += pack.size;
        return bytes;
      } catch {
        if (attempt >= lastAttempt) return null;
        if (attempt) {
          status.textContent = 'Связь прервалась, пробую ещё раз';
          await pause(500 * Math.min(attempt, 4));
        }
      }
    }
  };

  const app = await load(wanted[0]!);
  const city = app && (await load(wanted[1]!));
  if (!app || !city) {
    status.textContent = 'Не загрузилось. Проверь интернет и обнови страницу';
    return;
  }

  // На телефоне ссылку могли открыть и в другом браузере: пока страницу не видно, игру не запускаем.
  if (document.hidden && matchMedia('(pointer:coarse)').matches) {
    await new Promise<void>((visible) => {
      document.addEventListener('visibilitychange', function check() {
        if (document.hidden) return;
        document.removeEventListener('visibilitychange', check);
        visible();
      });
    });
  }

  try {
    status.textContent = 'Строю город';
    const pageSize = new DataView(app.buffer).getUint32(0, true);
    const parts = app.subarray(8);
    self.__pack = { worker: parts.subarray(pageSize), city: city.subarray(4) };
    const code = await new Response(new Blob([parts.subarray(0, pageSize)]).stream().pipeThrough(new DecompressionStream('deflate-raw'))).blob();
    const script = document.createElement('script');
    script.src = URL.createObjectURL(new Blob([code], { type: 'text/javascript;charset=utf-8' }));
    await new Promise((done, fail) => {
      script.onload = done;
      script.onerror = () => fail(new Error('main'));
      document.body.append(script);
    });
    URL.revokeObjectURL(script.src);
  } catch (error) {
    status.textContent = `Не запустилось, обнови браузер: ${(error as Error).message}`;
  }
})();
