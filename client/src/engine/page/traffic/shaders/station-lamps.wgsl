  // лампы станции, тоннеля и эскалатора
  if (m == 20 || m == 22 || m == 24) {
    L = W * vec3f(1.0, 1.04, 1.12) * (0.6 + 0.32 * N.y + 0.25 * max(0.0, 1.0 - abs(vL.y - 2.2)));
    if (N.y < -0.5 && vL.y > 1.9) { L = W * 1.1; }
    if (m == 22) { c *= 0.8 + 0.3 * n2(vT * 9.0); }
  } else if (uOut > 0.5) {
    let un = step(abs(vP.x), 14.55) * step(az, 60.25) * step(vP.y, 5.05);
    var op = mix(1.0, 0.52 + 0.48 * smoothstep(3.0, 14.0, abs(vP.x)), un);
    op = max(op, un * smoothstep(48.0, 60.0, az) * 0.7);
    var vis = step(0.02, uSun.y);
    if (un > 0.5) {
      let h = vP.xz + uSun.xz * (5.0 - vP.y) / max(uSun.y, 0.02);
      vis *= max(smoothstep(14.3, 14.9, abs(h.x)), smoothstep(60.0, 60.8, abs(h.y)));
    }
    L = mix(uAmbB, uAmbT, N.y * 0.5 + 0.5) * op
      + uSunC * (un * max(uSun.y, 0.0) * vec3f(0.13, 0.105, 0.08))
      + uSunC * max(dot(N, uSun), 0.0) * vis;
    Sp = uSunC * pow(max(dot(RV, uSun), 0.0), 70.0) * vis * 0.6;
    let pw = 0.14 + 0.95 * uNight;
    if (un > 0.5 && vP.y > -0.4) {
      for (var s = -1; s <= 1; s += 2) {
        for (var i = 0; i <= 1; i++) {
          let z = (floor((vP.z + 60.0) / 6.0 - 0.5) + f32(i)) * 6.0 - 54.0 - 3.0 + 3.0;
          for (var k = 0; k < 2; k++) {
            var l = vec3f(f32(s) * select(8.1, 3.0, k == 0), 4.7, z) - vP;
            let q = dot(l, l);
            l /= sqrt(q);
            L += W * (max(dot(N, l), 0.0) * 0.75 + 0.12) * 3.4 / (q + 4.0) * pw;
            Sp += W * pow(max(dot(RV, l), 0.0), 90.0) * pw;
          }
        }
      }
    } else if (uNight > 0.2) {
      for (var i = 0; i < 2; i++) {
        var l = vec3f(sign(vP.x) * 13.8, 8.3, (82.0 + 24.0 * f32(i)) * sign(vP.z)) - vP;
        let q = dot(l, l);
        l /= sqrt(q);
        L += vec3f(1.0, 0.72, 0.42) * (max(dot(N, l), 0.0) * 0.8 + 0.1) * 26.0 / (q + 12.0) * uNight;
      }
    }
    if (az > 127.8 && vP.y < 3.45 && abs(abs(vP.x) - 11.5) < 2.95) {
      let k = exp(-(az - 127.8) * 0.22) * 0.7;
      let l = vec3f(sign(vP.x) * 14.0, 2.3, sign(vP.z) * (133.0 + 10.0 * floor((az - 128.0) / 10.0))) - vP;
      let q = dot(l, l);
      L = L * k + W * (0.05 + 0.9 / (q + 1.5));
      Sp *= k;
    }
    if (m == 9 || m == 5 || m == 32) {
    }
    L *= 1.0;
  } else if (((m != 9 && az < 64.0 && vP.y > -0.4) || az < 59.9) && (uSh < 1.0 || abs(vP.x) < 5.78)) {
    let hz = 1.0 - smoothstep(61.0, 70.0, az) * 0.3;
    L = W * (0.34 + 0.13 * N.y) * hz;
    for (var i = -1; i <= 1; i++) {
      var l = vec3f(0.0, 4.95, (floor((vP.z + 60.0) / 6.0) + f32(i)) * 6.0 - 57.0) - vP;
      let q = dot(l, l);
      let r = sqrt(q);
      l /= r;
      L += W * (max(dot(N, l), 0.0) * 0.75 + 0.12) * 5.5 / (q + 4.0);
      Sp += W * pow(max(dot(RV, l), 0.0), 90.0) * 1.6;
    }
    if (uOne > 0.5) {
      for (var i = -1; i < 2; i += 2) {
        var l = vec2f(f32(i) * 12.4, 3.9) - vP.xy;
        let r = length(l);
        l /= r;
        L += W * (max(dot(N.xy, l), 0.0) * 0.8 + 0.12) * 2.3 / (r * 0.8 + 1.3);
        let rv = normalize(RV.xy + 1.0e-4);
        Sp += W * pow(max(dot(rv, l), 0.0), 120.0) * length(RV.xy) * 0.6;
      }
    } else {
      var l = vec2f(sign(Q.x) * 8.4, 5.2) - Q.xy;
      let r = length(l);
      l /= r;
      L += W * (max(dot(N.xy, l), 0.0) * 0.8 + 0.1) * 2.1 / (r + 1.1) * step(4.0, abs(Q.x));
      let rv = normalize(RV.xy + 1.0e-4);
      Sp += W * pow(max(dot(rv, l), 0.0), 120.0) * step(5.0, abs(Q.x)) * length(RV.xy);
    }
    if (vP.y < -0.02) { L *= 0.35; }
  } else if (abs(vP.x) < 5.5 && vP.z > 0.0) {
    let s = vP.z - 64.0;
    let y = vP.y - max(s, 0.0) * ESCALATOR_SLOPE;
    L = W * (0.3 + 0.1 * N.y);
    for (var i = 0; i < 8; i++) {
      let j = floor((s - 2.0) / 5.5) + f32(i >> 1) - 1.0;
      if (j < 0.0) { continue; }
      var l = vec3f(select(1.3, -1.3, (i & 1) == 0), 2.3 + (j * 5.5 + 2.0) * ESCALATOR_SLOPE, 66.0 + j * 5.5) - vP;
      let q = dot(l, l);
      let r = sqrt(q);
      l /= r;
      L += W * (max(dot(N, l), 0.0) * 0.7 + 0.15) * 2.4 / (q + 1.8) * smoothstep(121.0, 60.0, q);
      Sp += W * pow(max(dot(RV, l), 0.0), 50.0) * 0.7;
    }
  } else {
    L = vec3f(0.012);
    var l = vec3f(sign(Q.x) * 13.0, 2.4, (floor(az / 10.0) * 10.0 + 5.0) * sign(vP.z)) - Q;
    let q = dot(l, l);
    let r = sqrt(q);
    l /= r;
    L += W * (max(dot(N, l), 0.0) + 0.12) * 2.1 / (q + 0.8);
    L *= exp(-max(d - 70.0, 0.0) * 0.02);
    if (az < 66.0 && (uSh < 1.0 || az > 60.0)) { L += W * 0.12 * (66.0 - az) / 6.0; }
  }
