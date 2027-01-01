// вид нежилого дома из worker.js (kindOf, kind7)
var<private> k_ = 0.0;
var<private> rs_: f32;

// нежилые дома: своя сетка и проёмы
fn gridK() {
  let y0 = vD.y;
  co = 0.7;
  bs = select(0.0, 0.3, y0 < 1.0);
  var f = 3.7;
  var b = 3.0;
  if (st == 4.0) {
    if (k_ == 1.0) {
      co = 0.5;
      f = 99.0;
      b = 6.0;
    } else if (k_ == 2.0) {
      co = 1.0;
      if (sd < 0.45) {
        b = 1.5;
      } else if (sd < 0.75) {
        b = 3.0;
      } else {
        b = 2.2 + sd;
      }
    } else {
      f = 4.0;
      b = 3.3;
    }
  } else if (st == 5.0) {
    if (k_ == 1.0) {
      f = 5.0;
      b = 4.5;
    } else if (k_ == 2.0) {
      f = 99.0;
      b = 6.0;
      co = 0.5;
    } else if (k_ == 7.0) {
      co = 0.22;
      bs = 0.3;
      b = 1.4;
      f = 9.0;
    } else {
      f = 6.4;
      b = 6.0;
    }
  } else if (st == 7.0) {
    co = select(0.3, 0.45, k_ == 1.0);
    bs = select(0.0, 0.5, k_ == 5.0);
    f = 99.0;
    if (k_ == 1.0) {
      b = 3.2;
    } else if (k_ == 5.0) {
      b = 2.0;
    } else {
      b = 2.6;
    }
  } else {
    co = 0.35;
    bs = 0.55;
    f = 3.0;
  }
  nf = max(1.0, floor((H - co - bs) / f + 0.5));
  fh = (H - co - bs) / nf;
  nb = max(1.0, floor(L / b + 0.35));
  bw = L / nb;
  nowin = k_ == 6.0
    || (k_ != 7.0 && (L < 1.7 || H < 2.2))
    || (st == 7.0 && k_ < 5.0 && (i32(vF.x) & 128) == 0 && (k_ != 3.0 || L < 2.0));
}
