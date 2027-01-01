import { leaveQuietly } from './leaving.ts';
import { reportStage } from './telemetry.ts';

let hasFailed = false;

export const isFailed = () => hasFailed;

/** заменяет загрузку сообщением с кнопкой повтора */
export function showFailureScreen(message: string, errorDetail: string, buttonLabel?: string) {
  const loader = document.getElementById('ld');
  if (hasFailed || !loader) {
    return;
  }
  hasFailed = true;
  loader.style.display = 'none';
  const box = document.createElement('div');
  box.id = 'fail';
  box.textContent = message;
  box.style.cssText = 'max-width:22em;margin:0 auto;padding:0 20px;line-height:1.4;text-align:center';
  loader.after(box);
  if (errorDetail) {
    const detailLine = document.createElement('small');
    detailLine.style.cssText = 'display:block;margin-top:10px;opacity:.6;font-size:12px;overflow-wrap:anywhere';
    detailLine.textContent = String(errorDetail).slice(0, 140);
    box.append(detailLine);
    reportStage('err-' + String(errorDetail).slice(0, 80));
  }
  const retryButton = document.createElement('button');
  retryButton.id = 'again';
  retryButton.textContent = buttonLabel || 'Обновить страницу';
  retryButton.style.cssText =
    'display:block;margin:16px auto 0;height:48px;padding:0 24px;border-radius:14px;background:#fff;color:#14161a;font-size:17px;font-weight:650';
  retryButton.onclick = () => leaveQuietly(() => location.reload());
  box.append(retryButton);
}

export const showOutOfMemoryScreen = () =>
  showFailureScreen(
    'Телефону не хватает памяти: город закрывался три раза подряд. Закрой другие вкладки и приложения и попробуй ещё раз. На компьютере город откроется целиком',
    '',
    'Попробовать ещё раз',
  );

/** Видеокарты нет или браузер ей не пользуется. */
export const showNoGpuMessage = () => {
  document.body.classList.add('nogl');
  document.getElementById('st')!.textContent =
    'Браузер рисует без видеокарты, и город не запустится. Открой настройки браузера, раздел «Система», включи графическое (аппаратное) ускорение и перезапусти браузер.';
};
