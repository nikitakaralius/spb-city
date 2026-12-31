in vec3 vP,vN;
in float vAcross;
out vec4 O;

void main() {
  vec3 color=vec3(1.,.56,.16)*(1.-.45*abs(vAcross));
  O=vec4(lit(color,normalize(vN),vP,1.,1.)+color*.12,1.);
}
