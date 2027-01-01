#version 300 es
precision highp float;precision highp int;uniform highp sampler2D tH;uniform vec4 uK;uniform vec2 uZ;out vec4 O;
float H(ivec2 p){int n=int(uZ.x);vec4 t=texelFetch(tH,(p+n*4)%ivec2(n),0);return((t.r*255.+t.g)/255.-.5)*uZ.y;}
void main(){ivec2 p=ivec2(gl_FragCoord.xy);int n=int(uZ.x);float w=uK.x/uZ.x,h=H(p),a=0.;
 vec2 g=vec2(2.*(H(p+ivec2(1,0))-H(p-ivec2(1,0)))+H(p+ivec2(1,1))-H(p+ivec2(-1,1))+H(p+ivec2(1,-1))-H(p+ivec2(-1,-1)),2.*(H(p+ivec2(0,1))-H(p-ivec2(0,1)))+H(p+ivec2(1,1))-H(p+ivec2(1,-1))+H(p+ivec2(-1,1))-H(p+ivec2(-1,-1)))/(8.*w)*uK.z;
 for(int r=0;r<3;r++){int d=max(1,n*(r==0?1:r==1?3:8)/512);float s=0.;for(int i=0;i<8;i++){float b=float(i)*.785398+float(r)*.4;s+=max(0.,H(p+ivec2(round(vec2(cos(b),sin(b))*float(d))))-h);}a+=s/8.;}
 vec3 m=normalize(vec3(-g,1.));vec4 t=texelFetch(tH,p,0);O=vec4(m.xy*.5+.5,clamp(1.-a*uK.y,0.,1.)*t.a,t.b);}
