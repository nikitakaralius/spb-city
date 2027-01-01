#include "./precision.glsl"
in vec2 vU;out vec4 O;uniform sampler2D tC;uniform vec2 uPx;
#include "./depth-read.glsl"

void main(){vec4 c[4];float d[4];float m=1e9;for(int i=0;i<4;i++){vec2 u=vU+(vec2(i&1,i>>1)-.5)*2.*uPx;d[i]=z(u);m=min(m,d[i]);c[i]=textureLod(tC,u,0.);}
 vec3 s=vec3(0);float w=1e-4;for(int i=0;i<4;i++)if(d[i]<m*1.1+.2){vec3 q=max(c[i].rgb,vec3(0));q*=min(1.,GMX/(max(q.r,max(q.g,q.b))+1e-4));s+=q;w+=1.;}O=vec4(m>uNF.y*.6?vec3(0):s/w,min(m,3e4));}
