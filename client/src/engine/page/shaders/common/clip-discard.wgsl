// отражению не нужно то, что под водой; на маках это отсекает сама сцена
#ifndef NO_CLIP
  if (uClip > 0.5 && vP.y < uClip - 9.0) { discard; return; }
#endif
