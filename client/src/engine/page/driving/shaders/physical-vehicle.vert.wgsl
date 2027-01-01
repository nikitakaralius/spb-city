in position: vec3f;
in normal: vec3f;
in aHub: vec3f;
in color: vec4f;
uniform uVP: mat4x4f;
uniform uVehicle: vec4f;
uniform uChassis: vec4f;
uniform uWheels: vec4f;
uniform uLights: vec4f;
uniform uSeat: vec4f;
out vP: vec3f;
out vN: vec3f;
out vPaint: vec3f;
out vLight: vec3f;
out vGloss: f32;

fn vehicleTurn(a: f32) -> mat2x2f {
  let c = cos(a);
  let s = sin(a);
  return mat2x2f(c, -s, s, c);
}

fn main() {
  var p = position;
  var n = normal;
  if (uSeat.w > 0.0) {
    p.x *= uSeat.w;
    n.x /= uSeat.w;
    p += uSeat.xyz;
  }
  if (aHub.y > 0.0) {
    let front = aHub.z > 0.0;
    let roll = vehicleTurn(select(-uWheels.y, -uWheels.x, front));
    p -= aHub;
    p = vec3f(p.x, roll * p.yz);
    n = vec3f(n.x, roll * n.yz);
    if (front) {
      let steer = vehicleTurn(uWheels.z * (1.0 + 0.1 * sign(uWheels.z * aHub.x)));
      let next = steer * p.xz;
      p = vec3f(next.x, p.y, next.y);
      let next2 = steer * n.xz;
      n = vec3f(next2.x, n.y, next2.y);
    }
    p += aHub;
  } else {
    let tilt = vehicleTurn(-uChassis.y);
    let pitch = vehicleTurn(uChassis.z);
    p.y -= 0.36;
    p = vec3f(tilt * p.xy, p.z);
    n = vec3f(tilt * n.xy, n.z);
    p = vec3f(p.x, pitch * p.yz);
    n = vec3f(n.x, pitch * n.yz);
    p.y += 0.36 + uChassis.w;
  }
  let bank = vehicleTurn(-uWheels.w);
  let slope = vehicleTurn(uChassis.x);
  let yaw = vehicleTurn(uVehicle.w);
  p = vec3f(bank * p.xy, p.z);
  n = vec3f(bank * n.xy, n.z);
  p = vec3f(p.x, slope * p.yz);
  n = vec3f(n.x, slope * n.yz);
  let next3 = yaw * p.xz;
  p = vec3f(next3.x, p.y, next3.y);
  let next4 = yaw * n.xz;
  n = vec3f(next4.x, n.y, next4.y);
  p.z = -p.z;
  n.z = -n.z;
  vP = uVehicle.xyz + p;
  vN = n;
  vPaint = color.rgb;
  let kind = i32(color.w + 0.5);
  if (kind == 1) {
    vGloss = 0.12;
  } else if (kind == 2) {
    vGloss = 0.4;
  } else {
    vGloss = 0.0;
  }
  vLight = vec3f(0);
  if (kind == 3) { vLight = vec3f(0.62, 0.79, 1.0) * uLights.x * (0.22 + uNight); }
  if (kind == 4) { vLight = vec3f(1.0, 0.015, 0.009) * (0.14 * uLights.x + uLights.y); }
  if (kind == 5 && sign(position.x) == uLights.z) { vLight = vec3f(1.9, 0.45, 0.012); }
  if (kind == 6) { vLight = vec3f(0.85, 0.91, 1.0) * uLights.w; }
  clipPosition = uVP * vec4f(uVehicle.xyz - uCam + p, 0.0) + uVP * vec4f(uCam, 1.0);
}
