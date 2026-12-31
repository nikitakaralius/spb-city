in vec2 position;
in vec4 iA,iB;
uniform mat4 modelMatrix,uVP;
out vec3 vP,vN;
out float vAcross;

void main() {
  vec3 place=mix(iA.xyz,iB.xyz,position.y);
  vec3 toEye=uCam-place;
  float far=length(toEye);
  vec3 side=normalize(cross(iB.xyz-iA.xyz,toEye)+vec3(.00001));
  vAcross=position.x;
  vN=toEye/max(far,.001);
  vP=place+side*position.x*clamp(far*.0011,.018,.12);
  gl_Position=uVP*vec4(vP-uCam,0.)+uVP*vec4(uCam,1.);
}
